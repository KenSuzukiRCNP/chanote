// Loaded vault: file list, parsed notes (cached by mtime) and the reference index.
import { api } from "$lib/api";
import type { NoteDoc, NoteFile } from "./model";
import { parseNote } from "./parse";
import { buildVault, type Vault } from "./refs";
import { get, vocab } from "$lib/vocab.svelte";
import type { Vocab } from "$lib/types";
import { curriculumOf, itemKeys, nameKey, noteKeys } from "./curriculum";

export const notes = $state({
  /** vault folder, null when not configured */
  path: null as string | null,
  suggestions: [] as string[],
  files: [] as NoteFile[],
  loading: false,
  error: null as string | null,
  /** bumped whenever docs change (Vault itself is not reactive) */
  version: 0,
  loaded: false,
  /** iOS: notes still downloading from iCloud (the list is read again until 0) */
  pending: 0,
});
let retries = 0;

const cache = new Map<string, { mtime: number; text: string; doc: NoteDoc }>();
let index: Vault = buildVault([]);

export function vaultIndex(): Vault {
  void notes.version;
  return index;
}

/** Notes shown in lists: not the vault's own files (_提案, _書式 …). */
export function userDocs(): NoteDoc[] {
  return vaultIndex().docs.filter((d) => !d.path.startsWith("_"));
}

export async function loadNotes(force = false): Promise<void> {
  if (notes.loading) return;
  notes.loading = true;
  notes.error = null;
  try {
    const v = await api.notesVault();
    notes.path = v.path;
    notes.suggestions = v.suggestions;
    if (!v.path) { notes.files = []; index = buildVault([]); notes.version++; return; }
    // iOS: notes only in iCloud are downloaded first; read what is here and look again soon
    notes.pending = await api.notesPrepare();
    if (notes.pending > 0 && retries < 30) { retries++; setTimeout(() => void loadNotes(), 4000); }
    else if (notes.pending === 0) retries = 0;
    const files = await api.notesList();
    const keep = new Set(files.map((f) => f.path));
    for (const k of [...cache.keys()]) if (!keep.has(k)) cache.delete(k);
    for (const f of files) {
      const c = cache.get(f.path);
      if (c && c.mtime === f.mtime && !force) continue;
      const r = await api.notesRead(f.path);
      cache.set(f.path, { mtime: r.mtime, text: r.text, doc: parseNote(f.path, r.text) });
    }
    notes.files = files;
    index = buildVault(files.map((f) => cache.get(f.path)!.doc).filter(Boolean));
    notes.version++;
    notes.loaded = true;
  } catch (e) {
    notes.error = String(e);
  } finally {
    notes.loading = false;
  }
}

export function cached(path: string) {
  return cache.get(path) ?? null;
}

export async function setVault(path: string) {
  await api.notesVaultSet(path);
  cache.clear();
  await loadNotes(true);
}

/** Write a note through the backend (backup + mtime guard) and refresh the cache. */
export async function writeNote(path: string, text: string, expectedMtime: number | null, stamp: string) {
  const mtime = await api.notesWrite(path, text, expectedMtime, stamp);
  cache.set(path, { mtime, text, doc: parseNote(path, text) });
  index = buildVault([...cache.values()].map((c) => c.doc));
  notes.version++;
  return mtime;
}

export function stampNow(): string {
  const d = new Date();
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}_${p(d.getHours())}${p(d.getMinutes())}${p(d.getSeconds())}`;
}

/** obsidian://open URL for a note (vault = folder name). */
export function obsidianUrl(path: string): string | null {
  if (!notes.path) return null;
  const vaultName = notes.path.split(/[\\/]/).filter(Boolean).pop() ?? "";
  return `obsidian://open?vault=${encodeURIComponent(vaultName)}&file=${encodeURIComponent(path.replace(/\.md$/, ""))}`;
}

// ---- link with practice records ----------------------------------------------------

const SIDE = ["割稽古", "茶事", "資料"];

/** The note whose title, file name or alias matches the temae's name (or its base's),
 *  leniently (see curriculum.ts nameKey), including the other names the textbook list gives. */
export function noteForTemae(temaeId: string | null | undefined): NoteDoc | null {
  void notes.version;
  const v = get(temaeId);
  if (!v) return null;
  const ids = [v.id];
  const base = (v.meta as Record<string, unknown> | null)?.alias_of;
  if (typeof base === "string" && get(base)) ids.push(base);
  const cur = curriculumOf(vocab.byKind["school"] ?? []).flatMap((g) => g.items);
  const docs = index.docs.filter((d) => !d.path.startsWith("_") && !SIDE.includes(d.folder));
  for (const id of ids) {
    const keys = [nameKey(get(id)!.ja), ...cur.filter((it) => it.temae === id).flatMap(itemKeys)];
    const d = docs.find((d) => { const nk = noteKeys(d); return keys.some((k) => nk.has(k)); });
    if (d) return d;
  }
  return null;
}

/** Temae vocab rows matching a note (title / name / aliases). */
export function temaeForNote(doc: NoteDoc): Vocab[] {
  if (SIDE.includes(doc.folder)) return [];
  const keys = noteKeys(doc);
  const cur = curriculumOf(vocab.byKind["school"] ?? []).flatMap((g) => g.items);
  return (vocab.byKind["temae"] ?? []).filter((v) =>
    keys.has(nameKey(v.ja)) || cur.some((it) => it.temae === v.id && itemKeys(it).some((k) => keys.has(k))));
}

/** Read the current file, apply `fn`, write it back (backup in _履歴, mtime guard). */
export async function editNote(path: string, fn: (text: string) => string): Promise<void> {
  const cur = await api.notesRead(path);
  const next = fn(cur.text);
  if (next === cur.text) return;
  await writeNote(path, next, cur.mtime, stampNow());
}
