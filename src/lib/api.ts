// Thin typed wrapper over Tauri commands. In a plain browser (vite dev without Tauri)
// `invoke` is unavailable; we fall back to a small in-memory mock so the UI can be
// developed and screenshotted without the Rust side.

import type {
  AppInfo, Attachment, AxisValues, ByRow, CoverageRow, CrossCell, EventRow, ImportOptions, ImportPreview,
  ImportReport, ImportSource, MonthlyRow, Profile, ProfileInfo, RankRow, ResolvedTemae, Session,
  SessionFilter, SessionSummary, StatsFilter, StatsTotals, Vocab,
  SyncInfo, SyncReport, DiaryInfo, SyncConflict, YakuRow,
} from "./types";
import type { NoteFile } from "./notes/model";

type Invoke = <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;

let invoke: Invoke;
let invokeRaw: <T>(cmd: string, body: Uint8Array, headers: Record<string, string>) => Promise<T>;
const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

if (isTauri) {
  const core = await import("@tauri-apps/api/core");
  invoke = core.invoke as Invoke;
  // binary body (photos, backup zips) instead of a JSON byte array
  invokeRaw = (cmd, body, headers) => core.invoke(cmd, body, { headers });
} else {
  const mock = await import("./mock");
  invoke = mock.invoke as Invoke;
  invokeRaw = (cmd, body, headers) => mock.invoke(cmd, { body, headers });
}

export const api = {
  appInfo: () => invoke<AppInfo>("app_info"),

  settingGet: (key: string) => invoke<string | null>("setting_get", { key }),
  settingSet: (key: string, value: string) => invoke<void>("setting_set", { key, value }),

  vocabList: (kind: string, includeArchived = false) =>
    invoke<Vocab[]>("vocab_list", { kind, includeArchived }),
  vocabUpsert: (vocab: Vocab) => invoke<void>("vocab_upsert", { vocab }),
  vocabArchive: (id: string, archived: boolean) => invoke<void>("vocab_archive", { id, archived }),
  vocabDelete: (id: string) => invoke<void>("vocab_delete", { id }),
  packResetRow: (id: string) => invoke<boolean>("pack_reset_row", { id }),
  vocabUsage: (id: string) => invoke<number>("vocab_usage", { id }),
  resolveTemae: (id: string) => invoke<ResolvedTemae>("resolve_temae", { id }),
  temaeDefaults: (id: string) => invoke<AxisValues>("temae_defaults", { id }),

  sessionList: (limit = 100, offset = 0) =>
    invoke<SessionSummary[]>("session_list", { limit, offset }),
  sessionSearch: (filter: SessionFilter, limit = 500, offset = 0) =>
    invoke<SessionSummary[]>("session_search", { filter, limit, offset }),
  sessionGet: (id: number) => invoke<Session | null>("session_get", { id }),
  sessionSave: (session: Session) => invoke<number>("session_save", { session }),
  sessionDelete: (id: number) => invoke<void>("session_delete", { id }),

  statsCoverage: (filter: StatsFilter = {}) => invoke<CoverageRow[]>("stats_coverage", { filter }),
  statsTotals: (filter: StatsFilter = {}) => invoke<StatsTotals>("stats_totals", { filter }),
  statsEvents: (filter: StatsFilter = {}) => invoke<EventRow[]>("stats_events", { filter }),
  statsYaku: (filter: StatsFilter = {}) => invoke<YakuRow[]>("stats_yaku", { filter }),

  /** Write an export file; `path` comes from the native save dialog. */
  exportWrite: (path: string, format: "json" | "csv") =>
    invoke<number>("export_write", { path, format }),
  backupWrite: (path: string) => invoke<void>("backup_write", { path }),
  backupZip: (path: string) => invoke<number>("backup_zip", { path }),
  backupRestore: (path: string) => invoke<number>("backup_restore", { path }),
  appRestart: () => invoke<void>("app_restart"),
  importRead: (source: ImportSource) => invoke<ImportReport>("import_read", { source }),
  importPreview: (source: ImportSource, options: ImportOptions) => invoke<ImportPreview>("import_preview", { source, options }),
  importApply: (source: ImportSource, options: ImportOptions) => invoke<ImportReport>("import_apply", { source, options }),
  // sync
  syncStatus: () => invoke<SyncInfo>("sync_status"),
  syncChooseFolder: (path: string | null) => invoke<[string, DiaryInfo[]]>("sync_choose_folder", { path }),
  syncSetup: (id: string | null, name: string | null) => invoke<SyncReport>("sync_setup", { id, name }),
  syncNow: () => invoke<SyncReport>("sync_now"),
  syncDisable: () => invoke<void>("sync_disable"),
  syncConflicts: () => invoke<SyncConflict[]>("sync_conflicts"),
  syncConflictResolve: (id: number, restore: boolean) => invoke<void>("sync_conflict_resolve", { id, restore }),
  // mobile file flows
  exportText: (format: "json" | "csv") => invoke<string>("export_text", { format }),
  exportToDocuments: (name: string, format: "json" | "csv") => invoke<string>("export_to_documents", { name, format }),
  backupZipToDocuments: (name: string) => invoke<[string, number]>("backup_zip_to_documents", { name }),
  backupZipBytes: () => invoke<ArrayBuffer>("backup_zip_bytes"),
  backupRestoreBytes: (bytes: Uint8Array) =>
    invokeRaw<number>("backup_restore_bytes", bytes, {}),
  attachmentAddBytes: (sessionId: number, name: string, bytes: Uint8Array) =>
    invokeRaw<Attachment>("attachment_add_bytes", bytes, { "x-session-id": String(sessionId), "x-file-name": encodeURIComponent(name) }),

  statsMonthly: (filter: StatsFilter = {}) => invoke<MonthlyRow[]>("stats_monthly", { filter }),
  statsCross: (rowAxis: string, colAxis: string, hostOnly: boolean, filter: StatsFilter = {}) =>
    invoke<CrossCell[]>("stats_cross", { rowAxis, colAxis, hostOnly, filter }),
  statsAxes: () => invoke<string[]>("stats_axes"),
  statsBy: (dimension: string, filter: StatsFilter = {}) => invoke<ByRow[]>("stats_by", { dimension, filter }),
  vocabRanking: (kind: string) => invoke<RankRow[]>("vocab_ranking", { kind }),

  profileList: () => invoke<ProfileInfo>("profile_list"),
  profileCreate: (name: string) => invoke<Profile>("profile_create", { input: { name } }),
  profileRename: (id: string, name: string) => invoke<void>("profile_rename", { id, name }),
  profileSetAsk: (ask: boolean) => invoke<void>("profile_set_ask", { ask }),
  profileSwitch: (id: string) => invoke<void>("profile_switch", { id }),

  attachmentAdd: (sessionId: number, paths: string[]) =>
    invoke<Attachment[]>("attachment_add", { sessionId, paths }),
  attachmentList: (sessionId: number) => invoke<Attachment[]>("attachment_list", { sessionId }),
  attachmentThumb: (id: number) => invoke<string | null>("attachment_thumb", { id }),
  attachmentTag: (id: number, tag: string | null) => invoke<void>("attachment_tag", { id, tag }),
  attachmentTagged: (tag: string) => invoke<number[]>("attachment_tagged", { tag }),
  attachmentCaption: (id: number, caption: string | null) =>
    invoke<void>("attachment_caption", { id, caption }),
  attachmentDelete: (id: number) => invoke<void>("attachment_delete", { id }),
  attachmentPath: (id: number) => invoke<string | null>("attachment_path", { id }),
  attachmentCounts: () => invoke<[number, number][]>("attachment_counts"),
  attachmentRebuildThumbs: () => invoke<[number, number]>("attachment_rebuild_thumbs"),

  // procedure notes (手順ノート): Markdown vault
  notesVault: () => invoke<{ path: string | null; suggestions: string[] }>("notes_vault"),
  notesVaultSet: (path: string) => invoke<void>("notes_vault_set", { path }),
  /** iOS: system folder picker; returns the chosen vault path */
  notesVaultChoose: () => invoke<string>("notes_vault_choose"),
  /** iOS: start iCloud downloads of cloud-only notes; returns how many are pending */
  notesPrepare: () => invoke<number>("notes_prepare"),
  notesList: () => invoke<NoteFile[]>("notes_list"),
  notesRead: (path: string) => invoke<{ text: string; mtime: number }>("notes_read", { path }),
  /** Writes with a backup in _履歴/<stamp>/; fails if the file changed since `expectedMtime`. */
  notesWrite: (path: string, text: string, expectedMtime: number | null, stamp: string) =>
    invoke<number>("notes_write", { path, text, expectedMtime, stamp }),
  notesAsset: (path: string) => invoke<string>("notes_asset", { path }),
};

export { isTauri };
