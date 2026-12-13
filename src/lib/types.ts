// Mirrors crates/chanote-core/src/model.rs. Keep in sync.

export type VocabKind =
  | "temae" | "temae-cat" | "place" | "person" | "tana" | "hearth" | "tool" | "tool-cat" | "school" | "event-kind";

export interface Vocab {
  id: string;
  kind: VocabKind | string;
  ja: string;
  romaji?: string | null;
  en?: string | null;
  parent_id?: string | null;
  sort?: number | null;
  origin: string;
  archived: boolean;
  meta?: Record<string, unknown> | null;
}

export interface AxisValues {
  hearth?: string;
  katte?: string;
  room?: string;
  tea?: string;
  tana?: string;
  /** a procedure with a 貴人 seat (kinindate) or 貴人 and 清次 (kiyotsugu) — a hint for the
   *  participants list since v0.9 (no longer an axis of the record) */
  kinin?: string;
  tsukimono?: string[];
}

export interface ResolvedTemae {
  temae_id: string;
  temae_alias_id: string | null;
  axes: AxisValues;
}

export type DatePrec = "day" | "month" | "year" | "unknown";
/** What happened: ordinary lesson / stand-alone procedures, a chaji, a chakai, a workshop, or unknown. */
export type SessionForm = "temae" | "chaji" | "chakai" | "koshukai" | "?";
export const SESSION_FORMS: SessionForm[] = ["temae", "chaji", "chakai", "koshukai", "?"];
export type MyRole = "teishu" | "hanto" | "mizuya" | "shokyaku" | "kyaku" | "tsume" | "kengaku" | "za" | "-";
export const MY_ROLES: MyRole[] = ["teishu", "shokyaku", "kyaku", "tsume", "hanto", "mizuya", "kengaku", "za", "-"];
export type SessionRole = "teacher" | "host" | "guest" | "hanto" | "mizuya" | "kengaku" | "member";
/** Roster roles at 茶事・茶会 (inherited by rows without participants of their own). */
export const ROSTER_ROLES: SessionRole[] = ["guest", "host", "hanto", "mizuya", "kengaku"];
/** Stance of a participant in a temae row (v0.9). `za` (v0.9.2) = in the party of a 七事式
 *  without a fixed role (花月 …); `?` = there was a role, not recorded. */
export type TemaeRole = "teishu" | "hanto" | "mizuya" | "kyaku" | "kengaku" | "za" | "?";
export const TEMAE_ROLES: TemaeRole[] = ["teishu", "kyaku", "hanto", "mizuya", "kengaku", "za", "?"];
/** 役 with a fixed meaning; anything else is free text (月, 花, 東 …). */
export const YAKU_FIXED = ["kinin", "kiyotsugu", "shokyaku", "tsume"] as const;
/** Suggested free 役 (七事式 etc.). */
export const YAKU_SUGGEST = ["月", "花", "香", "炭", "東", "札元"];
/** Format of the people data (v0.9: everyone in persons). Sent with every save. */
export const PEOPLE_FORMAT = 2;

export interface SessionPerson {
  person_id: string | null;
  name_free: string | null;
  role: SessionRole;
  seat: number | null;
  /** 役 (tsume = お詰, shokyaku = 正客 …) */
  yaku: string[];
  role_note: string | null;
  /** v0.9.2: took part online; 拠点 (a place id, or free text) */
  online?: boolean;
  site_id?: string | null;
  site_free?: string | null;
}

/** A participant of a temae row; the user is the row whose person_id is the self person. */
export interface TemaePerson {
  person_id: string | null;
  name_free: string | null;
  role: TemaeRole;
  seat: number | null;
  yaku: string[];
  role_note: string | null;
  /** v0.9.2: took part online; 拠点 (a place id, or free text). The user's own rows follow session.online. */
  online?: boolean;
  site_id?: string | null;
  site_free?: string | null;
}

/** 内訳: a procedure done inside a row (七事式) and who did it. */
export interface TemaePart {
  /** procedure as chosen (main or alias); the backend splits it into main + alias */
  temae_id: string | null;
  temae_alias_id?: string | null;
  temae_free?: string | null;
  person_id: string | null;
  name_free: string | null;
  /** or only the role that did it (teishu …) */
  by_role: string | null;
  count: number;
  note: string | null;
  /** derived on save */
  by_me?: boolean;
}

export interface TemaeTool {
  tool_id: string | null;
  name_free: string | null;
  external_ref: string | null;
}

export interface Temae {
  id?: number | null;
  time: string | null;
  temae_id: string | null;
  temae_alias_id: string | null;
  temae_free: string | null;
  /** derived from persons on save (read-only) */
  host_id?: string | null;
  host_free?: string | null;
  teacher_id: string | null;
  /** derived from the user's participant row on save (read-only) */
  my_role?: MyRole | null;
  my_role_note?: string | null;
  my_seat?: number | null;
  my_yaku?: string[];
  hearth: string | null;
  katte: string | null;
  room: string | null;
  tea: string | null;
  tana_id: string | null;
  tana_free: string | null;
  /** 炉の切り方: yojohan | sumiro | mukogiri | daimegiri | "?" (炉 only) */
  ro_kiri?: string | null;
  note: string | null;
  persons: TemaePerson[];
  tsukimono: string[];
  parts: TemaePart[];
  tools: TemaeTool[];
}

export interface Session {
  id?: number | null;
  date: string | null;
  date_prec: DatePrec;
  place_id: string | null;
  place_note: string | null;
  form: SessionForm;
  /** vocab id of kind event-kind, "?" or null */
  event_kind: string | null;
  /** lesson / rehearsal (true) or the real thing (false) */
  practice: boolean;
  /** my role at the event as a whole */
  my_role: MyRole | null;
  my_seat: number | null;
  online: boolean;
  note: string | null;
  persons: SessionPerson[];
  temae: Temae[];
  /** people data format; PEOPLE_FORMAT for everything written by this version */
  format?: number;
}

export interface SessionSummary {
  id: number;
  date: string | null;
  date_prec: DatePrec;
  place_id: string | null;
  form: SessionForm;
  event_kind: string | null;
  practice: boolean;
  my_role: MyRole | null;
  online: boolean;
  temae_count: number;
}

export interface AppInfo {
  version: string;
  db_path: string;
  schema_version: number;
  self_person_id: string;
  profile: string;
  platform: string;
  mobile: boolean;
  exports_dir: string;
}

/** What an import reads from: a file path (desktop) or the JSON text (mobile). */
export interface ImportSource { path?: string; text?: string }

export interface Profile { id: string; name: string }
export interface ProfileInfo { profiles: Profile[]; current: string; ask_on_start: boolean }

export interface RankRow { id: string; score: number; n: number; last_date: string | null }

export interface ByRow {
  key: string;
  n_sessions: number;
  n_host: number;
  n_other: number;
  first_date: string | null;
  last_date: string | null;
}

/** Reserved ids usable in any axis column. */
export const UNKNOWN = "?";
export const NONE = "-";

export function emptyTemae(): Temae {
  return {
    time: null, temae_id: null, temae_alias_id: null, temae_free: null, teacher_id: null,
    hearth: null, katte: "jun", room: null, tea: null,
    tana_id: null, tana_free: null, ro_kiri: null, note: null,
    persons: [], tsukimono: [], parts: [], tools: [],
  };
}

export function emptySession(): Session {
  return {
    date: new Date().toISOString().slice(0, 10), date_prec: "day",
    place_id: null, place_note: null, form: "temae", event_kind: null, practice: true,
    my_role: null, my_seat: null, online: false, note: null,
    persons: [], temae: [], format: PEOPLE_FORMAT,
  };
}

// ---- stats ----------------------------------------------------------------

export interface CoverageRow {
  temae_id: string | null;
  alias_id: string | null;
  hearth: string | null;
  /** part = done by me inside another row (内訳 of a 七事式) */
  role: "host" | "other" | "absent" | "part";
  n: number;
  n_recent: number;
  first_date: string | null;
  last_date: string | null;
}

export interface StatsFilter {
  since?: string | null;
  until?: string | null;
  recent_days?: number | null;
  place_id?: string | null;
  practice?: boolean | null;
}

export interface EventRow {
  form: SessionForm;
  event_kind: string | null;
  practice: boolean;
  my_role: MyRole | null;
  n: number;
  first_date: string | null;
  last_date: string | null;
}

export interface StatsTotals {
  sessions: number;
  temae_as_host: number;
  /** as guest, 半東 or 水屋 (v0.9.2: without 見学 and 参加) */
  temae_as_other: number;
  temae_as_kengaku: number;
  temae_as_za: number;
  /** distinct dates with a record */
  days: number;
  first_date: string | null;
  last_date: string | null;
  parts_by_me: number;
}

export interface YakuRow { yaku: string; temae_id: string | null; n: number; first_date: string | null; last_date: string | null }

export interface MonthlyRow {
  month: string;             // YYYY-MM
  hearth: "ro" | "furo" | "other";
  role: "host" | "other" | "absent";
  n_temae: number;
  n_sessions: number;
}

export interface CrossCell {
  row: string | null;
  col: string | null;
  n: number;
  last_date: string | null;
}

export interface Attachment {
  id: number;
  session_id: number | null;
  temae_id: number | null;
  path: string;
  caption: string | null;
  created_at: string;
  uid?: string | null;
  /** "chakaiki" = 茶会記 */
  tag?: string | null;
  size?: number | null;
}

export interface ImportReport {
  vocab_added: number;
  vocab_skipped: number;
  sessions_added: number;
  sessions_skipped: number;
}

export const TSUKIMONO = [
  "koicha", "sumi", "kinin-kiyotsugu", "tsubokazari", "musubi-fukusa", "jikukazari", "kou", "nagekomi",
] as const;

export interface SessionFilter {
  temae?: string[];
  since?: string | null;
  until?: string | null;
  place_id?: string | null;
  teacher_id?: string | null;
  persons?: string[];
  tools?: string[];
  my_role?: string | null;
  text?: string | null;
  form?: SessionForm | null;
  event_kind?: string | null;
  practice?: boolean | null;
  attachment_tag?: string | null;
}

export interface ImportOptions {
  self_as?: string | null;
  original_self_name?: string | null;
  include?: number[] | null;
}
export interface PreviewPerson { id: string; name: string; is_self: boolean; n: number }
export interface PreviewRow {
  index: number; date: string | null; date_prec: string; place: string; form: string; practice: boolean;
  summary: string; n_temae: number; duplicate_of: number | null;
}
export interface ImportPreview { persons: PreviewPerson[]; rows: PreviewRow[]; vocab_new: number; schema_version: number }

// ---- sync -------------------------------------------------------------------

export interface SyncStatus {
  enabled: boolean;
  diary_id: string | null;
  diary_name: string | null;
  device: string | null;
  last_sync: string | null;
  outbox: number;
  conflicts: number;
  pending: number;
}
export interface SyncInfo extends SyncStatus { folder: string | null; supported: boolean }
export interface SyncReport { sent: number; received: number; conflicts: number; pending: number; missing_files: number; adopted: number }
export interface DiaryInfo { id: string; name: string; created_at: string; devices: number }
export interface SyncEvent { rev: string; base: string | null; op: string; [k: string]: unknown }
export interface SyncConflict { id: number; kind: string; key: string; label: string | null; at: string; lost: SyncEvent }
