// Inline markup inside a note line: [[links]], **bold**, ==highlight==.
export type Seg =
  | { k: "text"; v: string }
  | { k: "link"; v: string; target: string }
  | { k: "bold"; v: string }
  | { k: "mark"; v: string };

export function inlineSegments(text: string): Seg[] {
  const out: Seg[] = [];
  const re = /\[\[([^\]]+)\]\]|\*\*(.+?)\*\*|==(.+?)==/g;
  let last = 0;
  for (const m of text.matchAll(re)) {
    if (m.index! > last) out.push({ k: "text", v: text.slice(last, m.index) });
    if (m[1]) {
      const [target, label] = m[1].split("|");
      out.push({ k: "link", v: label ?? target.split("#").filter(Boolean).pop() ?? target, target });
    } else if (m[2]) out.push({ k: "bold", v: m[2] });
    else out.push({ k: "mark", v: m[3] });
    last = m.index! + m[0].length;
  }
  if (last < text.length) out.push({ k: "text", v: text.slice(last) });
  return out;
}

/** Route for a link target "file#heading#heading". "#heading" (no file) is a heading of the
 *  note being shown (taken from the current route). */
export function noteHref(target: string): string {
  let [file, ...heads] = target.split("|")[0].split("#");
  if (!file.trim()) {
    const m = (typeof location !== "undefined" ? location.hash : "").match(/^#\/note\/([^/]+)/);
    file = m ? decodeURIComponent(m[1]) : "";
  }
  return "#/note/" + encodeURIComponent(file) + (heads.length ? "/" + encodeURIComponent(heads.join("#")) : "");
}
