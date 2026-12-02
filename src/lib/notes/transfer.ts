// Moving text between the two sides of a comparison (pure; returns the new file text).
import type { NotePhase } from "./model";
import type { ShownItem } from "./refs";
import type { ComparePhase } from "./compare";
import { blockEnd, bodyOf, bulletLine, insertAfter, replaceLine, replaceText, EditError } from "./edit";

export type Side = "L" | "R";
const other = (s: Side): Side => (s === "L" ? "R" : "L");
const pick = (row: { pair: { left: ShownItem | null; right: ShownItem | null } }, s: Side) => (s === "L" ? row.pair.left : row.pair.right);
const own = (x: ShownItem | null): x is ShownItem => !!x && !x.from && !x.replacedBy;

/** Text to copy from an item: the sentence when it was split, otherwise the whole body (with tags / sources). */
function bodyFor(x: ShownItem): string {
  const full = bodyOf(x.raw);
  return full.includes(x.text) && full.replace(/%%.*?%%|\s#\S+/g, "").trim() === x.text ? full : x.text;
}

/** Can row i be copied from `from` to the other side? Returns the plan or null. */
export function planCopy(ph: ComparePhase, i: number, from: Side): { line: number; expected: string | null; depth: number } | null {
  const to = other(from);
  const src = pick(ph.rows[i], from);
  if (!src || src.image) return null;
  const phase: NotePhase | null = to === "L" ? ph.phaseL : ph.phaseR;
  // anchor: nearest own line above on the target side
  for (let j = i - 1; j >= 0; j--) {
    const x = pick(ph.rows[j], to);
    if (own(x)) return { line: x.line, expected: x.raw, depth: x.diff ? x.depth : src.depth };
  }
  if (!phase || !phase.line) return null;
  const ref = phase.items.find((x) => x.ref);
  if (ref) return { line: ref.line, expected: ref.raw, depth: ref.depth + 1 };
  return { line: phase.line, expected: null, depth: src.depth };
}

export function applyCopy(text: string, ph: ComparePhase, i: number, from: Side): string {
  const plan = planCopy(ph, i, from);
  if (!plan) throw new EditError("no place to insert");
  const src = pick(ph.rows[i], from)!;
  const end = plan.expected === null ? plan.line : blockEnd(text, plan.line);
  if (plan.expected !== null && text.split("\n")[plan.line - 1] !== plan.expected) throw new EditError("line changed");
  return insertAfter(text, end, null, [bulletLine(plan.depth, bodyFor(src))]);
}

/** Replace the target side's wording with the source side's (changed rows). */
export function canAdopt(ph: ComparePhase, i: number, from: Side): boolean {
  const r = ph.rows[i];
  return r.kind === "changed" && own(pick(r, other(from))) && !!pick(r, from);
}
export function applyAdopt(text: string, ph: ComparePhase, i: number, from: Side): string {
  const src = pick(ph.rows[i], from)!, dst = pick(ph.rows[i], other(from))!;
  return replaceLine(text, dst.line, dst.raw, replaceText(dst.raw, dst.text, src.text));
}
