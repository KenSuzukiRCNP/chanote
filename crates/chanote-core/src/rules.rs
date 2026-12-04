//! Normalization applied to every record when it is saved (edit, import, sync) and once
//! to existing records after a pack update (v0.8).
//!
//! - **Shelf procedures.** Procedures done with a shelf, long board or daisu are their own
//!   procedures in the pack (`meta.tana_from`). A basic procedure (`meta.tana_switch`,
//!   平点前) recorded with one of those shelves is stored as that procedure; its standard
//!   薄茶/濃茶 alias becomes the corresponding alias of the target. Aliases with other
//!   modifiers (貴人点 …) are left alone: 貴人点 on a shelf is still 貴人点.
//! - **Alias consistency.** A record whose alias points at another main procedure follows
//!   the alias; a record whose "alias" has become a procedure of its own (貴人点, 続き薄茶
//!   since v0.8) becomes that procedure, keeping the tea as 薄茶/濃茶 alias where one exists.
//! - **炉の切り方.** A record on a sunken hearth without a value gets 四畳半切 (the usual
//!   cut); on a brazier the value is cleared.

use crate::model::{Session, Temae, TemaeMeta, Vocab};
use crate::{Db, Result};
use std::collections::{HashMap, HashSet};

/// Hearth values that are a sunken hearth cut into the floor (大炉 is its own layout).
pub const RO_HEARTHS: &[&str] = &["ro", "tsurigama", "sukigi"];
pub const RO_KIRI: &[&str] = &["yojohan", "sumiro", "mukogiri", "daimegiri"];
pub const RO_KIRI_DEFAULT: &str = "yojohan";

#[derive(Default)]
pub struct Rules {
    switchers: HashSet<String>,
    /// tana id (exact) → procedure
    by_tana: HashMap<String, String>,
    tana_parent: HashMap<String, String>,
    /// (main procedure, tea) → its standard alias
    tea_alias: HashMap<(String, String), String>,
    /// alias id → (alias_of, modifier keys, tea modifier)
    alias: HashMap<String, (String, Vec<&'static str>, Option<String>)>,
    /// procedures (not aliases)
    mains: HashSet<String>,
}

fn meta(v: &Vocab) -> TemaeMeta {
    v.meta.as_ref().and_then(|m| serde_json::from_value(m.clone()).ok()).unwrap_or_default()
}

impl Rules {
    /// The procedure a shelf belongs to: exact match first, then its group.
    pub fn procedure_for_tana(&self, tana: &str) -> Option<&String> {
        self.by_tana.get(tana).or_else(|| self.tana_parent.get(tana).and_then(|p| self.by_tana.get(p)))
    }

    pub fn normalize(&self, t: &mut Temae) -> bool {
        let before = t.clone();
        // 炉の切り方
        match t.hearth.as_deref() {
            Some(h) if RO_HEARTHS.contains(&h) => {
                if t.ro_kiri.is_none() {
                    t.ro_kiri = Some(RO_KIRI_DEFAULT.into());
                }
            }
            Some("?") | None => {}
            Some(_) => t.ro_kiri = None,
        }
        // alias consistency
        if let Some(a) = t.temae_alias_id.clone() {
            if let Some((of, _, _)) = self.alias.get(&a) {
                if t.temae_id.as_deref() != Some(of.as_str()) {
                    t.temae_id = Some(of.clone());
                }
            } else if self.mains.contains(&a) && t.temae_id.as_deref() != Some(a.as_str()) {
                // the "alias" is a procedure now: 平点前 + 貴人点 → 貴人点 (+ 薄茶/濃茶 alias)
                t.temae_alias_id = t.tea.as_ref().and_then(|tea| self.tea_alias.get(&(a.clone(), tea.clone())).cloned());
                t.temae_id = Some(a);
            }
        }
        // 内訳: a procedure chosen by an alias name → main + alias
        for part in t.parts.iter_mut() {
            if let Some(id) = part.temae_id.clone() {
                if let Some((of, _, _)) = self.alias.get(&id) {
                    part.temae_alias_id = Some(id);
                    part.temae_id = Some(of.clone());
                }
            }
        }
        // shelf procedures
        let switch = t.temae_id.as_ref().map(|x| self.switchers.contains(x)).unwrap_or(false);
        if switch {
            if let Some(target) = t.tana_id.as_deref().filter(|x| *x != "-" && *x != "?").and_then(|x| self.procedure_for_tana(x)) {
                let ok_alias = match &t.temae_alias_id {
                    None => Some(None),
                    Some(a) => match self.alias.get(a) {
                        // standard 薄茶/濃茶/続き薄 alias: map to the target's alias for that tea
                        Some((_, keys, tea)) if keys.iter().all(|k| *k == "tea") => Some(
                            tea.as_ref().and_then(|tea| self.tea_alias.get(&(target.clone(), tea.clone())).cloned()),
                        ),
                        _ => None,
                    },
                };
                if let Some(new_alias) = ok_alias {
                    t.temae_id = Some(target.clone());
                    t.temae_alias_id = new_alias;
                }
            }
        }
        *t != before
    }
}

impl Db {
    pub fn rules(&self) -> Result<Rules> {
        let mut r = Rules::default();
        for v in self.vocab_list("tana", true)? {
            if let Some(p) = v.parent_id {
                r.tana_parent.insert(v.id, p);
            }
        }
        let temae = self.vocab_list("temae", true)?;
        for v in &temae {
            let m = meta(v);
            if m.tana_switch == Some(true) {
                r.switchers.insert(v.id.clone());
            }
            for x in m.tana_from.iter().flatten() {
                r.by_tana.entry(x.clone()).or_insert_with(|| v.id.clone());
            }
            if m.alias_of.is_none() {
                r.mains.insert(v.id.clone());
            }
            if let Some(of) = &m.alias_of {
                let mods = m.modifiers.clone().unwrap_or_default();
                let mut keys = Vec::new();
                if mods.hearth.is_some() { keys.push("hearth"); }
                if mods.katte.is_some() { keys.push("katte"); }
                if mods.room.is_some() { keys.push("room"); }
                if mods.tea.is_some() { keys.push("tea"); }
                if mods.tana.is_some() { keys.push("tana"); }
                if mods.kinin.is_some() { keys.push("kinin"); }
                if mods.tsukimono.as_ref().map(|x| !x.is_empty()).unwrap_or(false) { keys.push("tsukimono"); }
                if keys == ["tea"] && v.origin.starts_with("pack:") {
                    r.tea_alias.entry((of.clone(), mods.tea.clone().unwrap())).or_insert_with(|| v.id.clone());
                }
                r.alias.insert(v.id.clone(), (of.clone(), keys, mods.tea.clone()));
            }
        }
        Ok(r)
    }

    /// Everything applied to a record on save: conversion of records from before v0.9,
    /// the rules above, and the derived people fields (people.rs).
    pub fn normalize_session(&self, s: &mut Session) -> Result<bool> {
        let before = s.clone();
        self.upgrade_people(s)?;
        let rules = self.rules()?;
        for t in s.temae.iter_mut() {
            rules.normalize(t);
        }
        self.derive_people(s)?;
        Ok(*s != before)
    }

    /// One pass over existing data after a pack update: the user's own aliases of a basic
    /// procedure that name a shelf follow that shelf's procedure, then every record that a
    /// rule would change is saved again. Not sent to the sync folder (every device makes
    /// the same change). Returns the number of records changed.
    pub fn normalize_all(&self) -> Result<usize> {
        let _quiet = crate::sync::Quiet::new(self);
        let rules = self.rules()?;
        // user aliases: 「長板濃茶」 = 平点前 + 長板総荘 + 濃茶 → alias of 長板総荘
        for mut v in self.vocab_list("temae", true)? {
            if v.origin != "user" {
                continue;
            }
            let m = meta(&v);
            let (Some(of), Some(tana)) = (m.alias_of.clone(), m.modifiers.as_ref().and_then(|x| x.tana.clone())) else { continue };
            if !rules.switchers.contains(&of) {
                continue;
            }
            if let Some(target) = rules.procedure_for_tana(&tana) {
                if let Some(obj) = v.meta.as_mut().and_then(|x| x.as_object_mut()) {
                    obj.insert("alias_of".into(), serde_json::Value::String(target.clone()));
                }
                if let Some(p) = &v.parent_id {
                    // keep it under the target's category in the picker
                    if let Some(tv) = self.vocab_get(target)? {
                        if tv.parent_id.as_deref() != Some(p.as_str()) {
                            v.parent_id = tv.parent_id;
                        }
                    }
                }
                self.vocab_upsert(&v)?;
            }
        }
        let rules = self.rules()?;
        let switchers: Vec<String> = rules.switchers.iter().cloned().collect();
        let ids: Vec<i64> = {
            let conn = self.conn();
            let ro = RO_HEARTHS.iter().map(|h| format!("'{h}'")).collect::<Vec<_>>().join(",");
            let sw = if switchers.is_empty() {
                "''".to_string()
            } else {
                switchers.iter().map(|x| format!("'{}'", x.replace('\'', "''"))).collect::<Vec<_>>().join(",")
            };
            let sql = format!(
                "SELECT DISTINCT t.session_id FROM temae t
                 LEFT JOIN vocab a ON a.id = t.temae_alias_id
                 WHERE (t.hearth IN ({ro}) AND t.ro_kiri IS NULL)
                    OR (t.ro_kiri IS NOT NULL AND t.hearth IS NOT NULL AND t.hearth <> '?' AND t.hearth NOT IN ({ro}))
                    OR (t.temae_id IN ({sw}) AND t.tana_id IS NOT NULL AND t.tana_id NOT IN ('-','?'))
                    OR (a.id IS NOT NULL AND json_extract(a.meta, '$.alias_of') IS NOT NULL
                        AND json_extract(a.meta, '$.alias_of') <> t.temae_id)
                    OR (a.id IS NOT NULL AND a.kind = 'temae' AND json_extract(a.meta, '$.alias_of') IS NULL
                        AND a.id <> t.temae_id)"
            );
            let mut st = conn.prepare(&sql)?;
            let v: Vec<i64> = st.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
            v
        };
        let mut n = 0;
        for id in ids {
            let Some(mut s) = self.session_get(id)? else { continue };
            let mut changed = false;
            for t in s.temae.iter_mut() {
                changed |= rules.normalize(t);
            }
            if changed {
                self.session_save(&s)?;
                n += 1;
            }
        }
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::{Pack, URASENKE_YAML};

    fn db() -> Db {
        let db = Db::open_in_memory().unwrap();
        db.pack_install(&Pack::from_yaml(URASENKE_YAML).unwrap()).unwrap();
        db.self_person_id().unwrap();
        db
    }
    fn tm(temae: &str, alias: Option<&str>, tana: Option<&str>, hearth: &str) -> Temae {
        Temae {
            temae_id: Some(temae.into()),
            temae_alias_id: alias.map(Into::into),
            tana_id: tana.map(Into::into),
            hearth: Some(hearth.into()),
            ..Default::default()
        }
    }

    #[test]
    fn shelf_records_become_shelf_procedures() {
        let db = db();
        let u = "temae.urasenke.";
        let id = db
            .session_save(&Session {
                date: Some("2026-11-01".into()),
                temae: vec![
                    // 長板総荘 薄茶 recorded the old way
                    tm(&format!("{u}hiradate"), Some(&format!("{u}hiradate.usucha")), Some("tana.urasenke.nagaita.so"), "ro"),
                    // a small shelf, no alias
                    tm(&format!("{u}hiradate"), None, Some("tana.urasenke.marujoku"), "furo"),
                    // 及台子 濃茶
                    tm(&format!("{u}hiradate"), Some(&format!("{u}hiradate.koicha")), Some("tana.urasenke.daisu.kyu"), "ro"),
                    // 貴人点 on a shelf stays 貴人点
                    tm(&format!("{u}hiradate"), Some(&format!("{u}kinindate")), Some("tana.urasenke.marujoku"), "ro"),
                    // carried in, unknown shelf: unchanged
                    tm(&format!("{u}hiradate"), Some(&format!("{u}hiradate.usucha")), Some("-"), "ro"),
                    tm(&format!("{u}hiradate"), Some(&format!("{u}hiradate.usucha")), Some("?"), "ro"),
                    // the well-bucket jar is not a shelf procedure
                    tm(&format!("{u}hiradate"), None, Some("tana.urasenke.tsurube"), "furo"),
                ],
                ..Default::default()
            })
            .unwrap();
        let s = db.session_get(id).unwrap().unwrap();
        let got: Vec<(String, Option<String>)> =
            s.temae.iter().map(|t| (t.temae_id.clone().unwrap().replace(u, ""), t.temae_alias_id.clone().map(|a| a.replace(u, "")))).collect();
        assert_eq!(got[0], ("nagaita-so".into(), Some("nagaita-so.usucha".into())));
        assert_eq!(got[1], ("tana-temae".into(), None));
        assert_eq!(got[2], ("daisu-temae".into(), Some("daisu-temae.koicha".into())));
        // 貴人点 is a procedure of its own now (and 貴人点 on a shelf stays 貴人点)
        assert_eq!(got[3], ("kinindate".into(), None));
        assert_eq!(got[4].0, "hiradate");
        assert_eq!(got[5].0, "hiradate");
        assert_eq!(got[6].0, "hiradate");
        // 炉 records got 四畳半切, 風炉 records none
        assert_eq!(s.temae[0].ro_kiri.as_deref(), Some("yojohan"));
        assert_eq!(s.temae[1].ro_kiri, None);
    }

    #[test]
    fn existing_records_and_user_aliases_are_migrated_once() {
        let db = db();
        let u = "temae.urasenke.";
        // a user alias 「長板濃茶」 defined on 平点前
        db.vocab_upsert(&Vocab {
            id: "temae.user.nagaita-koicha".into(),
            kind: "temae".into(),
            ja: "長板濃茶".into(),
            romaji: None,
            en: None,
            parent_id: Some("temae-cat.urasenke.hira".into()),
            sort: None,
            origin: "user".into(),
            archived: false,
            meta: Some(serde_json::json!({"alias_of": format!("{u}hiradate"), "modifiers": {"tea": "koicha", "tana": "tana.urasenke.nagaita.so"}})),
        })
        .unwrap();
        // records written before v0.8 (bypassing session_save's normalization)
        let sid = db.session_save(&Session { date: Some("2025-12-01".into()), ..Default::default() }).unwrap();
        db.conn()
            .execute_batch(&format!(
                "INSERT INTO temae (session_id, ord, temae_id, temae_alias_id, tana_id, hearth) VALUES
                 ({sid}, 0, '{u}hiradate', 'temae.user.nagaita-koicha', 'tana.urasenke.nagaita.so', 'ro'),
                 ({sid}, 1, '{u}hiradate', '{u}hiradate.usucha', 'tana.urasenke.shino-dana', 'ro'),
                 ({sid}, 2, '{u}hiradate', '{u}hiradate.usucha', '-', 'furo'),
                 ({sid}, 3, '{u}hiradate', '{u}kinindate', '-', 'furo'),
                 ({sid}, 4, '{u}hiradate', '{u}hiradate.tsuzuki', '-', 'furo');"
            ))
            .unwrap();
        assert_eq!(db.normalize_all().unwrap(), 1);
        let alias = db.vocab_get("temae.user.nagaita-koicha").unwrap().unwrap();
        assert_eq!(alias.meta.unwrap()["alias_of"], format!("{u}nagaita-so"));
        assert_eq!(alias.parent_id.as_deref(), Some("temae-cat.urasenke.nagaita"));
        let s = db.session_get(sid).unwrap().unwrap();
        assert_eq!(s.temae[0].temae_id.as_deref(), Some(&*format!("{u}nagaita-so")));
        assert_eq!(s.temae[0].temae_alias_id.as_deref(), Some("temae.user.nagaita-koicha"));
        assert_eq!(s.temae[1].temae_id.as_deref(), Some(&*format!("{u}tana-temae")));
        assert_eq!(s.temae[1].ro_kiri.as_deref(), Some("yojohan"));
        assert_eq!(s.temae[2].temae_id.as_deref(), Some(&*format!("{u}hiradate")));
        assert_eq!(s.temae[2].ro_kiri, None);
        assert_eq!(s.temae[3].temae_id.as_deref(), Some(&*format!("{u}kinindate")));
        assert_eq!(s.temae[3].temae_alias_id, None);
        assert_eq!(s.temae[4].temae_id.as_deref(), Some(&*format!("{u}hiradate.tsuzuki")));
        // idempotent
        assert_eq!(db.normalize_all().unwrap(), 0);
        // and statistics count the shelf procedures separately
        let cov = db.stats_coverage(&crate::stats::StatsFilter::default()).unwrap();
        assert!(cov.iter().any(|r| r.temae_id.as_deref() == Some(&*format!("{u}nagaita-so"))));
    }
}
