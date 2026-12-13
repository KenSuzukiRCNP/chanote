//! Serde types shared between Rust and the frontend (mirrored in src/lib/types.ts).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Vocab {
    pub id: String,
    pub kind: String,
    pub ja: String,
    #[serde(default)]
    pub romaji: Option<String>,
    #[serde(default)]
    pub en: Option<String>,
    #[serde(default)]
    pub parent_id: Option<String>,
    #[serde(default)]
    pub sort: Option<i64>,
    #[serde(default = "default_origin")]
    pub origin: String,
    #[serde(default)]
    pub archived: bool,
    /// Kind-specific attributes (see design doc §2.2). Stored as JSON text.
    #[serde(default)]
    pub meta: Option<serde_json::Value>,
}

fn default_origin() -> String {
    "user".into()
}

/// Attributes a temae vocab entry may carry in `meta`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct TemaeMeta {
    /// hira | konarai.mae8 | konarai.ato8 | sumi | ouyou | chabako | shikaden | okuden | shichijishiki
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Default axis values applied when this temae is chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defaults: Option<AxisValues>,
    /// If set, this entry is an alias: the record stores `alias_of` as temae_id
    /// and this id as temae_alias_id, and `modifiers` are applied on top of defaults.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias_of: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modifiers: Option<AxisValues>,
    /// Shelves this procedure is done with (tana ids; a group includes its children).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tana_from: Option<Vec<String>>,
    /// A basic procedure (平点前): recorded with a shelf from another procedure's
    /// `tana_from`, it is stored as that procedure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tana_switch: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct AxisValues {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hearth: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub katte: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tea: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tana: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kinin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tsukimono: Option<Vec<String>>,
}

impl AxisValues {
    /// `other` wins where it is set.
    pub fn overlay(&self, other: &AxisValues) -> AxisValues {
        AxisValues {
            hearth: other.hearth.clone().or_else(|| self.hearth.clone()),
            katte: other.katte.clone().or_else(|| self.katte.clone()),
            room: other.room.clone().or_else(|| self.room.clone()),
            tea: other.tea.clone().or_else(|| self.tea.clone()),
            tana: other.tana.clone().or_else(|| self.tana.clone()),
            kinin: other.kinin.clone().or_else(|| self.kinin.clone()),
            tsukimono: other.tsukimono.clone().or_else(|| self.tsukimono.clone()),
        }
    }
}

/// Result of resolving a temae choice (possibly an alias) into stored ids + prefilled axes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResolvedTemae {
    pub temae_id: String,
    pub temae_alias_id: Option<String>,
    pub axes: AxisValues,
}

/// Session forms (what happened). `practice` says whether it was a rehearsal / lesson.
pub const SESSION_FORMS: &[&str] = &["temae", "chaji", "chakai", "koshukai", "?"];
/// My role at an event or in a temae. `tsume` = last guest (お詰).
pub const MY_ROLES: &[&str] = &["teishu", "hanto", "mizuya", "shokyaku", "kyaku", "tsume", "kengaku", "za", "-"];
/// Roles in the session roster. Roles other than teacher / member are used for 茶事・茶会;
/// `member` = was there (lessons, 講習会), a candidate for the rows' participants.
pub const SESSION_ROLES: &[&str] = &["teacher", "host", "guest", "hanto", "mizuya", "kengaku", "member"];
/// Stance of a participant in a temae row (v0.9). `?` = unknown (there was a role, not
/// recorded); `za` (v0.9.2) = in the party of a 七事式 where roles are not fixed (花月 …).
pub const TEMAE_ROLES: &[&str] = &["teishu", "hanto", "mizuya", "kyaku", "kengaku", "za", "?"];
/// 役 with a fixed meaning (others are free text): 貴人, 清次, 正客, 詰.
pub const YAKU_FIXED: &[&str] = &["kinin", "kiyotsugu", "shokyaku", "tsume"];
/// Current format of the people data in a session (v0.9: participants incl. self and host,
/// 役, 内訳). Records with a lower value are converted on save (see people.rs).
pub const PEOPLE_FORMAT: i64 = 2;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Session {
    #[serde(default)]
    pub id: Option<i64>,
    /// Global id (stable across devices; used by sync). Assigned on first save.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uid: Option<String>,
    pub date: Option<String>,
    #[serde(default = "default_date_prec")]
    pub date_prec: String,
    pub place_id: Option<String>,
    pub place_note: Option<String>,
    /// temae | chaji | chakai | koshukai | "?"
    #[serde(default = "default_form")]
    pub form: String,
    /// Kind of event (vocab id of kind `event-kind`, e.g. event.urasenke.shogo), "?" or None.
    #[serde(default)]
    pub event_kind: Option<String>,
    /// Lesson / rehearsal (true) or the real thing (false).
    #[serde(default = "default_true")]
    pub practice: bool,
    /// My role at the event as a whole (teishu | hanto | mizuya | shokyaku | kyaku | tsume | kengaku | -).
    #[serde(default)]
    pub my_role: Option<String>,
    #[serde(default)]
    pub my_seat: Option<i64>,
    /// Joined remotely (place_id is still the group's place).
    #[serde(default)]
    pub online: bool,
    pub note: Option<String>,
    #[serde(default)]
    pub persons: Vec<SessionPerson>,
    #[serde(default)]
    pub temae: Vec<Temae>,
    /// Format of the people data: 0/1 = before v0.9 (host and my role as fields of a temae
    /// row), 2 = v0.9 (everyone in `persons`). See `PEOPLE_FORMAT`.
    #[serde(default)]
    pub format: i64,
    /// Pre-v0.4 field (schema ≤ 2 exports): keiko | koshukai | honban. Only read, never written.
    #[serde(default, skip_serializing)]
    pub kind: Option<String>,
}

fn default_date_prec() -> String {
    "day".into()
}
fn default_form() -> String {
    "temae".into()
}
fn default_true() -> bool {
    true
}

impl Default for Session {
    fn default() -> Self {
        Session {
            id: None,
            uid: None,
            date: None,
            date_prec: default_date_prec(),
            place_id: None,
            place_note: None,
            form: default_form(),
            event_kind: None,
            practice: true,
            my_role: None,
            my_seat: None,
            online: false,
            note: None,
            persons: vec![],
            temae: vec![],
            // 0: values built in code are converted like old records (tests rely on it)
            format: 0,
            kind: None,
        }
    }
}

/// One line of the session roster. `teacher` rows are the teachers present; `member` rows
/// list who was there (lessons). At 茶事・茶会 the others (host | guest | hanto | mizuya |
/// kengaku) are inherited by temae rows that list no participants of their own.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SessionPerson {
    pub person_id: Option<String>,
    pub name_free: Option<String>,
    pub role: String,
    #[serde(default)]
    pub seat: Option<i64>,
    /// Before v0.9: お詰. Now the 役 `tsume`; read, converted, never written.
    #[serde(default, skip_serializing)]
    pub is_last: bool,
    /// 役 (see `YAKU_FIXED`; other values are free text)
    #[serde(default)]
    pub yaku: Vec<String>,
    #[serde(default)]
    pub role_note: Option<String>,
    /// v0.9.2: took part online
    #[serde(default)]
    pub online: bool,
    /// v0.9.2: 拠点 — where this person was (networked rooms): a place, or free text
    #[serde(default)]
    pub site_id: Option<String>,
    #[serde(default)]
    pub site_free: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Temae {
    #[serde(default)]
    pub id: Option<i64>,
    pub time: Option<String>,
    pub temae_id: Option<String>,
    pub temae_alias_id: Option<String>,
    pub temae_free: Option<String>,
    /// Derived (v0.9): the participant with role teishu. Filled on save and load; ignored as
    /// input except when converting records from before v0.9 (`Session.format` < 2).
    #[serde(default)]
    pub host_id: Option<String>,
    #[serde(default)]
    pub host_free: Option<String>,
    pub teacher_id: Option<String>,
    /// Derived (v0.9) from the user's participant row: teishu | hanto | mizuya | shokyaku |
    /// kyaku | tsume | kengaku (see MY_ROLES), with seat, note and 役. Same rule as host_id.
    #[serde(default)]
    pub my_role: Option<String>,
    #[serde(default)]
    pub my_role_note: Option<String>,
    #[serde(default)]
    pub my_seat: Option<i64>,
    #[serde(default)]
    pub my_yaku: Vec<String>,
    pub hearth: Option<String>,
    pub katte: Option<String>,
    pub room: Option<String>,
    pub tea: Option<String>,
    pub tana_id: Option<String>,
    pub tana_free: Option<String>,
    /// Before v0.9: 貴人 axis of the row. Read only (dropped on conversion).
    #[serde(default, skip_serializing)]
    pub kinin: Option<String>,
    /// How the sunken hearth is cut (炉の切り方): yojohan (四畳半切) | sumiro (隅炉) |
    /// mukogiri (向切) | daimegiri (台目切) | "?". Only for 炉; with 勝手 it gives the 八炉.
    #[serde(default)]
    pub ro_kiri: Option<String>,
    pub note: Option<String>,
    #[serde(default)]
    pub persons: Vec<TemaePerson>,
    #[serde(default)]
    pub tsukimono: Vec<String>,
    /// 内訳: procedures done inside this row (七事式) and who did them.
    #[serde(default)]
    pub parts: Vec<TemaePart>,
    #[serde(default)]
    pub tools: Vec<TemaeTool>,
}

/// A participant of a temae row. The user is the row whose person_id is the self person.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct TemaePerson {
    pub person_id: Option<String>,
    pub name_free: Option<String>,
    /// teishu | hanto | mizuya | kyaku | kengaku | ? (see TEMAE_ROLES)
    pub role: String,
    #[serde(default)]
    pub seat: Option<i64>,
    /// Before v0.9: お詰. Now the 役 `tsume`; read, converted, never written.
    #[serde(default, skip_serializing)]
    pub is_last: bool,
    #[serde(default)]
    pub yaku: Vec<String>,
    #[serde(default)]
    pub role_note: Option<String>,
    /// v0.9.2: took part online
    #[serde(default)]
    pub online: bool,
    /// v0.9.2: 拠点 — where this person was (networked rooms): a place, or free text
    #[serde(default)]
    pub site_id: Option<String>,
    #[serde(default)]
    pub site_free: Option<String>,
}

/// One line of a row's 内訳: a procedure done inside it (濃茶 in 濃茶付花月, the 花's 薄茶 …).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct TemaePart {
    /// Procedure as chosen (main or alias); on save split into main + alias.
    pub temae_id: Option<String>,
    #[serde(default)]
    pub temae_alias_id: Option<String>,
    #[serde(default)]
    pub temae_free: Option<String>,
    /// Who did it: a person, a free name, or only a role of this row (by_role).
    #[serde(default)]
    pub person_id: Option<String>,
    #[serde(default)]
    pub name_free: Option<String>,
    #[serde(default)]
    pub by_role: Option<String>,
    #[serde(default = "one")]
    pub count: i64,
    #[serde(default)]
    pub note: Option<String>,
    /// Derived on save: done by the user.
    #[serde(default)]
    pub by_me: bool,
}

fn one() -> i64 {
    1
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct TemaeTool {
    pub tool_id: Option<String>,
    pub name_free: Option<String>,
    pub external_ref: Option<String>,
}

/// Compact row for the home list.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SessionSummary {
    pub id: i64,
    pub date: Option<String>,
    pub date_prec: String,
    pub place_id: Option<String>,
    pub form: String,
    pub event_kind: Option<String>,
    pub practice: bool,
    pub my_role: Option<String>,
    pub online: bool,
    pub temae_count: i64,
}
