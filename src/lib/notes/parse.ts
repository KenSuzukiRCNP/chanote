import { parse as parseYaml } from "yaml";
import type { NoteDoc, NoteItem, NotePhase, NoteSection } from "./model";

/** Canonical phase names and the words that identify them (first match wins). */
export const PHASES: [string, string[]][] = [
  ["準備", ["準備"]],
  ["影の仕事", ["影の仕事", "陰の仕事"]],
  ["中仕舞いを解く", ["中仕舞いを解く"]],
  ["中仕舞い", ["中仕舞い"]],
  ["運び出し・展開", ["展開", "運び出し", "持ち出し", "席入", "最初から", "総礼まで"]],
  ["二服目", ["二服目", "今一種"]],
  ["清め", ["清める", "清め"]],
  ["点茶", ["点茶", "点てる", "練", "茶を入れる"]],
  ["問答", ["問答"]],
  ["仕舞い", ["仕舞", "片付け"]],
  ["拝見", ["拝見"]],
  ["帰る", ["帰る", "退出"]],
];

export function phaseOf(text: string): string | null {
  const t = text.split("（")[0];
  for (const [canon, kws] of PHASES) if (kws.some((k) => t.includes(k))) return canon;
  return null;
}

const AXIS_WORDS = ["続き薄", "初炭", "後炭", "濃茶", "薄茶", "風炉", "中置", "透木", "釣釜", "総荘", "装荘", "長板", "台子", "運び", "貴人", "点前", "炉", "棚", "OK", "ok"];

/** Does a ## heading name a variant section (風炉・濃茶, (炉), 点前・風炉, 総荘・炉・薄茶 …)? */
export function isVariant(heading: string): boolean {
  const axesOnly = (h: string) => {
    let r = h.replace(/[*_\s・()（）:：/／、]/g, "");
    if (!r || !["風炉", "炉", "濃茶", "薄茶", "中置"].some((a) => r.includes(a))) return false;
    for (const a of AXIS_WORDS) r = r.replaceAll(a, "");
    return r.length <= 1;
  };
  if (axesOnly(heading)) return true;
  // a case of a procedure: axis words followed by a qualifier in brackets,
  // e.g. 「炉・初炭（前茶のあと）」「風炉・濃茶 (長板)」
  const m = heading.match(/^(.*?)\s*[（(][^（）()]+[）)]\s*$/);
  return !!m && m[1].trim() !== "" && axesOnly(m[1]);
}

const HIDDEN = /%%(.*?)%%/g;
const TAG = /(^|\s)#([^\s#.,、。:：()（）\[\]]+)/g;
const REF = /^→\s*\[\[([^\]]+)\]\](.*)$/;
const IMG = /^!\[\[([^\]]+)\]\]\s*$/;

export function parseItem(raw: string, line: number): NoteItem | null {
  if (!raw.trim()) return null;
  const m = raw.match(/^(\s*)([-*+]|\d+\.)\s+(.*)$/);
  const bullet = !!m;
  const indent = m ? m[1].replace(/\t/g, "  ").length : 0;
  let body = m ? m[3] : raw.trim();
  const hidden: string[] = [];
  body = body.replace(HIDDEN, (_, h: string) => {
    hidden.push(h.trim());
    return "";
  });
  const tags: string[] = [];
  body = body.replace(TAG, (_, sp: string, tg: string) => {
    tags.push(tg);
    return sp;
  });
  body = body.replace(/^\[[ xX✓✗-]\]\s*/, "").trim();
  if (bullet && !body && !hidden.length) return null; // empty placeholder bullet
  const item: NoteItem = {
    depth: Math.floor(indent / 2),
    bullet,
    text: body,
    raw,
    line,
    tags,
    hidden,
    uncertain: /[?？]/.test(body) || tags.includes("要確認") || tags.includes("推測"),
  };
  const r = body.match(REF);
  if (r) item.ref = { target: r[1].trim(), partial: r[2].trim().length > 0 };
  const im = body.match(IMG);
  if (im) item.image = im[1].split("|")[0].trim();
  return item;
}

export function splitFrontMatter(text: string): [Record<string, unknown>, string, number] {
  const m = text.match(/^---\r?\n([\s\S]*?)\r?\n---\r?\n?/);
  if (!m) return [{}, text, 0];
  let fm: Record<string, unknown> = {};
  try {
    const v = parseYaml(m[1]);
    if (v && typeof v === "object") fm = v as Record<string, unknown>;
  } catch {
    /* tolerate broken front matter */
  }
  return [fm, text.slice(m[0].length), m[0].split("\n").length - 1];
}

function asList(v: unknown): string[] {
  if (Array.isArray(v)) return v.map(String);
  if (typeof v === "string" && v.trim()) return [v.trim()];
  return [];
}

export function parseNote(path: string, text: string): NoteDoc {
  const [fm, body, offset] = splitFrontMatter(text.replace(/\r\n/g, "\n"));
  const name = path.split("/").pop()!.replace(/\.md$/, "");
  const folder = path.includes("/") ? path.slice(0, path.lastIndexOf("/")) : "";
  let title = typeof fm.title === "string" ? fm.title : name;
  const sections: NoteSection[] = [];
  let sec: NoteSection = { heading: null, variant: false, line: 0, phases: [] };
  let ph: NotePhase = { heading: null, canon: null, line: 0, items: [] };
  sec.phases.push(ph);
  sections.push(sec);
  const counts = { guess: 0, check: 0, question: 0, refs: 0 };
  body.split("\n").forEach((raw, i) => {
    const line = i + 1 + offset;
    const h = raw.match(/^(#{1,6})\s+(.*?)\s*$/);
    if (h) {
      const level = h[1].length;
      const txt = h[2].replace(HIDDEN, "").trim();
      if (level === 1) {
        if (typeof fm.title !== "string") title = txt;
        return;
      }
      if (level === 2) {
        sec = { heading: txt, variant: isVariant(txt), line, phases: [] };
        ph = { heading: null, canon: null, line, items: [] };
        sec.phases.push(ph);
        sections.push(sec);
        return;
      }
      ph = { heading: txt, canon: phaseOf(txt), line, items: [] };
      sec.phases.push(ph);
      return;
    }
    const it = parseItem(raw, line);
    if (!it) return;
    if (it.tags.includes("推測")) counts.guess++;
    if (it.tags.includes("要確認")) counts.check++;
    if (/[?？]/.test(it.text)) counts.question++;
    if (it.ref) counts.refs++;
    ph.items.push(it);
  });
  // drop empty leading placeholders
  for (const s of sections) s.phases = s.phases.filter((p, k) => p.items.length || p.heading || k > 0);
  return {
    path, name, title, folder, fm,
    aliases: asList(fm.aliases),
    sections: sections.filter((s) => s.heading !== null || s.phases.some((p) => p.items.length)),
    counts,
  };
}

/** Sections that describe a procedure (variant sections). */
export function variants(doc: NoteDoc): NoteSection[] {
  return doc.sections.filter((s) => s.variant);
}
