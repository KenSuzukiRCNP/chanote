// Vault index, reference resolution and expansion ("→ [[長板#総荘・風炉・濃茶#清め]]").
import type { NoteDoc, NoteItem, NotePhase, NoteSection } from "./model";
import { sim } from "./align";

export interface Vault {
  docs: NoteDoc[];
  byKey: Map<string, NoteDoc>;
}

export function buildVault(docs: NoteDoc[]): Vault {
  const byKey = new Map<string, NoteDoc>();
  // exact paths win over names, names over aliases
  for (const d of docs) for (const a of d.aliases) if (!byKey.has(a)) byKey.set(a, d);
  for (const d of docs) byKey.set(d.name, d);
  for (const d of docs) byKey.set(d.path.replace(/\.md$/, ""), d);
  return { docs, byKey };
}

export interface RefTarget {
  doc: NoteDoc;
  section: NoteSection | null;
  phase: NotePhase | null;
}

/** `self` is the note the reference is written in: "[[#炉・初炭#準備]]" points into it. */
export function resolveRef(vault: Vault, target: string, self: NoteDoc | null = null): RefTarget | null {
  const [file, ...heads] = target.split("|")[0].split("#").map((s) => s.trim());
  const doc = file === "" ? self : vault.byKey.get(file);
  if (!doc) return null;
  if (!heads.length) return { doc, section: null, phase: null };
  if (heads.length >= 2) {
    const sec = doc.sections.find((s) => s.heading === heads[0]);
    const ph = sec?.phases.find((p) => p.heading === heads[1]) ?? null;
    return sec ? { doc, section: sec, phase: ph } : null;
  }
  const sec = doc.sections.find((s) => s.heading === heads[0]);
  if (sec) return { doc, section: sec, phase: null };
  for (const s of doc.sections) {
    const ph = s.phases.find((p) => p.heading === heads[0]);
    if (ph) return { doc, section: s, phase: ph };
  }
  return null;
}

export interface ShownItem extends NoteItem {
  /** set when the line was pulled in from a referenced note */
  from?: string;
  /** a "difference" line written under a partial reference */
  diff?: boolean;
  /** a line of the referenced note that a difference line replaced */
  replacedBy?: string;
  /** unresolved reference */
  broken?: boolean;
}

/**
 * Expand references in a phase. A full reference ("→ [[x]]") is replaced by the target's lines.
 * A partial one ("→ [[x]] と同様。ただし以下が異なる：" followed by deeper lines) shows the target's
 * lines with each difference line replacing the most similar target line (or appended).
 */
export function expandPhase(vault: Vault, items: NoteItem[], depth = 0, self: NoteDoc | null = null): ShownItem[] {
  const out: ShownItem[] = [];
  for (let k = 0; k < items.length; k++) {
    const it = items[k];
    if (!it.ref || depth > 4) { out.push(it); continue; }
    const tgt = resolveRef(vault, it.ref.target, self);
    const lines = tgt?.phase?.items ?? (tgt?.section ? tgt.section.phases.flatMap((p) => p.items) : null);
    if (!lines) { out.push({ ...it, broken: true }); continue; }
    const pulled: ShownItem[] = expandPhase(vault, lines, depth + 1, tgt!.doc).map((x) => ({ ...x, depth: x.depth + it.depth, from: x.from ?? it.ref!.target }));
    // collect difference lines (deeper than the reference line, directly following it)
    const diffs: NoteItem[] = [];
    while (k + 1 < items.length && items[k + 1].depth > it.depth && !items[k + 1].ref) diffs.push(items[++k]);
    for (const d of diffs) {
      let best = -1, bs = 0.35;
      pulled.forEach((p, i) => {
        if (p.replacedBy || p.diff) return;
        const s = sim(p.text, d.text);
        if (s > bs) { bs = s; best = i; }
      });
      const dl: ShownItem = { ...d, depth: best >= 0 ? pulled[best].depth : it.depth, diff: true };
      if (best >= 0) { pulled[best] = { ...pulled[best], replacedBy: d.text }; pulled.splice(best + 1, 0, dl); }
      else pulled.push(dl);
    }
    out.push(...pulled);
  }
  return out;
}

/** Lines to compare: expanded, replaced lines dropped, top-level grouping kept. */
export function compareLines(vault: Vault, phase: NotePhase): ShownItem[] {
  const self = vault.docs.find((d) => d.sections.some((s) => s.phases.includes(phase))) ?? null;
  return expandPhase(vault, phase.items, 0, self).filter((x) => !x.replacedBy && !x.image && x.text);
}
