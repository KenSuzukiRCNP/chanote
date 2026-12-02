// Line-level edits of a note's text (pure). Lines are 1-based file lines as in NoteItem.line.
// Every edit checks that the target line still has the expected content.

export class EditError extends Error {}

function lines(text: string): string[] { return text.split("\n"); }

export function lineAt(text: string, line: number): string {
  return lines(text)[line - 1] ?? "";
}

export function replaceLine(text: string, line: number, expected: string, next: string): string {
  const ls = lines(text);
  if (ls[line - 1] !== expected) throw new EditError("line changed");
  ls[line - 1] = next;
  return ls.join("\n");
}

/** Insert after `line` (0 = at top of the body is not supported; pass a heading line). */
export function insertAfter(text: string, line: number, expected: string | null, newLines: string[]): string {
  const ls = lines(text);
  if (expected !== null && ls[line - 1] !== expected) throw new EditError("line changed");
  ls.splice(line, 0, ...newLines);
  return ls.join("\n");
}

/** Last line of the block that starts at `line` (the item and its deeper children). */
export function blockEnd(text: string, line: number): number {
  const ls = lines(text);
  const ind = (s: string) => (s.match(/^\s*/)![0].replace(/\t/g, "  ").length);
  const base = ind(ls[line - 1] ?? "");
  let k = line;
  while (k < ls.length) {
    const l = ls[k];
    if (!l.trim() || /^#/.test(l)) break;
    if (ind(l) <= base) break;
    k++;
  }
  return k;
}

/** Bullet line at a depth. */
export function bulletLine(depth: number, body: string): string {
  return "  ".repeat(Math.max(0, depth)) + "- " + body;
}

/** Body of a raw bullet line (after indentation and marker). */
export function bodyOf(raw: string): string {
  const m = raw.match(/^\s*(?:[-*+]|\d+\.)\s+(.*)$/);
  return m ? m[1] : raw.trim();
}

export function indentOf(raw: string): string {
  return raw.match(/^\s*/)![0];
}

export function today(): string {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

/** Mark a line as confirmed: drop #要確認 / #推測 (and a trailing ？), add %%確認 date%%. */
export function confirmRaw(raw: string): string {
  let r = raw.replace(/\s#(要確認|推測)(?=\s|$)/g, "");
  r = r.replace(/[？?](?=\s*(%%|$))/, "");
  return r.replace(/\s+$/, "") + ` %%確認 ${today()}%%`;
}

/** Replace a sentence (substring) inside a raw line. */
export function replaceText(raw: string, from: string, to: string): string {
  if (!raw.includes(from)) throw new EditError("text not found");
  return raw.replace(from, to);
}
