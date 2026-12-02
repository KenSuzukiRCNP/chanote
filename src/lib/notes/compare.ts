// Side-by-side comparison of two procedure sections, aligned by phase then by line.
import type { NotePhase, NoteSection } from "./model";
import { align, norm, type Pair } from "./align";
import { compareLines, type ShownItem, type Vault } from "./refs";

export type RowKind = "same" | "changed" | "left" | "right";
export interface CompareRow { pair: Pair<ShownItem>; kind: RowKind }
export interface ComparePhase { canon: string; labelL: string; labelR: string; rows: CompareRow[]; phaseL: NotePhase | null; phaseR: NotePhase | null }
export interface CompareStats { same: number; changed: number; left: number; right: number }

/** Split items at "。" so each sentence aligns on its own. */
export function splitSentences(items: ShownItem[]): ShownItem[] {
  const out: ShownItem[] = [];
  for (const it of items) {
    const parts = it.text.split(/(?<=。)/).map((s) => s.trim()).filter((s) => s && s !== "**");
    if (parts.length <= 1) out.push(it);
    else for (const p of parts) out.push({ ...it, text: p });
  }
  return out;
}

/** Procedure order of canonical phases. */
export const ORDER = ["準備", "影の仕事", "運び出し・展開", "清め", "点茶", "問答", "中仕舞い", "中仕舞いを解く", "二服目", "仕舞い", "拝見", "帰る"];

export function compareSections(vault: Vault, A: NoteSection, B: NoteSection, opts: { split?: boolean } = {}): { phases: ComparePhase[]; stats: CompareStats } {
  const key = (h: string | null, canon: string | null) => canon ?? (h ? h : "（前置き）");
  const order: string[] = [];
  for (const p of [...A.phases, ...B.phases]) {
    const k = key(p.heading, p.canon);
    if (!order.includes(k)) order.push(k);
  }
  // keep canonical phases in procedure order, others where they first appear
  order.sort((x, y) => {
    const ix = ORDER.indexOf(x), iy = ORDER.indexOf(y);
    if (ix >= 0 && iy >= 0) return ix - iy;
    return 0;
  });
  const stats: CompareStats = { same: 0, changed: 0, left: 0, right: 0 };
  const phases: ComparePhase[] = [];
  for (const k of order) {
    const pa = A.phases.filter((p) => key(p.heading, p.canon) === k);
    const pb = B.phases.filter((p) => key(p.heading, p.canon) === k);
    let la = pa.flatMap((p) => compareLines(vault, p));
    let lb = pb.flatMap((p) => compareLines(vault, p));
    if (opts.split !== false) { la = splitSentences(la); lb = splitSentences(lb); }
    if (!la.length && !lb.length) continue;
    const rows: CompareRow[] = align(la, lb, (x) => x.text).map((pair) => {
      let kind: RowKind;
      if (pair.left && pair.right) kind = norm(pair.left.text) === norm(pair.right.text) ? "same" : "changed";
      else kind = pair.left ? "left" : "right";
      stats[kind]++;
      return { pair, kind };
    });
    phases.push({
      canon: k,
      labelL: pa.map((p) => p.heading ?? "").filter(Boolean).join(" / "),
      labelR: pb.map((p) => p.heading ?? "").filter(Boolean).join(" / "),
      rows,
      phaseL: pa[0] ?? null,
      phaseR: pb[0] ?? null,
    });
  }
  return { phases, stats };
}
