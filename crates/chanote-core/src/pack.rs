//! School packs: YAML files describing a school's vocabulary (temae, tana, hearth ...).
//! See packs/urasenke.yaml for the format.

use crate::model::{AxisValues, TemaeMeta, Vocab};
use crate::{Db, Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pack {
    pub id: String,
    pub version: String,
    pub name: LocalizedName,
    #[serde(default)]
    pub categories: Vec<Category>,
    #[serde(default)]
    pub temae: Vec<PackTemae>,
    #[serde(default)]
    pub tana: Vec<PackItem>,
    #[serde(default)]
    pub hearth: Vec<PackItem>,
    /// Utensil categories (茶碗, 薄器, ...). Users add tools under these.
    #[serde(default)]
    pub tool_categories: Vec<PackItem>,
    /// Kinds of 茶事 / 茶会 (form = chaji | chakai).
    #[serde(default)]
    pub event_kinds: Vec<PackEvent>,
    /// Order of the school's textbooks, for the list of procedure notes.
    #[serde(default)]
    pub curriculum: Vec<CurGroup>,
}

/// A volume (or group of volumes) of the textbooks.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurGroup {
    #[serde(default)]
    pub vol: Option<String>,
    pub ja: String,
    /// kyosoku | shichijishiki | shikaden | okuden
    pub bucket: String,
    #[serde(default)]
    pub sections: Option<Vec<String>>,
    pub items: Vec<CurItem>,
}

/// A procedure of a volume: a temae id, or a named item that is not a temae (中置, 大炉 …).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CurItem {
    Temae(String),
    Full {
        #[serde(default)]
        temae: Option<String>,
        #[serde(default)]
        ja: Option<String>,
        #[serde(default)]
        also: Vec<String>,
        #[serde(default)]
        sections: Option<Vec<String>>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackEvent {
    pub id: String,
    pub form: String,
    pub ja: String,
    #[serde(default)]
    pub romaji: Option<String>,
    #[serde(default)]
    pub en: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalizedName {
    pub ja: String,
    #[serde(default)]
    pub romaji: Option<String>,
    #[serde(default)]
    pub en: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub ja: String,
    #[serde(default)]
    pub romaji: Option<String>,
    #[serde(default)]
    pub en: Option<String>,
    #[serde(default)]
    pub parent: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackItem {
    pub id: String,
    pub ja: String,
    #[serde(default)]
    pub romaji: Option<String>,
    #[serde(default)]
    pub en: Option<String>,
    #[serde(default)]
    pub parent: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackTemae {
    pub id: String,
    pub ja: String,
    #[serde(default)]
    pub romaji: Option<String>,
    #[serde(default)]
    pub en: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub defaults: Option<AxisValues>,
    #[serde(default)]
    pub alias_of: Option<String>,
    #[serde(default)]
    pub modifiers: Option<AxisValues>,
    #[serde(default)]
    pub tana_from: Option<Vec<String>>,
    #[serde(default)]
    pub tana_switch: bool,
}

impl Pack {
    pub fn from_yaml(s: &str) -> Result<Pack> {
        let p: Pack = serde_yaml_ng::from_str(s)?;
        p.validate()?;
        Ok(p)
    }

    fn validate(&self) -> Result<()> {
        let temae_ids: std::collections::HashSet<&str> =
            self.temae.iter().map(|t| t.id.as_str()).collect();
        let cat_ids: std::collections::HashSet<&str> =
            self.categories.iter().map(|c| c.id.as_str()).collect();
        for t in &self.temae {
            if let Some(a) = &t.alias_of {
                if !temae_ids.contains(a.as_str()) {
                    return Err(Error::Pack(format!("{}: alias_of {} not in pack", t.id, a)));
                }
            }
            if let Some(c) = &t.category {
                if !cat_ids.contains(c.as_str()) {
                    return Err(Error::Pack(format!("{}: category {} not defined", t.id, c)));
                }
            }
        }
        let tana_ids: std::collections::HashSet<&str> = self.tana.iter().map(|t| t.id.as_str()).collect();
        for t in &self.temae {
            for x in t.tana_from.iter().flatten() {
                if !tana_ids.contains(x.strip_prefix("tana.").unwrap_or(x)) {
                    return Err(Error::Pack(format!("{}: tana_from {} not in pack", t.id, x)));
                }
            }
        }
        for g in &self.curriculum {
            if !["kyosoku", "shichijishiki", "shikaden", "okuden"].contains(&g.bucket.as_str()) {
                return Err(Error::Pack(format!("curriculum {}: unknown bucket {}", g.ja, g.bucket)));
            }
            for it in &g.items {
                let (temae, ja) = match it {
                    CurItem::Temae(t) => (Some(t), None),
                    CurItem::Full { temae, ja, .. } => (temae.as_ref(), ja.as_ref()),
                };
                if let Some(t) = temae {
                    if !temae_ids.contains(t.as_str()) {
                        return Err(Error::Pack(format!("curriculum {}: temae {} not in pack", g.ja, t)));
                    }
                } else if ja.is_none() {
                    return Err(Error::Pack(format!("curriculum {}: an item needs temae or ja", g.ja)));
                }
            }
        }
        for e in &self.event_kinds {
            if e.form != "chaji" && e.form != "chakai" {
                return Err(Error::Pack(format!("event {}: form must be chaji or chakai", e.id)));
            }
        }
        Ok(())
    }

    /// Id of a temae in this pack: `temae.<pack>.<id>`.
    pub fn temae_id(&self, id: &str) -> String {
        format!("temae.{}.{}", self.id, id)
    }
    pub fn cat_id(&self, id: &str) -> String {
        format!("temae-cat.{}.{}", self.id, id)
    }
    pub fn tana_id(&self, id: &str) -> String {
        format!("tana.{}.{}", self.id, id)
    }
    pub fn event_id(&self, id: &str) -> String {
        format!("event.{}.{}", self.id, id)
    }
    /// Axis values as written in the pack (`tana: daisu.shin` or `tana: "-"`) → stored form.
    fn axes(&self, a: &Option<AxisValues>) -> Option<AxisValues> {
        a.as_ref().map(|a| AxisValues {
            tana: a.tana.as_ref().map(|t| {
                if t == "-" || t == "?" { t.clone() }
                else { self.tana_id(t.strip_prefix("tana.").unwrap_or(t)) }
            }),
            ..a.clone()
        })
    }

    /// The curriculum as stored on the school row: items resolved to
    /// `{ temae: <scoped id> | null, ja, also, sections }`.
    fn curriculum_json(&self) -> serde_json::Value {
        let ja_of = |id: &str| self.temae.iter().find(|t| t.id == id).map(|t| t.ja.clone()).unwrap_or_default();
        serde_json::Value::Array(self.curriculum.iter().map(|g| {
            let items: Vec<serde_json::Value> = g.items.iter().map(|it| match it {
                CurItem::Temae(t) => json!({ "temae": self.temae_id(t), "ja": ja_of(t), "also": [], "sections": null }),
                CurItem::Full { temae, ja, also, sections } => json!({
                    "temae": temae.as_ref().map(|t| self.temae_id(t)),
                    "ja": ja.clone().unwrap_or_else(|| temae.as_deref().map(ja_of).unwrap_or_default()),
                    "also": also,
                    "sections": sections,
                }),
            }).collect();
            json!({ "vol": g.vol, "ja": g.ja, "bucket": g.bucket, "sections": g.sections, "items": items })
        }).collect())
    }

    /// Flatten into vocab rows. Ids are `<kind>.<pack>.<id>` for temae, categories and
    /// shelves (so two schools' "karamono" never collide); hearths and utensil categories
    /// are shared across schools and stay `<kind>.<id>`.
    pub fn to_vocab(&self) -> Vec<Vocab> {
        let origin = format!("pack:{}", self.id);
        let mut out = Vec::new();
        let mk = |id: String, kind: &str, ja: &str, romaji: &Option<String>, en: &Option<String>,
                  parent: Option<String>, sort: i64, meta: Option<serde_json::Value>| Vocab {
            id,
            kind: kind.into(),
            ja: ja.into(),
            romaji: romaji.clone(),
            en: en.clone(),
            parent_id: parent,
            sort: Some(sort),
            origin: origin.clone(),
            archived: false,
            meta,
        };

        out.push(mk(
            format!("school.{}", self.id), "school", &self.name.ja, &self.name.romaji,
            &self.name.en, None, 0, Some(json!({"version": self.version, "curriculum": self.curriculum_json()})),
        ));
        // categories live in the temae kind as group headers (parent for temae rows)
        for (i, c) in self.categories.iter().enumerate() {
            out.push(mk(
                self.cat_id(&c.id), "temae-cat", &c.ja, &c.romaji, &c.en,
                c.parent.as_ref().map(|p| self.cat_id(p)), i as i64, None,
            ));
        }
        for (i, t) in self.temae.iter().enumerate() {
            let meta = TemaeMeta {
                category: t.category.clone(),
                defaults: self.axes(&t.defaults),
                alias_of: t.alias_of.as_ref().map(|a| self.temae_id(a)),
                modifiers: self.axes(&t.modifiers),
                tana_from: t.tana_from.as_ref().map(|v| {
                    v.iter().map(|x| self.tana_id(x.strip_prefix("tana.").unwrap_or(x))).collect()
                }),
                tana_switch: if t.tana_switch { Some(true) } else { None },
            };
            out.push(mk(
                self.temae_id(&t.id), "temae", &t.ja, &t.romaji, &t.en,
                t.category.as_ref().map(|c| self.cat_id(c)), i as i64,
                Some(serde_json::to_value(meta).unwrap()),
            ));
        }
        for (i, x) in self.tana.iter().enumerate() {
            out.push(mk(
                self.tana_id(&x.id), "tana", &x.ja, &x.romaji, &x.en,
                x.parent.as_ref().map(|p| self.tana_id(p)), i as i64, None,
            ));
        }
        for (i, x) in self.hearth.iter().enumerate() {
            out.push(mk(
                format!("hearth.{}", x.id), "hearth", &x.ja, &x.romaji, &x.en, None, i as i64, None,
            ));
        }
        for (i, x) in self.tool_categories.iter().enumerate() {
            out.push(mk(
                format!("tool-cat.{}", x.id), "tool-cat", &x.ja, &x.romaji, &x.en, None, i as i64, None,
            ));
        }
        for (i, x) in self.event_kinds.iter().enumerate() {
            out.push(mk(
                self.event_id(&x.id), "event-kind", &x.ja, &x.romaji, &x.en, None, i as i64,
                Some(json!({"form": x.form})),
            ));
        }
        out
    }
}

impl Db {
    /// Install or upgrade a pack. Only rows with origin 'pack:<id>' are touched;
    /// user-added rows are left alone. Returns true if anything was written.
    pub fn pack_install(&self, pack: &Pack) -> Result<bool> {
        let installed: Option<String> = {
            let conn = self.conn();
            conn.query_row(
                "SELECT pack_version FROM pack_installed WHERE pack_id = ?1",
                [&pack.id],
                |r| r.get(0),
            )
            .ok()
        };
        if installed.as_deref() == Some(pack.version.as_str()) {
            return Ok(false);
        }
        // order: parents (school, categories, tana parents) before children — to_vocab already
        // emits categories before temae; tana parents must precede children in the YAML.
        // Pack rows are the same on every device: never sent to the sync folder.
        let _quiet = crate::sync::Quiet::new(self);
        for v in pack.to_vocab() {
            // rows the user edited in the app (meta.pinned) keep their values
            if let Some(existing) = self.vocab_get(&v.id)? {
                let pinned = existing.meta.as_ref().and_then(|m| m.get("pinned")).and_then(|x| x.as_bool()) == Some(true);
                if pinned {
                    // the user's edits win, but structural keys follow the pack
                    let mut keep = existing.clone();
                    if let (Some(dst), Some(src)) = (keep.meta.as_mut().and_then(|m| m.as_object_mut()), v.meta.as_ref().and_then(|m| m.as_object())) {
                        for k in ["tana_from", "tana_switch"] {
                            match src.get(k) {
                                Some(x) => { dst.insert(k.into(), x.clone()); }
                                None => { dst.remove(k); }
                            }
                        }
                    }
                    if keep != existing {
                        self.vocab_upsert(&keep)?;
                    }
                    continue;
                }
            }
            self.vocab_upsert(&v)?;
        }
        self.conn().execute(
            "INSERT INTO pack_installed (pack_id, pack_version) VALUES (?1, ?2)
             ON CONFLICT(pack_id) DO UPDATE SET pack_version = excluded.pack_version,
               installed_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')",
            [&pack.id, &pack.version],
        )?;
        Ok(true)
    }
}

impl Db {
    /// Restore one row to the pack's definition (drops the user's edits / pin).
    pub fn pack_reset_row(&self, pack: &Pack, id: &str) -> Result<bool> {
        match pack.to_vocab().into_iter().find(|v| v.id == id) {
            Some(v) => {
                self.vocab_upsert(&v)?;
                Ok(true)
            }
            None => Ok(false),
        }
    }
}

/// The Urasenke pack shipped with the app.
pub const URASENKE_YAML: &str = include_str!("../../../packs/urasenke.yaml");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urasenke_pack_parses_and_installs() {
        let pack = Pack::from_yaml(URASENKE_YAML).unwrap();
        assert_eq!(pack.id, "urasenke");
        let db = Db::open_in_memory().unwrap();
        assert!(db.pack_install(&pack).unwrap());
        assert!(!db.pack_install(&pack).unwrap()); // same version → no-op

        let temae = db.vocab_list("temae", false).unwrap();
        assert!(temae.len() > 50, "got {}", temae.len());
        // every alias resolves
        for t in &temae {
            let r = db.resolve_temae(&t.id).unwrap();
            assert!(db.vocab_get(&r.temae_id).unwrap().is_some());
        }
        // spot checks from the spec
        let r = db.resolve_temae("temae.urasenke.karamono").unwrap();
        assert_eq!(r.axes.tea.as_deref(), Some("koicha"));
        let r = db.resolve_temae("temae.urasenke.kagetsu.koicha").unwrap();
        assert_eq!(r.temae_id, "temae.urasenke.kagetsu");
        assert_eq!(r.axes.tea.as_deref(), Some("koicha"));
        let r = db.resolve_temae("temae.urasenke.kinin-kiyotsugu").unwrap();
        assert_eq!(r.axes.kinin.as_deref(), Some("kiyotsugu"));
        let r = db.resolve_temae("temae.urasenke.shin-no-gyo").unwrap();
        assert_eq!(r.axes.tana.as_deref(), Some("tana.urasenke.daisu.shin"));
        assert!(db.vocab_get("tana.urasenke.daisu.shin").unwrap().is_some());
        // a procedure done only with one shelf (group) prefills it: 台子点前 → 台子
        let r = db.resolve_temae("temae.urasenke.daisu-temae.usucha").unwrap();
        assert_eq!(r.axes.tana.as_deref(), Some("tana.urasenke.daisu"));
        // 御所籠 is an alias of 色紙点
        let r = db.resolve_temae("temae.urasenke.gosho-kago").unwrap();
        assert_eq!(r.temae_id, "temae.urasenke.shikishidate");
        for id in ["homa", "sen-yu", "sanyu", "setsugekka"] {
            assert!(db.vocab_get(&format!("temae.urasenke.{id}")).unwrap().is_some(), "{id}");
        }
        assert!(db.vocab_list("tool-cat", false).unwrap().len() >= 7);
        for id in ["shouwa", "seiyu", "hanayose", "haigata"] {
            assert!(db.vocab_get(&format!("temae.urasenke.{id}")).unwrap().is_some(), "{id}");
        }
        let r = db.resolve_temae("temae.urasenke.shaza.higashi-kinin").unwrap();
        assert_eq!(r.temae_id, "temae.urasenke.shaza");
        assert_eq!(r.axes.kinin.as_deref(), Some("kinindate"));
        let ev = db.vocab_list("event-kind", false).unwrap();
        assert!(ev.len() >= 15);
        assert_eq!(ev[0].id, "event.urasenke.shogo");
        assert_eq!(ev[0].meta.as_ref().unwrap()["form"], "chaji");
        // the textbook order is stored on the school row
        let school = db.vocab_get("school.urasenke").unwrap().unwrap();
        let cur = school.meta.as_ref().unwrap()["curriculum"].as_array().unwrap().clone();
        assert!(cur.len() >= 30);
        assert_eq!(cur[0]["items"][0]["temae"], "temae.urasenke.bonryaku");
        assert_eq!(cur[0]["items"][0]["ja"], "盆略点前");
        let nakaoki = cur.iter().find(|g| g["ja"] == "中置").unwrap();
        assert!(nakaoki["items"][0]["temae"].is_null());
        for g in &cur {
            for it in g["items"].as_array().unwrap() {
                if let Some(t) = it["temae"].as_str() { assert!(db.vocab_get(t).unwrap().is_some(), "{t}"); }
            }
        }
    }

    #[test]
    fn pinned_rows_survive_pack_upgrade_and_can_be_reset() {
        let pack = Pack::from_yaml(URASENKE_YAML).unwrap();
        let db = Db::open_in_memory().unwrap();
        db.pack_install(&pack).unwrap();
        let mut row = db.vocab_get("temae.urasenke.karamono").unwrap().unwrap();
        let mut meta = row.meta.take().unwrap();
        meta["defaults"]["tea"] = serde_json::Value::String("usucha".into());
        meta["pinned"] = serde_json::Value::Bool(true);
        row.meta = Some(meta);
        db.vocab_upsert(&row).unwrap();
        let mut newer = pack.clone();
        newer.version = "999".into();
        db.pack_install(&newer).unwrap();
        assert_eq!(db.resolve_temae("temae.urasenke.karamono").unwrap().axes.tea.as_deref(), Some("usucha"));
        assert!(db.pack_reset_row(&newer, "temae.urasenke.karamono").unwrap());
        assert_eq!(db.resolve_temae("temae.urasenke.karamono").unwrap().axes.tea.as_deref(), Some("koicha"));
        assert!(!db.pack_reset_row(&newer, "temae.nope").unwrap());
    }

    #[test]
    fn user_rows_survive_pack_upgrade() {
        let pack = Pack::from_yaml(URASENKE_YAML).unwrap();
        let db = Db::open_in_memory().unwrap();
        db.pack_install(&pack).unwrap();
        db.vocab_upsert(&Vocab {
            id: "temae.user.my-ikea".into(),
            kind: "temae".into(),
            ja: "IKEA棚点前".into(),
            romaji: None,
            en: None,
            parent_id: None,
            sort: None,
            origin: "user".into(),
            archived: false,
            meta: None,
        })
        .unwrap();
        let mut newer = pack.clone();
        newer.version = "999".into();
        assert!(db.pack_install(&newer).unwrap());
        assert!(db.vocab_get("temae.user.my-ikea").unwrap().is_some());
    }
}
