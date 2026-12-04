// The list of procedure notes in the order of the textbooks (the school pack's
// `curriculum`, stored on the school vocab row). Every textbook procedure is an item;
// notes are matched to items by title, file name or alias (leniently: 「茶箱 卯の花」 =
// 卯の花点前, 「且座」 = 且座之式). Items without a note are shown as placeholders that
// start a new note. Notes that match no item are placed by folder and `lineage`.
import type { NoteDoc } from "./model";
import type { Vocab } from "$lib/types";

export type Bucket = "kyosoku" | "shichijishiki" | "shikaden" | "okuden" | "chaji" | "warigeiko" | "other";
export const BUCKETS: Bucket[] = ["kyosoku", "shichijishiki", "shikaden", "okuden", "chaji", "warigeiko", "other"];

export interface CurItem { temae: string | null; ja: string; also: string[]; sections: string[] | null }
export interface CurGroup { vol: string | null; ja: string; bucket: Bucket; sections: string[] | null; items: CurItem[] }

export interface ListedItem { item: CurItem; group: CurGroup; notes: NoteDoc[] }
export interface ListedGroup { group: CurGroup | null; items: ListedItem[]; extra: NoteDoc[] }
export interface Listing { bucket: Bucket; groups: ListedGroup[] }

/** Folders whose notes are not procedure notes (never matched to textbook items). */
const SIDE_FOLDERS: Record<string, Bucket> = { 割稽古: "warigeiko", 茶事: "chaji", 資料: "other" };

/** All curricula of the installed school packs (normally one). */
export function curriculumOf(schools: Vocab[]): CurGroup[] {
  const out: CurGroup[] = [];
  for (const s of schools) {
    const c = (s.meta as Record<string, unknown> | null)?.curriculum;
    if (Array.isArray(c)) out.push(...(c as CurGroup[]));
  }
  return out;
}

/** Comparison key: width/space/・ insensitive, without 茶箱 prefix and 之式・点前 suffix. */
export function nameKey(s: string): string {
  let k = s.normalize("NFKC").replace(/[\s・]/g, "");
  k = k.replace(/^茶箱/, "");
  k = k.replace(/(之式|の式|乃式)$/, "");
  if (k.length > 3) k = k.replace(/点前$/, "");
  return k;
}

/** Names a note answers to: title, file name, aliases; 「A／B」 also as A and B. */
export function noteKeys(d: NoteDoc): Set<string> {
  const names = [d.title, d.name, ...d.aliases].filter(Boolean);
  const out = new Set<string>();
  for (const n of names) {
    out.add(nameKey(n));
    for (const part of n.split(/[／/]/)) if (part.trim()) out.add(nameKey(part));
  }
  return out;
}

export function itemKeys(it: CurItem): string[] {
  return [it.ja, ...it.also].map(nameKey);
}

/** Variant sections a new note for this item starts with. */
export function sectionsFor(it: CurItem, g: CurGroup): string[] {
  return it.sections ?? g.sections ?? ["風炉・薄茶", "風炉・濃茶", "炉・薄茶", "炉・濃茶"];
}

/** What a placeholder hands to the new-note form. */
export interface NewNotePreset { title: string; folder: string; lineage: string; sections: string[] }

export function presetFor(it: CurItem, g: CurGroup): NewNotePreset {
  return { title: it.ja, ...placeFor(g), sections: sectionsFor(it, g) };
}

/** Folder and lineage a new note for this item goes to. */
export function placeFor(g: CurGroup): { folder: string; lineage: string } {
  if (g.bucket === "shichijishiki") return { folder: "七事式", lineage: "七事式" };
  if (g.bucket === "shikaden") return { folder: "点前", lineage: "四ヶ伝" };
  if (g.bucket === "okuden") return { folder: "点前", lineage: "奥伝" };
  return { folder: "点前", lineage: g.ja.replace(/\s.*$/, "") };
}

/** Build the textbook-ordered listing. */
export function buildListing(cur: CurGroup[], docs: NoteDoc[]): Listing[] {
  const keyed = docs.map((d) => ({ d, keys: noteKeys(d) }));
  const matchable = keyed.filter(({ d }) => !SIDE_FOLDERS[d.folder]);
  const used = new Set<string>();

  const groups: ListedGroup[] = cur.map((g) => ({
    group: g,
    extra: [],
    items: g.items.map((item) => {
      const ks = itemKeys(item);
      const ns = matchable.filter(({ keys }) => ks.some((k) => keys.has(k))).map(({ d }) => d);
      for (const n of ns) used.add(n.path);
      return { item, group: g, notes: ns };
    }),
  }));

  // notes that match no item
  const extras: Record<Bucket, NoteDoc[]> = { kyosoku: [], shichijishiki: [], shikaden: [], okuden: [], chaji: [], warigeiko: [], other: [] };
  const lineKey = (s: string) => s.normalize("NFKC").replace(/\s/g, "");
  for (const { d } of keyed) {
    if (used.has(d.path)) continue;
    const side = SIDE_FOLDERS[d.folder];
    if (side) { extras[side].push(d); continue; }
    const lin = lineKey(String(d.fm.lineage ?? ""));
    if (d.folder === "七事式" || lin === "七事式") { extras.shichijishiki.push(d); continue; }
    if (lin === "四ヶ伝") { extras.shikaden.push(d); continue; }
    if (lin === "奥伝") { extras.okuden.push(d); continue; }
    // a lineage naming a volume (小習 → 小習事 一, 長板 → 長板) puts the note there
    const g = lin ? groups.find((x) => x.group!.bucket === "kyosoku" && lineKey(x.group!.ja).startsWith(lin)) : undefined;
    if (g) { g.extra.push(d); continue; }
    extras.other.push(d);
  }

  const byTitle = (a: NoteDoc, b: NoteDoc) => a.title.localeCompare(b.title, "ja");
  return BUCKETS.map((bucket) => {
    const gs = groups.filter((g) => g.group!.bucket === bucket);
    for (const g of gs) g.extra.sort(byTitle);
    const rest = extras[bucket].sort(byTitle);
    if (rest.length) gs.push({ group: null, items: [], extra: rest });
    return { bucket, groups: gs };
  }).filter((l) => l.groups.length);
}
