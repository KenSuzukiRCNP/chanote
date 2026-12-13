//! Aggregations for the statistics screens. Everything is computed in SQL and returned
//! as small, pre-grouped rows; the frontend does the final layout (coverage table,
//! "not done recently" ranking).

use crate::{Db, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};

/// One cell of the coverage cube: (temae, alias, hearth, my-role-group).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CoverageRow {
    /// Main temae id (alias already resolved), or None for free-text temae.
    pub temae_id: Option<String>,
    /// Alias the user picked, if any (e.g. temae.kagetsu.koicha).
    pub alias_id: Option<String>,
    /// Raw hearth value: ro | furo | binkake | ... | "?" | None.
    pub hearth: Option<String>,
    /// "host" (my_role = teishu) | "other" (any other participation) | "absent" (null or '-')
    /// | "part" (done by me inside another row — a 内訳 line of a 七事式; v0.9).
    pub role: String,
    pub n: i64,
    /// Count within the last `recent_days` (parameter of the query).
    pub n_recent: i64,
    pub first_date: Option<String>,
    pub last_date: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StatsFilter {
    /// Only sessions with date >= since (YYYY-MM-DD).
    pub since: Option<String>,
    /// Only sessions with date <= until.
    pub until: Option<String>,
    /// Window for n_recent, in days (default 365).
    pub recent_days: Option<i64>,
    /// Restrict to one place (session.place_id) if set.
    pub place_id: Option<String>,
    /// Some(true) = lessons / rehearsals only, Some(false) = real events only.
    #[serde(default)]
    pub practice: Option<bool>,
}

impl Db {
    pub fn stats_coverage(&self, f: &StatsFilter) -> Result<Vec<CoverageRow>> {
        let conn = self.conn();
        let recent = f.recent_days.unwrap_or(365);
        let mut st = conn.prepare(
            "SELECT temae_id, alias_id, hearth, role_group, SUM(w) AS n,
                    SUM(CASE WHEN d IS NOT NULL AND julianday('now') - julianday(d) <= ?1 THEN w ELSE 0 END) AS n_recent,
                    MIN(d) AS first_date, MAX(d) AS last_date
             FROM (
               SELECT t.temae_id AS temae_id, t.temae_alias_id AS alias_id, t.hearth AS hearth,
                      CASE
                        WHEN t.my_role = 'teishu' THEN 'host'
                        WHEN t.my_role IS NULL OR t.my_role = '-' THEN 'absent'
                        ELSE 'other'
                      END AS role_group,
                      1 AS w, s.date AS d
               FROM temae t JOIN session s ON s.id = t.session_id
               WHERE (?2 IS NULL OR s.date >= ?2) AND (?3 IS NULL OR s.date <= ?3)
                 AND (?4 IS NULL OR s.place_id = ?4) AND (?5 IS NULL OR s.practice = ?5)
               UNION ALL
               -- procedures I did inside a row (内訳 of a 七事式)
               SELECT p.part_temae_id, p.part_alias_id, t.hearth, 'part', p.count, s.date
               FROM temae_part p JOIN temae t ON t.id = p.temae_id JOIN session s ON s.id = t.session_id
               WHERE p.by_me = 1 AND (p.part_temae_id IS NOT NULL)
                 AND (?2 IS NULL OR s.date >= ?2) AND (?3 IS NULL OR s.date <= ?3)
                 AND (?4 IS NULL OR s.place_id = ?4) AND (?5 IS NULL OR s.practice = ?5)
             )
             GROUP BY temae_id, alias_id, hearth, role_group
             ORDER BY temae_id, alias_id, hearth, role_group",
        )?;
        let rows = st.query_map(params![recent, f.since, f.until, f.place_id, f.practice.map(|b| b as i64)], |r| {
            Ok(CoverageRow {
                temae_id: r.get(0)?,
                alias_id: r.get(1)?,
                hearth: r.get(2)?,
                role: r.get(3)?,
                n: r.get(4)?,
                n_recent: r.get(5)?,
                first_date: r.get(6)?,
                last_date: r.get(7)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Simple totals for the header of the stats page.
    pub fn stats_totals(&self, f: &StatsFilter) -> Result<StatsTotals> {
        let conn = self.conn();
        let row = conn.query_row(
            "SELECT
               (SELECT COUNT(*) FROM session s
                 WHERE (?1 IS NULL OR s.date >= ?1) AND (?2 IS NULL OR s.date <= ?2)
                   AND (?3 IS NULL OR s.place_id = ?3) AND (?4 IS NULL OR s.practice = ?4)),
               (SELECT COUNT(*) FROM temae t JOIN session s ON s.id = t.session_id
                 WHERE t.my_role = 'teishu'
                   AND (?1 IS NULL OR s.date >= ?1) AND (?2 IS NULL OR s.date <= ?2)
                   AND (?3 IS NULL OR s.place_id = ?3) AND (?4 IS NULL OR s.practice = ?4)),
               (SELECT COUNT(*) FROM temae t JOIN session s ON s.id = t.session_id
                 WHERE t.my_role IS NOT NULL AND t.my_role NOT IN ('teishu', '-', 'kengaku', 'za')
                   AND (?1 IS NULL OR s.date >= ?1) AND (?2 IS NULL OR s.date <= ?2)
                   AND (?3 IS NULL OR s.place_id = ?3) AND (?4 IS NULL OR s.practice = ?4)),
               (SELECT MIN(date) FROM session), (SELECT MAX(date) FROM session),
               (SELECT COALESCE(SUM(p.count), 0) FROM temae_part p JOIN temae t ON t.id = p.temae_id JOIN session s ON s.id = t.session_id
                 WHERE p.by_me = 1
                   AND (?1 IS NULL OR s.date >= ?1) AND (?2 IS NULL OR s.date <= ?2)
                   AND (?3 IS NULL OR s.place_id = ?3) AND (?4 IS NULL OR s.practice = ?4)),
               (SELECT COUNT(*) FROM temae t JOIN session s ON s.id = t.session_id
                 WHERE t.my_role = 'kengaku'
                   AND (?1 IS NULL OR s.date >= ?1) AND (?2 IS NULL OR s.date <= ?2)
                   AND (?3 IS NULL OR s.place_id = ?3) AND (?4 IS NULL OR s.practice = ?4)),
               (SELECT COUNT(*) FROM temae t JOIN session s ON s.id = t.session_id
                 WHERE t.my_role = 'za'
                   AND (?1 IS NULL OR s.date >= ?1) AND (?2 IS NULL OR s.date <= ?2)
                   AND (?3 IS NULL OR s.place_id = ?3) AND (?4 IS NULL OR s.practice = ?4)),
               (SELECT COUNT(DISTINCT s.date) FROM session s
                 WHERE s.date IS NOT NULL
                   AND (?1 IS NULL OR s.date >= ?1) AND (?2 IS NULL OR s.date <= ?2)
                   AND (?3 IS NULL OR s.place_id = ?3) AND (?4 IS NULL OR s.practice = ?4))",
            params![f.since, f.until, f.place_id, f.practice.map(|b| b as i64)],
            |r| {
                Ok(StatsTotals {
                    sessions: r.get(0)?,
                    temae_as_host: r.get(1)?,
                    temae_as_other: r.get(2)?,
                    first_date: r.get(3)?,
                    last_date: r.get(4)?,
                    parts_by_me: r.get(5)?,
                    temae_as_kengaku: r.get(6)?,
                    temae_as_za: r.get(7)?,
                    days: r.get(8)?,
                })
            },
        )?;
        Ok(row)
    }
}


/// One month of activity, split by hearth group and my-role group.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MonthlyRow {
    /// "YYYY-MM"
    pub month: String,
    /// ro | furo | other (collapsed: ro/dairo/tsurigama/sukigi → ro, furo/nakaoki → furo)
    pub hearth: String,
    /// host | other | absent
    pub role: String,
    pub n_temae: i64,
    /// distinct sessions contributing to this cell
    pub n_sessions: i64,
}

const HEARTH_GROUP_SQL: &str = "CASE
    WHEN t.hearth IN ('ro','dairo','tsurigama','sukigi') THEN 'ro'
    WHEN t.hearth IN ('furo','nakaoki') THEN 'furo'
    ELSE 'other' END";

const ROLE_GROUP_SQL: &str = "CASE
    WHEN t.my_role = 'teishu' THEN 'host'
    WHEN t.my_role IS NULL OR t.my_role = '-' THEN 'absent'
    ELSE 'other' END";

/// Axes available for the cross table. Each maps to a SQL expression over
/// `temae t JOIN session s`.
pub const CROSS_AXES: &[(&str, &str)] = &[
    ("temae", "t.temae_id"),
    ("alias", "COALESCE(t.temae_alias_id, t.temae_id)"),
    ("hearth", "t.hearth"),
    ("hearth_group", HEARTH_GROUP_SQL),
    ("tana", "t.tana_id"),
    ("tea", "t.tea"),
    ("katte", "t.katte"),
    ("room", "t.room"),
    ("ro_kiri", "t.ro_kiri"),
    ("host", "t.host_id"),
    ("teacher", "COALESCE(t.teacher_id, (SELECT sp.person_id FROM session_person sp WHERE sp.session_id = s.id AND sp.role = 'teacher' ORDER BY sp.ord LIMIT 1))"),
    ("place", "s.place_id"),
    ("my_role", "t.my_role"),
    ("year", "substr(s.date, 1, 4)"),
    ("form", "s.form"),
    ("event_kind", "s.event_kind"),
    ("practice", "CASE s.practice WHEN 1 THEN 'practice' ELSE 'real' END"),
    ("session_my_role", "s.my_role"),
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CrossCell {
    pub row: Option<String>,
    pub col: Option<String>,
    pub n: i64,
    pub last_date: Option<String>,
}

impl Db {
    pub fn stats_monthly(&self, f: &StatsFilter) -> Result<Vec<MonthlyRow>> {
        let conn = self.conn();
        let sql = format!(
            "SELECT substr(s.date, 1, 7) AS month, {HEARTH_GROUP_SQL} AS hg, {ROLE_GROUP_SQL} AS rg,
                    COUNT(*) AS n_temae, COUNT(DISTINCT s.id) AS n_sessions
             FROM temae t JOIN session s ON s.id = t.session_id
             WHERE s.date IS NOT NULL
               AND (?1 IS NULL OR s.date >= ?1)
               AND (?2 IS NULL OR s.date <= ?2)
               AND (?3 IS NULL OR s.place_id = ?3)
               AND (?4 IS NULL OR s.practice = ?4)
             GROUP BY month, hg, rg
             ORDER BY month, hg, rg"
        );
        let mut st = conn.prepare(&sql)?;
        let rows = st.query_map(params![f.since, f.until, f.place_id, f.practice.map(|b| b as i64)], |r| {
            Ok(MonthlyRow {
                month: r.get(0)?,
                hearth: r.get(1)?,
                role: r.get(2)?,
                n_temae: r.get(3)?,
                n_sessions: r.get(4)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Cross table over two axes from `CROSS_AXES`. `host_only` restricts to my_role = teishu.
    pub fn stats_cross(&self, row_axis: &str, col_axis: &str, host_only: bool, f: &StatsFilter) -> Result<Vec<CrossCell>> {
        let expr = |name: &str| -> Result<&'static str> {
            CROSS_AXES
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, e)| *e)
                .ok_or_else(|| crate::Error::Other(format!("unknown axis {name}")))
        };
        let (re, ce) = (expr(row_axis)?, expr(col_axis)?);
        let conn = self.conn();
        let sql = format!(
            "SELECT {re} AS r, {ce} AS c, COUNT(*) AS n, MAX(s.date) AS last_date
             FROM temae t JOIN session s ON s.id = t.session_id
             WHERE (?1 IS NULL OR s.date >= ?1)
               AND (?2 IS NULL OR s.date <= ?2)
               AND (?3 IS NULL OR s.place_id = ?3)
               AND (?4 = 0 OR t.my_role = 'teishu')
               AND (?5 IS NULL OR s.practice = ?5)
             GROUP BY r, c
             ORDER BY r, c"
        );
        let mut st = conn.prepare(&sql)?;
        let rows = st.query_map(params![f.since, f.until, f.place_id, host_only as i64, f.practice.map(|b| b as i64)], |r| {
            Ok(CrossCell { row: r.get(0)?, col: r.get(1)?, n: r.get(2)?, last_date: r.get(3)? })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

/// One row of a "by person / by place" table.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ByRow {
    /// vocab id (or free-text name prefixed with "free:")
    pub key: String,
    /// sessions involved
    pub n_sessions: i64,
    /// my temae as host in those sessions (for teacher/place: under that teacher / at that place)
    pub n_host: i64,
    /// temae where I was present but not host
    pub n_other: i64,
    pub first_date: Option<String>,
    pub last_date: Option<String>,
}

impl Db {
    /// dimension: teacher | place | host (whose temae I attended) | with (co-participants of my temae)
    pub fn stats_by(&self, dimension: &str, f: &StatsFilter) -> Result<Vec<ByRow>> {
        let sql = match dimension {
            "teacher" => "SELECT k, COUNT(DISTINCT sid), SUM(host), SUM(oth), MIN(d), MAX(d) FROM (
                SELECT COALESCE(t.teacher_id, (SELECT sp.person_id FROM session_person sp WHERE sp.session_id = s.id AND sp.role='teacher' ORDER BY sp.ord LIMIT 1)) AS k,
                       s.id AS sid, s.date AS d,
                       CASE WHEN t.my_role='teishu' THEN 1 ELSE 0 END AS host,
                       CASE WHEN t.my_role IS NOT NULL AND t.my_role NOT IN ('teishu','-','kengaku','za') THEN 1 ELSE 0 END AS oth
                FROM temae t JOIN session s ON s.id = t.session_id
                WHERE (?1 IS NULL OR s.date >= ?1) AND (?2 IS NULL OR s.date <= ?2) AND (?3 IS NULL OR s.place_id = ?3) AND (?4 IS NULL OR s.practice = ?4)
              ) WHERE k IS NOT NULL GROUP BY k ORDER BY 2 DESC",
            "place" => "SELECT k, COUNT(DISTINCT sid), SUM(host), SUM(oth), MIN(d), MAX(d) FROM (
                SELECT s.place_id AS k, s.id AS sid, s.date AS d,
                       CASE WHEN t.my_role='teishu' THEN 1 ELSE 0 END AS host,
                       CASE WHEN t.my_role IS NOT NULL AND t.my_role NOT IN ('teishu','-','kengaku','za') THEN 1 ELSE 0 END AS oth
                FROM session s LEFT JOIN temae t ON t.session_id = s.id
                WHERE (?1 IS NULL OR s.date >= ?1) AND (?2 IS NULL OR s.date <= ?2) AND (?3 IS NULL OR s.place_id = ?3) AND (?4 IS NULL OR s.practice = ?4)
              ) WHERE k IS NOT NULL GROUP BY k ORDER BY 2 DESC",
            // whose temae did I attend (host ≠ me)
            "host" => "SELECT k, COUNT(DISTINCT sid), 0, SUM(oth), MIN(d), MAX(d) FROM (
                SELECT COALESCE(t.host_id, 'free:' || t.host_free) AS k, s.id AS sid, s.date AS d,
                       CASE WHEN t.my_role IS NOT NULL AND t.my_role NOT IN ('teishu','-','kengaku','za') THEN 1 ELSE 0 END AS oth
                FROM temae t JOIN session s ON s.id = t.session_id
                WHERE t.my_role IS NOT NULL AND t.my_role <> 'teishu'
                  AND (t.host_id IS NOT NULL OR t.host_free IS NOT NULL)
                  AND (?1 IS NULL OR s.date >= ?1) AND (?2 IS NULL OR s.date <= ?2) AND (?3 IS NULL OR s.place_id = ?3) AND (?4 IS NULL OR s.practice = ?4)
              ) WHERE k IS NOT NULL GROUP BY k ORDER BY 4 DESC",
            // people who were guests etc. when I was host
            "with" => "SELECT k, COUNT(DISTINCT sid), SUM(host), 0, MIN(d), MAX(d) FROM (
                SELECT COALESCE(tp.person_id, 'free:' || tp.name_free) AS k, s.id AS sid, s.date AS d, 1 AS host
                FROM temae_person_eff tp JOIN temae t ON t.id = tp.temae_id JOIN session s ON s.id = t.session_id
                WHERE t.my_role = 'teishu' AND tp.role <> 'teishu'
                  AND tp.person_id IS NOT (SELECT id FROM vocab WHERE kind = 'person' AND json_extract(meta, '$.is_self') = 1)
                  AND (?1 IS NULL OR s.date >= ?1) AND (?2 IS NULL OR s.date <= ?2) AND (?3 IS NULL OR s.place_id = ?3) AND (?4 IS NULL OR s.practice = ?4)
              ) WHERE k IS NOT NULL GROUP BY k ORDER BY 3 DESC",
            other => return Err(crate::Error::Other(format!("unknown dimension {other}"))),
        };
        let conn = self.conn();
        let mut st = conn.prepare(sql)?;
        let rows = st.query_map(params![f.since, f.until, f.place_id, f.practice.map(|b| b as i64)], |r| {
            Ok(ByRow {
                key: r.get(0)?,
                n_sessions: r.get(1)?,
                n_host: r.get::<_, Option<i64>>(2)?.unwrap_or(0),
                n_other: r.get::<_, Option<i64>>(3)?.unwrap_or(0),
                first_date: r.get(4)?,
                last_date: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

/// One cell of the events cube: (form, event kind, practice, my role at the event).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EventRow {
    pub form: String,
    pub event_kind: Option<String>,
    pub practice: bool,
    pub my_role: Option<String>,
    pub n: i64,
    pub first_date: Option<String>,
    pub last_date: Option<String>,
}

impl Db {
    /// Sessions grouped by form × event kind × practice × my role (chaji / chakai statistics).
    pub fn stats_events(&self, f: &StatsFilter) -> Result<Vec<EventRow>> {
        let conn = self.conn();
        let mut st = conn.prepare(
            "SELECT s.form, s.event_kind, s.practice, s.my_role, COUNT(*), MIN(s.date), MAX(s.date)
             FROM session s
             WHERE (?1 IS NULL OR s.date >= ?1) AND (?2 IS NULL OR s.date <= ?2)
               AND (?3 IS NULL OR s.place_id = ?3) AND (?4 IS NULL OR s.practice = ?4)
             GROUP BY s.form, s.event_kind, s.practice, s.my_role
             ORDER BY s.form, s.event_kind, s.practice, s.my_role",
        )?;
        let rows = st.query_map(params![f.since, f.until, f.place_id, f.practice.map(|b| b as i64)], |r| {
            Ok(EventRow {
                form: r.get(0)?,
                event_kind: r.get(1)?,
                practice: r.get::<_, i64>(2)? != 0,
                my_role: r.get(3)?,
                n: r.get(4)?,
                first_date: r.get(5)?,
                last_date: r.get(6)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StatsTotals {
    pub sessions: i64,
    pub temae_as_host: i64,
    /// rows where I was a guest, 半東 or 水屋 (v0.9.2: 見学 and 参加 are counted apart)
    pub temae_as_other: i64,
    /// v0.9.2: rows I only watched (見学)
    #[serde(default)]
    pub temae_as_kengaku: i64,
    /// v0.9.2: rows of a 七事式 I took part in without a fixed role (参加・一座)
    #[serde(default)]
    pub temae_as_za: i64,
    /// v0.9.2: distinct dates with a record (does not depend on how a day is split into records)
    #[serde(default)]
    pub days: i64,
    pub first_date: Option<String>,
    pub last_date: Option<String>,
    /// procedures I did inside other rows (内訳), counted with their count
    pub parts_by_me: i64,
}

/// How often I had a 役 (貴人, 清次, 正客, 詰, 月 …), per procedure of the row.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct YakuRow {
    pub yaku: String,
    pub temae_id: Option<String>,
    pub n: i64,
    pub first_date: Option<String>,
    pub last_date: Option<String>,
}

impl Db {
    pub fn stats_yaku(&self, f: &StatsFilter) -> Result<Vec<YakuRow>> {
        let conn = self.conn();
        let mut st = conn.prepare(
            "SELECT y.value, t.temae_id, COUNT(*), MIN(s.date), MAX(s.date)
             FROM temae t JOIN session s ON s.id = t.session_id, json_each(t.my_yaku) y
             WHERE t.my_yaku IS NOT NULL
               AND (?1 IS NULL OR s.date >= ?1) AND (?2 IS NULL OR s.date <= ?2)
               AND (?3 IS NULL OR s.place_id = ?3) AND (?4 IS NULL OR s.practice = ?4)
             GROUP BY y.value, t.temae_id
             ORDER BY y.value, COUNT(*) DESC",
        )?;
        let rows = st.query_map(params![f.since, f.until, f.place_id, f.practice.map(|b| b as i64)], |r| {
            Ok(YakuRow { yaku: r.get(0)?, temae_id: r.get(1)?, n: r.get(2)?, first_date: r.get(3)?, last_date: r.get(4)? })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Session, Temae};

    fn session(date: &str, temae: Vec<Temae>) -> Session {
        Session { date: Some(date.into()), temae, ..Default::default() }
    }
    fn tm(id: &str, hearth: &str, role: Option<&str>) -> Temae {
        Temae {
            temae_id: Some(id.into()),
            hearth: Some(hearth.into()),
            my_role: role.map(Into::into),
            ..Default::default()
        }
    }

    #[test]
    fn coverage_groups_by_role_and_hearth() {
        let db = Db::open_in_memory().unwrap();
        db.pack_install(&crate::pack::Pack::from_yaml(crate::pack::URASENKE_YAML).unwrap()).unwrap();
        db.session_save(&session("2025-02-01", vec![tm("temae.urasenke.karamono", "ro", Some("teishu"))])).unwrap();
        db.session_save(&session("2025-07-01", vec![
            tm("temae.urasenke.karamono", "furo", Some("teishu")),
            tm("temae.urasenke.karamono", "furo", Some("kyaku")),
            tm("temae.urasenke.kagetsu", "furo", None),
        ])).unwrap();

        let rows = db.stats_coverage(&StatsFilter::default()).unwrap();
        let find = |t: &str, h: &str, r: &str| {
            rows.iter().find(|x| x.temae_id.as_deref() == Some(t) && x.hearth.as_deref() == Some(h) && x.role == r).cloned()
        };
        assert_eq!(find("temae.urasenke.karamono", "ro", "host").unwrap().n, 1);
        assert_eq!(find("temae.urasenke.karamono", "furo", "host").unwrap().n, 1);
        assert_eq!(find("temae.urasenke.karamono", "furo", "other").unwrap().n, 1);
        assert_eq!(find("temae.urasenke.kagetsu", "furo", "absent").unwrap().n, 1);
        assert_eq!(find("temae.urasenke.karamono", "furo", "host").unwrap().last_date.as_deref(), Some("2025-07-01"));

        // since filter
        let rows = db.stats_coverage(&StatsFilter { since: Some("2025-06-01".into()), ..Default::default() }).unwrap();
        assert!(rows.iter().all(|x| x.hearth.as_deref() == Some("furo")));

        let t = db.stats_totals(&StatsFilter::default()).unwrap();
        assert_eq!(t.sessions, 2);
        assert_eq!(t.temae_as_host, 2);
        assert_eq!(t.temae_as_other, 1);

        // monthly
        let m = db.stats_monthly(&StatsFilter::default()).unwrap();
        let july_host = m.iter().find(|x| x.month == "2025-07" && x.hearth == "furo" && x.role == "host").unwrap();
        assert_eq!(july_host.n_temae, 1);
        assert_eq!(july_host.n_sessions, 1);
        assert!(m.iter().any(|x| x.month == "2025-02" && x.hearth == "ro"));

        // cross: temae × hearth_group, all roles
        let c = db.stats_cross("temae", "hearth_group", false, &StatsFilter::default()).unwrap();
        let cell = c.iter().find(|x| x.row.as_deref() == Some("temae.urasenke.karamono") && x.col.as_deref() == Some("furo")).unwrap();
        assert_eq!(cell.n, 2);
        // host only
        let c = db.stats_cross("temae", "hearth_group", true, &StatsFilter::default()).unwrap();
        let cell = c.iter().find(|x| x.row.as_deref() == Some("temae.urasenke.karamono") && x.col.as_deref() == Some("furo")).unwrap();
        assert_eq!(cell.n, 1);
        assert!(db.stats_cross("nope", "tea", false, &StatsFilter::default()).is_err());

        // by place / teacher / host
        db.vocab_upsert(&crate::model::Vocab { id: "place.a".into(), kind: "place".into(), ja: "A".into(), romaji: None, en: None, parent_id: None, sort: None, origin: "user".into(), archived: false, meta: None }).unwrap();
        db.vocab_upsert(&crate::model::Vocab { id: "person.t".into(), kind: "person".into(), ja: "T".into(), romaji: None, en: None, parent_id: None, sort: None, origin: "user".into(), archived: false, meta: None }).unwrap();
        db.session_save(&Session {
            date: Some("2026-01-01".into()), place_id: Some("place.a".into()),
            persons: vec![crate::model::SessionPerson { person_id: Some("person.t".into()), role: "teacher".into(), ..Default::default() }],
            temae: vec![
                Temae { temae_id: Some("temae.urasenke.karamono".into()), my_role: Some("teishu".into()), ..Default::default() },
                Temae { temae_id: Some("temae.urasenke.karamono".into()), my_role: Some("kyaku".into()), host_id: Some("person.t".into()), ..Default::default() },
            ],
            ..Default::default()
        }).unwrap();
        let by = db.stats_by("place", &StatsFilter::default()).unwrap();
        let a = by.iter().find(|x| x.key == "place.a").unwrap();
        assert_eq!((a.n_sessions, a.n_host, a.n_other), (1, 1, 1));
        let by = db.stats_by("teacher", &StatsFilter::default()).unwrap();
        assert_eq!(by[0].key, "person.t");
        assert_eq!(by[0].n_host, 1);
        let by = db.stats_by("host", &StatsFilter::default()).unwrap();
        assert_eq!(by[0].key, "person.t");
        assert_eq!(by[0].n_other, 1);
        assert!(db.stats_by("x", &StatsFilter::default()).is_err());
    }

    /// Temae rows without participants inherit the session roster; the "with" statistic
    /// and the events cube see it.
    #[test]
    fn roster_inheritance_and_events() {
        let db = Db::open_in_memory().unwrap();
        db.pack_install(&crate::pack::Pack::from_yaml(crate::pack::URASENKE_YAML).unwrap()).unwrap();
        for id in ["person.a", "person.b", "person.c"] {
            db.vocab_upsert(&crate::model::Vocab { id: id.into(), kind: "person".into(), ja: id.into(), romaji: None, en: None, parent_id: None, sort: None, origin: "user".into(), archived: false, meta: None }).unwrap();
        }
        let me = db.self_person_id().unwrap();
        let roster = |roles: &[(&str, &str, Option<i64>)]| -> Vec<crate::model::SessionPerson> {
            roles.iter().map(|(p, r, seat)| crate::model::SessionPerson { person_id: Some((*p).into()), role: (*r).into(), seat: *seat, ..Default::default() }).collect()
        };
        // practice chaji: I host three temae; a and b are the guests for the whole event,
        // except the last temae where only c sat in.
        db.session_save(&Session {
            date: Some("2026-03-01".into()), form: "chaji".into(), event_kind: Some("event.urasenke.shogo".into()),
            practice: true, my_role: Some("teishu".into()),
            persons: roster(&[("person.a", "guest", Some(1)), ("person.b", "guest", Some(2)), ("person.c", "mizuya", None)]),
            temae: vec![
                Temae { temae_id: Some("temae.urasenke.shozumi".into()), host_id: Some(me.clone()), my_role: Some("teishu".into()), ..Default::default() },
                Temae { temae_id: Some("temae.urasenke.hiradate.koicha".into()), host_id: Some(me.clone()), my_role: Some("teishu".into()), ..Default::default() },
                Temae { temae_id: Some("temae.urasenke.hiradate.usucha".into()), host_id: Some(me.clone()), my_role: Some("teishu".into()),
                        persons: vec![crate::model::TemaePerson { person_id: Some("person.c".into()), role: "kyaku".into(), seat: Some(1), ..Default::default() }],
                        ..Default::default() },
            ],
            ..Default::default()
        }).unwrap();
        // a real chaji as main guest
        db.session_save(&Session {
            date: Some("2026-04-01".into()), form: "chaji".into(), event_kind: Some("event.urasenke.shogo".into()),
            practice: false, my_role: Some("shokyaku".into()), my_seat: Some(1),
            persons: roster(&[("person.a", "host", None)]),
            temae: vec![Temae { temae_id: Some("temae.urasenke.karamono".into()), host_id: Some("person.a".into()), my_role: Some("shokyaku".into()), ..Default::default() }],
            ..Default::default()
        }).unwrap();

        let by = db.stats_by("with", &StatsFilter::default()).unwrap();
        let n = |k: &str| by.iter().find(|r| r.key == k).map(|r| r.n_host).unwrap_or(0);
        assert_eq!(n("person.a"), 2, "{by:?}"); // inherited into the first two temae
        assert_eq!(n("person.b"), 2);
        assert_eq!(n("person.c"), 3); // mizuya (inherited) twice + own row once

        let ev = db.stats_events(&StatsFilter::default()).unwrap();
        assert_eq!(ev.len(), 2);
        let real = ev.iter().find(|r| !r.practice).unwrap();
        assert_eq!((real.form.as_str(), real.my_role.as_deref(), real.n), ("chaji", Some("shokyaku"), 1));
        let ev = db.stats_events(&StatsFilter { practice: Some(true), ..Default::default() }).unwrap();
        assert_eq!(ev.len(), 1);
        assert_eq!(db.stats_totals(&StatsFilter { practice: Some(false), ..Default::default() }).unwrap().sessions, 1);
        assert!(!db.stats_cross("event_kind", "session_my_role", false, &StatsFilter::default()).unwrap().is_empty());
    }

    /// v0.9: procedures done inside a 七事式 (内訳) count as "part"; 役 are counted.
    #[test]
    fn parts_and_yaku() {
        use crate::model::{TemaePart, TemaePerson, PEOPLE_FORMAT};
        let db = Db::open_in_memory().unwrap();
        db.pack_install(&crate::pack::Pack::from_yaml(crate::pack::URASENKE_YAML).unwrap()).unwrap();
        let me = db.self_person_id().unwrap();
        db.vocab_upsert(&crate::model::Vocab { id: "person.a".into(), kind: "person".into(), ja: "A".into(), romaji: None, en: None, parent_id: None, sort: None, origin: "user".into(), archived: false, meta: None }).unwrap();
        let kagetsu = |persons: Vec<TemaePerson>, part_by: Option<&str>| Temae {
            temae_id: Some("temae.urasenke.kagetsu".into()),
            temae_alias_id: Some("temae.urasenke.kagetsu.kinin-kiyotsugu-koicha".into()),
            hearth: Some("ro".into()),
            tsukimono: vec!["kinin-kiyotsugu".into(), "koicha".into()],
            persons,
            parts: vec![TemaePart {
                temae_id: Some("temae.urasenke.kinin-kiyotsugu.koicha".into()),
                person_id: part_by.map(String::from),
                by_role: Some("teishu".into()),
                count: 1,
                ..Default::default()
            }],
            ..Default::default()
        };
        let p = |id: &str, role: &str, seat: Option<i64>, yaku: &[&str]| TemaePerson {
            person_id: Some(id.into()), role: role.into(), seat, yaku: yaku.iter().map(|x| x.to_string()).collect(), ..Default::default()
        };
        db.session_save(&Session {
            date: Some("2026-11-30".into()),
            form: "koshukai".into(),
            format: PEOPLE_FORMAT,
            temae: vec![
                // 1st: I was the 貴人; the 濃茶 was the host's
                kagetsu(vec![p("person.a", "teishu", None, &[]), p(&me, "kyaku", Some(1), &["貴人"])], None),
                // 2nd: I was the host and made the 貴人清次 濃茶
                kagetsu(vec![p(&me, "teishu", None, &[]), p("person.a", "kyaku", Some(1), &["kinin"])], None),
            ],
            ..Default::default()
        }).unwrap();
        let f = StatsFilter::default();
        let cov = db.stats_coverage(&f).unwrap();
        let n = |t: &str, role: &str| cov.iter().filter(|r| r.temae_id.as_deref() == Some(t) && r.role == role).map(|r| r.n).sum::<i64>();
        assert_eq!(n("temae.urasenke.kagetsu", "host"), 1);
        assert_eq!(n("temae.urasenke.kagetsu", "other"), 1);
        assert_eq!(n("temae.urasenke.kinin-kiyotsugu", "part"), 1, "{cov:?}");
        assert_eq!(db.stats_totals(&f).unwrap().parts_by_me, 1);
        let y = db.stats_yaku(&f).unwrap();
        let ny = |k: &str| y.iter().filter(|r| r.yaku == k).map(|r| r.n).sum::<i64>();
        assert_eq!(ny("kinin"), 1);
        assert_eq!(ny("shokyaku"), 1);
        assert_eq!(ny("kiyotsugu"), 0);
    }

    /// v0.9.2: 見学 and 参加 (za) are counted apart from guests; days are distinct dates;
    /// online and 拠点 of participants are kept, and the user's rows follow session.online.
    #[test]
    fn za_kengaku_days_online() {
        use crate::model::{SessionPerson, TemaePerson, PEOPLE_FORMAT};
        let db = Db::open_in_memory().unwrap();
        db.pack_install(&crate::pack::Pack::from_yaml(crate::pack::URASENKE_YAML).unwrap()).unwrap();
        let me = db.self_person_id().unwrap();
        db.vocab_upsert(&crate::model::Vocab { id: "person.a".into(), kind: "person".into(), ja: "A".into(), romaji: None, en: None, parent_id: None, sort: None, origin: "user".into(), archived: false, meta: None }).unwrap();
        let row = |id: &str, my: &str| Temae {
            temae_id: Some(id.into()),
            persons: vec![
                TemaePerson { person_id: Some(me.clone()), role: my.into(), online: false, ..Default::default() },
                TemaePerson { person_id: Some("person.a".into()), role: "za".into(), online: true, site_free: Some("北八畳".into()), ..Default::default() },
            ],
            ..Default::default()
        };
        let mut s1 = Session {
            date: Some("2026-12-01".into()),
            form: "koshukai".into(),
            online: true,
            format: PEOPLE_FORMAT,
            persons: vec![SessionPerson { person_id: Some("person.a".into()), role: "member".into(), online: true, site_id: Some("  ".into()), site_free: Some("自宅".into()), ..Default::default() }],
            temae: vec![row("temae.urasenke.kagetsu", "za"), row("temae.urasenke.hiradate.usucha", "kengaku")],
            ..Default::default()
        };
        let id = db.session_save(&s1).unwrap();
        // the same day, split into a second record
        s1.temae = vec![row("temae.urasenke.hiradate.usucha", "kyaku")];
        s1.online = false;
        db.session_save(&s1).unwrap();
        let t = db.stats_totals(&StatsFilter::default()).unwrap();
        assert_eq!((t.sessions, t.days), (2, 1));
        assert_eq!((t.temae_as_za, t.temae_as_kengaku, t.temae_as_other), (1, 1, 1));
        let back = db.session_get(id).unwrap().unwrap();
        assert_eq!(back.temae[0].my_role.as_deref(), Some("za"));
        let mine = back.temae[0].persons.iter().find(|p| p.person_id.as_deref() == Some(me.as_str())).unwrap();
        assert!(mine.online, "the user's rows follow session.online");
        let a = &back.temae[0].persons[1];
        assert!(a.online);
        assert_eq!(a.site_free.as_deref(), Some("北八畳"));
        assert_eq!((back.persons[0].site_id.as_deref(), back.persons[0].site_free.as_deref()), (None, Some("自宅")));
    }
}
