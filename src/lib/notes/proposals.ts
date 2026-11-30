// Proposals (_提案/*.md): checkbox lists the user reviews in Obsidian or in chanote.
// Item line:  "- [ ] [[点前/唐物]] 73行目　…ctx… %%item: 点前/唐物.md|仕服=>仕覆|ctx%%"
// Rule line:  "- [ ] このルールをすべて採用 %%rule: 仕服=>仕覆%%"
// States: " " pending, "x" accepted (not yet applied), "✓" applied, "✗" rejected.
import { splitFrontMatter } from "./parse";

export type PState = "pending" | "accepted" | "applied" | "rejected";

export interface PItem { line: number; rel: string; before: string; after: string; ctx: string; state: PState }
export interface PRule { line: number; title: string; before: string; after: string; state: PState; items: PItem[] }
export interface Proposal { fm: Record<string, unknown>; title: string; rules: PRule[] }

const STATE: Record<string, PState> = { " ": "pending", x: "accepted", X: "accepted", "✓": "applied", "✗": "rejected", "-": "rejected" };
const MARK: Record<PState, string> = { pending: " ", accepted: "x", applied: "✓", rejected: "✗" };

export function parseProposal(text: string): Proposal {
  const [fm] = splitFrontMatter(text);
  const lines = text.split("\n");
  const rules: PRule[] = [];
  let title = "", heading = "";
  let cur: PRule | null = null;
  lines.forEach((l, i) => {
    if (l.startsWith("# ")) title = l.slice(2).trim();
    if (l.startsWith("## ")) heading = l.slice(3).trim();
    const box = l.match(/^\s*- \[(.)\]/);
    const st = box ? STATE[box[1]] ?? "accepted" : "pending";
    const r = l.match(/%%rule: (.*?)=>(.*?)%%/);
    if (r) {
      cur = { line: i, title: heading, before: r[1], after: r[2], state: st, items: [] };
      rules.push(cur);
      return;
    }
    const m = l.match(/%%item: (.*?)\|(.*?)=>(.*?)\|(.*?)%%/);
    if (m) {
      const it: PItem = { line: i, rel: m[1], before: m[2], after: m[3], ctx: m[4], state: st };
      if (!cur) { cur = { line: -1, title: heading, before: it.before, after: it.after, state: "pending", items: [] }; rules.push(cur); }
      cur.items.push(it);
    }
  });
  return { fm, title, rules };
}

/** Items to apply now: explicitly accepted, or pending under an accepted rule. */
export function toApply(p: Proposal): PItem[] {
  return p.rules.flatMap((r) => r.items.filter((it) => it.state === "accepted" || (it.state === "pending" && r.state === "accepted")));
}

export interface ApplyResult { texts: Record<string, string>; applied: PItem[]; missing: PItem[] }

/** Pure: apply replacements to file texts (keyed by relative path).
 *  Several items may touch the same context (e.g. 「三尺救って」 has two fixes): when an item's
 *  context is no longer found, it is retried with the other replacements already applied to that
 *  file (`prior` = items applied in earlier runs, plus those applied in this run). */
export function applyItems(items: PItem[], files: Record<string, string>, prior: PItem[] = []): ApplyResult {
  const texts = { ...files };
  const applied: PItem[] = [], missing: PItem[] = [];
  const done = new Map<string, [string, string][]>();
  for (const p of prior) { if (!done.has(p.rel)) done.set(p.rel, []); done.get(p.rel)!.push([p.before, p.after]); }
  for (const it of items) {
    const t = texts[it.rel];
    let ctx = it.ctx;
    if (t != null && !t.includes(ctx)) {
      let c2 = ctx;
      for (const [a, b] of done.get(it.rel) ?? []) if (a !== it.before || b !== it.after) c2 = c2.replaceAll(a, b);
      if (t.includes(c2)) ctx = c2;
    }
    if (t == null || !t.includes(ctx)) { missing.push(it); continue; }
    texts[it.rel] = t.replace(ctx, ctx.replace(it.before, it.after));
    applied.push(it);
    if (!done.has(it.rel)) done.set(it.rel, []);
    done.get(it.rel)!.push([it.before, it.after]);
  }
  return { texts, applied, missing };
}

/** Rewrite checkbox marks in the proposal file and update its status. */
export function markProposal(text: string, changes: { line: number; state: PState; note?: string }[]): string {
  const lines = text.split("\n");
  for (const c of changes) {
    if (c.line < 0 || c.line >= lines.length) continue;
    let l = lines[c.line].replace(/^(\s*- \[).(\])/, `$1${MARK[c.state]}$2`);
    if (c.note && !l.includes(c.note)) l = l.replace(/(\s*%%item:)/, `（${c.note}）$1`);
    lines[c.line] = l;
  }
  let out = lines.join("\n");
  let p = parseProposal(out);
  const ls = out.split("\n");
  for (const r of p.rules)
    if (r.line >= 0 && r.items.length && r.items.every((i) => i.state === "applied" || i.state === "rejected") && r.items.some((i) => i.state === "applied"))
      ls[r.line] = ls[r.line].replace(/^(\s*- \[).(\])/, "$1✓$2");
  out = ls.join("\n");
  p = parseProposal(out);
  const all = p.rules.flatMap((r) => r.items);
  const left = all.filter((i) => i.state === "pending" || i.state === "accepted").length;
  const done = all.filter((i) => i.state === "applied").length;
  const status = left === 0 ? (done ? "処理済み" : "却下") : done || all.some((i) => i.state === "rejected") ? "一部処理" : "未処理";
  out = out.replace(/^status: .*$/m, `status: ${status}`);
  return out;
}
