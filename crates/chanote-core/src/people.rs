//! Who did what in a temae row (v0.9).
//!
//! Every participant of a row is in `Temae.persons`, the user included (the person whose
//! vocab meta has `is_self`) and the host (role `teishu`). A participant has one stance
//! (`TEMAE_ROLES`) and any number of 役 (`yaku`: 貴人, 清次, 正客, 詰, or free text such as
//! 月・花・東). At 茶事・茶会 a row without participants of its own inherits the session's
//! roster and the user's role at the event; at lessons nothing is inherited.
//!
//! A row may have a 内訳 (`Temae.parts`): the procedures done inside it (the 濃茶 of a
//! 濃茶付花月, the 炭 of 炭付花月, later the 花's 薄茶) and who did them.
//!
//! `Temae.host_id / host_free / my_role / my_seat / my_role_note / my_yaku` and
//! `TemaePart.by_me` are derived here on every save (stats and filters read them).
//!
//! Records from before v0.9 (`Session.format` < 2) are converted once: the host field
//! becomes a teishu participant, my role a participant row for the user (正客 → 客 + 役 正客,
//! お詰 → 客 + 役 詰; 役 words in the role note such as 貴人 become 役), lesson rosters are
//! copied into the rows that inherited them and become lists of who was there, the row's
//! 貴人 axis is dropped, and 付物 濃茶付 / 炭付 start a 内訳 line.

use crate::model::{Session, Temae, TemaePart, TemaePerson, PEOPLE_FORMAT};
use crate::{Db, Result};

pub const EVENT_FORMS: &[&str] = &["chaji", "chakai"];

pub fn is_event(form: &str) -> bool {
    EVENT_FORMS.contains(&form)
}

/// Before-v0.9 my_role → (stance, 役)
fn stance_of(my_role: &str) -> Option<(&'static str, Option<&'static str>)> {
    Some(match my_role {
        "teishu" => ("teishu", None),
        "hanto" => ("hanto", None),
        "mizuya" => ("mizuya", None),
        "kengaku" => ("kengaku", None),
        "za" => ("za", None),
        "kyaku" => ("kyaku", None),
        "shokyaku" => ("kyaku", Some("shokyaku")),
        "tsume" => ("kyaku", Some("tsume")),
        _ => return None,
    })
}

/// The summary role used by stats and the record list (MY_ROLES).
pub fn my_role_of(role: &str, yaku: &[String]) -> Option<String> {
    match role {
        "kyaku" => Some(
            if yaku.iter().any(|y| y == "shokyaku") {
                "shokyaku"
            } else if yaku.iter().any(|y| y == "tsume") {
                "tsume"
            } else {
                "kyaku"
            }
            .into(),
        ),
        "teishu" | "hanto" | "mizuya" | "kengaku" | "za" => Some(role.into()),
        _ => None,
    }
}

/// Fixed 役 written in Japanese → their ids.
fn yaku_id(word: &str) -> Option<&'static str> {
    Some(match word {
        "貴人" | "kinin" => "kinin",
        "清次" | "kiyotsugu" => "kiyotsugu",
        "正客" | "shokyaku" => "shokyaku",
        "詰" | "お詰" | "お詰め" | "詰め" | "tsume" => "tsume",
        _ => return None,
    })
}

/// Words in a before-v0.9 role note that are 役 (others stay in the note).
const NOTE_YAKU: &[&str] = &["月", "花", "香", "炭", "東", "札元"];

fn split_note(note: &str) -> (Vec<String>, Option<String>) {
    let mut yaku = Vec::new();
    let mut rest = Vec::new();
    for w in note.split(|c: char| c.is_whitespace() || "、,/／・".contains(c)).filter(|w| !w.is_empty()) {
        if let Some(id) = yaku_id(w) {
            yaku.push(id.to_string());
        } else if NOTE_YAKU.contains(&w) {
            yaku.push(w.to_string());
        } else {
            rest.push(w);
        }
    }
    let rest = if rest.is_empty() { None } else if yaku.is_empty() { Some(note.to_string()) } else { Some(rest.join("、")) };
    (yaku, rest)
}

fn add_yaku(v: &mut Vec<String>, y: &str) {
    if !v.iter().any(|x| x == y) {
        v.push(y.to_string());
    }
}

/// Trim, map fixed words to ids, drop empties and duplicates.
pub fn clean_yaku(v: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for y in v {
        let y = y.trim();
        if y.is_empty() {
            continue;
        }
        add_yaku(&mut out, yaku_id(y).unwrap_or(y));
    }
    out
}

/// What a row without participants of its own has at a 茶事・茶会: the roster (host →
/// teishu, guest → kyaku) and the user with the role at the event.
pub fn inherited(s: &Session, self_id: &str) -> Vec<TemaePerson> {
    let mut out: Vec<TemaePerson> = s
        .persons
        .iter()
        .filter(|p| ["host", "guest", "hanto", "mizuya", "kengaku"].contains(&p.role.as_str()))
        .filter(|p| p.person_id.as_deref() != Some(self_id))
        .map(|p| TemaePerson {
            person_id: p.person_id.clone(),
            name_free: p.name_free.clone(),
            role: match p.role.as_str() {
                "host" => "teishu".into(),
                "guest" => "kyaku".into(),
                r => r.into(),
            },
            seat: p.seat,
            is_last: false,
            yaku: p.yaku.clone(),
            role_note: p.role_note.clone(),
            online: p.online,
            site_id: p.site_id.clone(),
            site_free: p.site_free.clone(),
        })
        .collect();
    if let Some((role, y)) = s.my_role.as_deref().and_then(stance_of) {
        if role == "teishu" {
            // the user hosts: a roster host would be a second one
            out.retain(|p| p.role != "teishu");
        }
        out.insert(
            0,
            TemaePerson {
                person_id: Some(self_id.into()),
                role: role.into(),
                seat: if role == "kyaku" { s.my_seat } else { None },
                yaku: y.map(|x| vec![x.to_string()]).unwrap_or_default(),
                online: s.online,
                ..Default::default()
            },
        );
    }
    out
}

/// Participants that count for a row: its own, or what it inherits at an event.
pub fn effective(s: &Session, t: &Temae, self_id: &str) -> Vec<TemaePerson> {
    if !t.persons.is_empty() {
        t.persons.clone()
    } else if is_event(&s.form) {
        inherited(s, self_id)
    } else {
        vec![]
    }
}

impl Db {
    /// Convert a record from before v0.9 (see the module comment). No-op for current ones.
    pub fn upgrade_people(&self, s: &mut Session) -> Result<bool> {
        if s.format >= PEOPLE_FORMAT {
            return Ok(false);
        }
        let me = self.self_person_id()?;
        let ev = is_event(&s.form);
        for p in s.persons.iter_mut() {
            if p.is_last {
                add_yaku(&mut p.yaku, "tsume");
                p.is_last = false;
            }
        }
        // what rows inherited before v0.9: roster guests / hanto / mizuya / kengaku
        let legacy_inh: Vec<TemaePerson> = s
            .persons
            .iter()
            .filter(|p| ["guest", "hanto", "mizuya", "kengaku"].contains(&p.role.as_str()))
            .map(|p| TemaePerson {
                person_id: p.person_id.clone(),
                name_free: p.name_free.clone(),
                role: if p.role == "guest" { "kyaku".into() } else { p.role.clone() },
                seat: p.seat,
                is_last: false,
                yaku: p.yaku.clone(),
                role_note: p.role_note.clone(),
                ..Default::default()
            })
            .collect();
        let session_host = s.persons.iter().find(|p| p.role == "host").map(|p| (p.person_id.clone(), p.name_free.clone()));
        let (s_my_role, s_my_seat) = (s.my_role.clone(), s.my_seat);

        for t in s.temae.iter_mut() {
            t.kinin = None;
            // 付物 that are procedures: a 内訳 line to say who did them
            if t.parts.is_empty() {
                t.parts = self.parts_for_tsukimono(t)?;
            }
            for p in t.persons.iter_mut() {
                if p.is_last {
                    add_yaku(&mut p.yaku, "tsume");
                    p.is_last = false;
                }
                if let Some(n) = p.role_note.clone() {
                    let (y, rest) = split_note(&n);
                    if !y.is_empty() {
                        for x in &y {
                            add_yaku(&mut p.yaku, x);
                        }
                        p.role_note = rest;
                    }
                }
            }
            if t.persons.is_empty() && ev {
                // does inheriting reproduce this row's host and my role? then keep inheriting
                let host_same = match &session_host {
                    Some((id, free)) => t.host_id == *id && (t.host_id.is_some() || t.host_free == *free),
                    None => t.host_id.is_none() && t.host_free.is_none()
                        || (t.host_id.as_deref() == Some(me.as_str()) && s_my_role.as_deref() == Some("teishu")),
                };
                let role_same = t.my_role == s_my_role
                    && (t.my_seat == s_my_seat || !matches!(t.my_role.as_deref(), Some("kyaku" | "shokyaku" | "tsume")))
                    && t.my_role_note.is_none();
                if host_same && role_same {
                    t.host_id = None;
                    t.host_free = None;
                    continue;
                }
                t.persons = legacy_inh.clone();
            } else if t.persons.is_empty() && !legacy_inh.is_empty() {
                // lesson: the roster was inherited; it becomes the row's own list
                t.persons = legacy_inh.clone();
            }
            let host_is_me = t.host_id.as_deref() == Some(me.as_str());
            if let Some(h) = t.host_id.clone().filter(|_| !host_is_me) {
                if let Some(p) = t.persons.iter_mut().find(|p| p.person_id.as_deref() == Some(h.as_str())) {
                    p.role = "teishu".into();
                    p.seat = None;
                } else {
                    t.persons.insert(0, TemaePerson { person_id: Some(h), role: "teishu".into(), ..Default::default() });
                }
            } else if t.host_id.is_none() {
                if let Some(f) = t.host_free.clone().filter(|x| !x.trim().is_empty()) {
                    t.persons.insert(0, TemaePerson { name_free: Some(f), role: "teishu".into(), ..Default::default() });
                }
            }
            let stance = if host_is_me {
                Some(("teishu", None))
            } else {
                t.my_role.as_deref().and_then(stance_of)
            };
            if let Some((role, y)) = stance {
                let (mut yaku, rest) = t.my_role_note.as_deref().map(split_note).unwrap_or_default();
                if let Some(y) = y {
                    add_yaku(&mut yaku, y);
                }
                let seat = if role == "kyaku" { t.my_seat } else { None };
                if let Some(p) = t.persons.iter_mut().find(|p| p.person_id.as_deref() == Some(me.as_str())) {
                    p.role = role.into();
                    p.seat = seat.or(p.seat);
                    for x in &yaku {
                        add_yaku(&mut p.yaku, x);
                    }
                    if rest.is_some() {
                        p.role_note = rest;
                    }
                } else {
                    t.persons.insert(
                        0,
                        TemaePerson { person_id: Some(me.clone()), role: role.into(), seat, yaku, role_note: rest, ..Default::default() },
                    );
                }
            }
        }
        if !ev {
            for p in s.persons.iter_mut() {
                if ["host", "guest", "hanto", "mizuya", "kengaku"].contains(&p.role.as_str()) {
                    p.role = "member".into();
                    p.seat = None;
                    p.yaku.clear();
                }
            }
            s.my_role = None;
            s.my_seat = None;
        }
        s.format = PEOPLE_FORMAT;
        Ok(true)
    }

    /// 内訳 lines implied by a row's 付物: 濃茶付 → 濃茶 by the host (貴人清次の濃茶 when the
    /// row is also 貴人清次), 炭付 → 初炭 (who did it unknown). Pack ids of the row's school.
    pub fn parts_for_tsukimono(&self, t: &Temae) -> Result<Vec<TemaePart>> {
        let Some(prefix) = t.temae_id.as_deref().and_then(|id| id.strip_prefix("temae.")).and_then(|x| x.split('.').next()) else {
            return Ok(vec![]);
        };
        let id = |x: &str| format!("temae.{prefix}.{x}");
        let mut out = Vec::new();
        let has = |k: &str| t.tsukimono.iter().any(|x| x == k);
        if has("koicha") {
            let pick = if has("kinin-kiyotsugu") { id("kinin-kiyotsugu.koicha") } else { id("hiradate.koicha") };
            if self.vocab_get(&pick)?.is_some() {
                out.push(TemaePart { temae_id: Some(pick), by_role: Some("teishu".into()), count: 1, ..Default::default() });
            }
        }
        if has("sumi") && self.vocab_get(&id("shozumi"))?.is_some() {
            out.push(TemaePart { temae_id: Some(id("shozumi")), count: 1, ..Default::default() });
        }
        Ok(out)
    }

    /// Recompute the derived fields of every row (host, my role, by_me) and tidy 役.
    pub fn derive_people(&self, s: &mut Session) -> Result<()> {
        let me = self.self_person_id()?;
        // the user's online flag is the record's (session.online); the user's own rows copy it
        let online = s.online;
        fn tidy_site(id: &mut Option<String>, free: &mut Option<String>) {
            if id.as_deref().is_some_and(|x| x.trim().is_empty()) { *id = None; }
            if free.as_deref().is_some_and(|x| x.trim().is_empty()) || id.is_some() { *free = None; }
        }
        for p in s.persons.iter_mut() {
            if p.person_id.as_deref() == Some(me.as_str()) { p.online = online; }
            tidy_site(&mut p.site_id, &mut p.site_free);
            if p.is_last {
                add_yaku(&mut p.yaku, "tsume");
                p.is_last = false;
            }
            p.yaku = clean_yaku(&p.yaku);
            if p.role == "guest" && p.seat == Some(1) {
                add_yaku(&mut p.yaku, "shokyaku");
            }
        }
        let snapshot = s.clone();
        for t in s.temae.iter_mut() {
            for p in t.persons.iter_mut() {
                if p.person_id.as_deref() == Some(me.as_str()) { p.online = online; }
                tidy_site(&mut p.site_id, &mut p.site_free);
                if p.is_last {
                    add_yaku(&mut p.yaku, "tsume");
                    p.is_last = false;
                }
                p.yaku = clean_yaku(&p.yaku);
                if p.role != "kyaku" {
                    p.seat = None;
                    p.yaku.retain(|y| y != "shokyaku" && y != "tsume");
                } else if p.seat == Some(1) {
                    // the first seat is the 正客
                    add_yaku(&mut p.yaku, "shokyaku");
                } else if p.seat.is_none() && p.yaku.iter().any(|y| y == "shokyaku") {
                    p.seat = Some(1);
                }
            }
            t.kinin = None;
            let eff = effective(&snapshot, t, &me);
            let host = eff.iter().find(|p| p.role == "teishu");
            t.host_id = host.and_then(|p| p.person_id.clone());
            t.host_free = host.filter(|p| p.person_id.is_none()).and_then(|p| p.name_free.clone());
            let mine = eff.iter().find(|p| p.person_id.as_deref() == Some(me.as_str()));
            t.my_role = mine.and_then(|p| my_role_of(&p.role, &p.yaku));
            t.my_seat = mine.and_then(|p| p.seat);
            t.my_role_note = mine.and_then(|p| p.role_note.clone());
            t.my_yaku = mine.map(|p| p.yaku.clone()).unwrap_or_default();
            let my_stance = mine.map(|p| p.role.clone());
            for part in t.parts.iter_mut() {
                if part.count < 1 {
                    part.count = 1;
                }
                part.by_me = match (&part.person_id, &part.name_free) {
                    (Some(p), _) => *p == me,
                    (None, Some(n)) if !n.trim().is_empty() => false,
                    _ => part.by_role.is_some() && part.by_role == my_stance,
                };
            }
        }
        Ok(())
    }

    /// Convert every record from before v0.9 (first start of v0.9 on this device). Not
    /// sent to the sync folder: every device converts its own copy the same way, and
    /// records from older versions arriving later are converted on receipt.
    pub fn upgrade_people_all(&self) -> Result<usize> {
        let _quiet = crate::sync::Quiet::new(self);
        let ids: Vec<i64> = {
            let conn = self.conn();
            let mut st = conn.prepare("SELECT id FROM session WHERE format < ?1")?;
            let v: Vec<i64> = st.query_map([PEOPLE_FORMAT], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
            v
        };
        let mut n = 0;
        for id in ids {
            if let Some(s) = self.session_get(id)? {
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
    use crate::model::{SessionPerson, Vocab};

    fn db() -> Db {
        let db = Db::open_in_memory().unwrap();
        db.pack_install(&crate::pack::Pack::from_yaml(crate::pack::URASENKE_YAML).unwrap()).unwrap();
        for (id, ja) in [("person.a", "Aさん"), ("person.b", "Bさん"), ("person.t", "先生")] {
            db.vocab_upsert(&Vocab { id: id.into(), kind: "person".into(), ja: ja.into(), romaji: None, en: None, parent_id: None, sort: None, origin: "user".into(), archived: false, meta: None }).unwrap();
        }
        db
    }

    fn me(db: &Db) -> String {
        db.self_person_id().unwrap()
    }

    #[test]
    fn host_and_my_role_become_participants() {
        let db = db();
        let me = me(&db);
        let s = Session {
            date: Some("2026-11-30".into()),
            form: "koshukai".into(),
            persons: vec![SessionPerson { person_id: Some("person.t".into()), role: "teacher".into(), ..Default::default() }],
            temae: vec![
                Temae {
                    temae_id: Some("temae.urasenke.kagetsu.kinin-kiyotsugu-koicha".into()),
                    host_id: Some("person.a".into()),
                    my_role: Some("shokyaku".into()),
                    my_seat: Some(1),
                    my_role_note: Some("貴人".into()),
                    kinin: Some("kiyotsugu".into()),
                    tsukimono: vec!["kinin-kiyotsugu".into(), "koicha".into()],
                    persons: vec![TemaePerson { person_id: Some("person.b".into()), role: "kyaku".into(), seat: Some(2), role_note: Some("清次".into()), ..Default::default() }],
                    ..Default::default()
                },
                Temae {
                    temae_id: Some("temae.urasenke.kagetsu.kinin-kiyotsugu-koicha".into()),
                    host_id: Some(me.clone()),
                    my_role: Some("teishu".into()),
                    tsukimono: vec!["kinin-kiyotsugu".into(), "koicha".into()],
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let id = db.session_save(&s).unwrap();
        let got = db.session_get(id).unwrap().unwrap();
        assert_eq!(got.format, PEOPLE_FORMAT);
        let t0 = &got.temae[0];
        let mine = t0.persons.iter().find(|p| p.person_id.as_deref() == Some(me.as_str())).unwrap();
        assert_eq!((mine.role.as_str(), mine.seat), ("kyaku", Some(1)));
        assert_eq!(mine.yaku, vec!["kinin".to_string(), "shokyaku".to_string()]);
        assert_eq!(mine.role_note, None);
        let b = t0.persons.iter().find(|p| p.person_id.as_deref() == Some("person.b")).unwrap();
        assert_eq!(b.yaku, vec!["kiyotsugu".to_string()]);
        assert!(t0.persons.iter().any(|p| p.person_id.as_deref() == Some("person.a") && p.role == "teishu"));
        assert_eq!(t0.host_id.as_deref(), Some("person.a"));
        assert_eq!(t0.my_role.as_deref(), Some("shokyaku"));
        assert_eq!(t0.my_yaku, vec!["kinin".to_string(), "shokyaku".to_string()]);
        // 濃茶付 + 貴人清次 → 内訳 貴人清次の濃茶 by the host
        assert_eq!(t0.parts.len(), 1);
        assert_eq!(t0.parts[0].temae_id.as_deref(), Some("temae.urasenke.kinin-kiyotsugu"));
        assert_eq!(t0.parts[0].temae_alias_id.as_deref(), Some("temae.urasenke.kinin-kiyotsugu.koicha"));
        assert!(!t0.parts[0].by_me);
        let t1 = &got.temae[1];
        assert_eq!(t1.my_role.as_deref(), Some("teishu"));
        assert_eq!(t1.host_id.as_deref(), Some(me.as_str()));
        assert!(t1.parts[0].by_me, "the 濃茶 by the host was mine");
        // saving again changes nothing
        let id2 = db.session_save(&got).unwrap();
        assert_eq!(db.session_get(id2).unwrap().unwrap(), got);
    }

    #[test]
    fn event_rows_keep_inheriting_and_lesson_rosters_become_members() {
        let db = db();
        let me = me(&db);
        let chaji = Session {
            date: Some("2026-11-01".into()),
            form: "chaji".into(),
            my_role: Some("teishu".into()),
            persons: vec![
                SessionPerson { person_id: Some("person.a".into()), role: "guest".into(), seat: Some(1), ..Default::default() },
                SessionPerson { person_id: Some("person.b".into()), role: "guest".into(), seat: Some(2), is_last: true, ..Default::default() },
            ],
            temae: vec![
                Temae { temae_id: Some("temae.urasenke.shozumi".into()), host_id: Some(me.clone()), my_role: Some("teishu".into()), ..Default::default() },
                // 薄茶 by someone else: becomes its own list
                Temae { temae_id: Some("temae.urasenke.hiradate.usucha".into()), host_free: Some("半東さん".into()), my_role: Some("kengaku".into()), ..Default::default() },
            ],
            ..Default::default()
        };
        let id = db.session_save(&chaji).unwrap();
        let got = db.session_get(id).unwrap().unwrap();
        assert!(got.temae[0].persons.is_empty(), "still inherits");
        assert_eq!(got.temae[0].my_role.as_deref(), Some("teishu"));
        assert_eq!(got.persons[1].yaku, vec!["tsume".to_string()]);
        let t1 = &got.temae[1];
        assert_eq!(t1.persons.len(), 4);
        assert_eq!(t1.host_free.as_deref(), Some("半東さん"));
        assert_eq!(t1.my_role.as_deref(), Some("kengaku"));

        let lesson = Session {
            date: Some("2026-11-02".into()),
            form: "temae".into(),
            my_role: Some("kyaku".into()),
            persons: vec![SessionPerson { person_id: Some("person.a".into()), role: "guest".into(), seat: Some(2), ..Default::default() }],
            temae: vec![Temae { temae_id: Some("temae.urasenke.karamono".into()), host_id: Some("person.b".into()), my_role: Some("kyaku".into()), my_seat: Some(1), ..Default::default() }],
            ..Default::default()
        };
        let id = db.session_save(&lesson).unwrap();
        let got = db.session_get(id).unwrap().unwrap();
        assert_eq!(got.persons[0].role, "member");
        assert_eq!(got.my_role, None);
        let t = &got.temae[0];
        assert_eq!(t.persons.len(), 3); // me, host, A
        assert_eq!(t.my_role.as_deref(), Some("shokyaku")); // seat 1 = 正客
        assert_eq!(t.host_id.as_deref(), Some("person.b"));
    }

    #[test]
    fn current_records_are_not_converted() {
        let db = db();
        let me = me(&db);
        let s = Session {
            date: Some("2026-12-01".into()),
            format: PEOPLE_FORMAT,
            temae: vec![Temae {
                temae_id: Some("temae.urasenke.kinindate".into()),
                // stale derived values from the UI are ignored
                host_id: Some("person.b".into()),
                my_role: Some("teishu".into()),
                persons: vec![
                    TemaePerson { person_id: Some("person.a".into()), role: "teishu".into(), ..Default::default() },
                    TemaePerson { person_id: Some(me.clone()), role: "kyaku".into(), seat: Some(1), yaku: vec!["貴人".into(), " ".into()], ..Default::default() },
                ],
                parts: vec![TemaePart { temae_id: Some("temae.urasenke.hiradate.usucha".into()), person_id: Some(me.clone()), count: 2, ..Default::default() }],
                ..Default::default()
            }],
            ..Default::default()
        };
        let id = db.session_save(&s).unwrap();
        let t = &db.session_get(id).unwrap().unwrap().temae[0];
        assert_eq!(t.host_id.as_deref(), Some("person.a"));
        assert_eq!(t.my_role.as_deref(), Some("shokyaku"));
        assert_eq!(t.my_yaku, vec!["kinin".to_string(), "shokyaku".to_string()]);
        assert_eq!(t.parts[0].temae_id.as_deref(), Some("temae.urasenke.hiradate"));
        assert_eq!(t.parts[0].temae_alias_id.as_deref(), Some("temae.urasenke.hiradate.usucha"));
        assert!(t.parts[0].by_me);
        assert_eq!(t.parts[0].count, 2);
    }

    /// A record from a device still on v0.8 (sync event / old export) has no `format`.
    #[test]
    fn records_from_older_versions_are_converted_on_receipt() {
        let db = db();
        let json = r#"{"date":"2026-11-30","date_prec":"day","place_id":null,"place_note":null,"form":"temae",
            "practice":true,"online":false,"note":null,"persons":[],
            "temae":[{"time":null,"temae_id":"temae.urasenke.karamono","temae_alias_id":null,"temae_free":null,
              "host_id":"person.a","host_free":null,"teacher_id":null,"my_role":"kyaku","my_role_note":null,"my_seat":2,
              "hearth":"ro","katte":"jun","room":null,"tea":"koicha","tana_id":"-","tana_free":null,"kinin":null,"note":null,
              "persons":[{"person_id":"person.b","name_free":null,"role":"kyaku","seat":1,"is_last":false,"role_note":null}],
              "tsukimono":[],"tools":[]}]}"#;
        let s: Session = serde_json::from_str(json).unwrap();
        assert_eq!(s.format, 0);
        let id = db.session_save(&s).unwrap();
        let got = db.session_get(id).unwrap().unwrap();
        assert_eq!(got.format, PEOPLE_FORMAT);
        let t = &got.temae[0];
        assert_eq!(t.persons.len(), 3);
        assert_eq!(t.my_role.as_deref(), Some("kyaku"));
        assert_eq!(t.my_seat, Some(2));
        assert_eq!(t.host_id.as_deref(), Some("person.a"));
        // what this version writes carries the format and no old fields
        let out = serde_json::to_value(&got).unwrap();
        assert_eq!(out["format"], PEOPLE_FORMAT);
        assert!(out["temae"][0].get("kinin").is_none());
        assert!(out["temae"][0]["persons"][0].get("is_last").is_none());
    }

    #[test]
    fn notes_with_yaku_words() {
        assert_eq!(split_note("貴人"), (vec!["kinin".to_string()], None));
        assert_eq!(split_note("月・花"), (vec!["月".to_string(), "花".to_string()], None));
        assert_eq!(split_note("初めての講習"), (vec![], Some("初めての講習".to_string())));
        assert_eq!(split_note("貴人 緊張した"), (vec!["kinin".to_string()], Some("緊張した".to_string())));
    }
}
