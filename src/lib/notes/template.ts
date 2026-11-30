// Starting a new note: an empty skeleton, or one that refers to a base note phase by phase
// (write only the differences), or a copy of an existing note.
import type { NoteDoc, NoteSection } from "./model";

export type StartFrom = "blank" | "base" | "copy";

export interface NewNoteSpec {
  title: string;
  folder: string;
  lineage?: string;
  /** variant section headings, e.g. ["風炉・濃茶", "炉・濃茶"] */
  sections: string[];
  from: StartFrom;
  /** base / source note for "base" and "copy" */
  source?: NoteDoc | null;
  sourceText?: string;
  today: string;
}

const KIND: Record<string, string> = { 基準: "基準", 点前: "点前", 割稽古: "割稽古", 七事式: "七事式", 茶事: "茶事", 資料: "資料" };

/** Standard phases for a variant (濃茶 adds 問答; 炉の濃茶 adds 中仕舞い). */
export function standardPhases(section: string): string[] {
  const koicha = section.includes("濃茶");
  const ro = /(^|[・\s(（])炉/.test(section) && !section.includes("風炉");
  const out = ["準備", "運び出し・展開", "清め", "点茶"];
  if (koicha) out.push("問答");
  if (koicha && ro) out.push("中仕舞い", "中仕舞いを解く");
  out.push("仕舞い", "拝見", "帰る");
  return out;
}

export function fileName(title: string): string {
  return title.replace(/[\\/:?"<>|*#^[\]]/g, "／").trim();
}

/** The base section to refer to for a new section: same heading, else same 風炉/炉 + 濃/薄, else the only one. */
export function matchSection(base: NoteDoc, heading: string): NoteSection | null {
  const vs = base.sections.filter((s) => s.variant);
  const exact = vs.find((s) => s.heading === heading);
  if (exact) return exact;
  const key = (h: string) => [h.includes("風炉") ? "風炉" : /炉/.test(h) ? "炉" : "", h.includes("濃茶") ? "濃" : h.includes("薄茶") ? "薄" : ""].join();
  const k = key(heading);
  return vs.find((s) => key(s.heading ?? "") === k) ?? (vs.length === 1 ? vs[0] : null);
}

function fm(spec: NewNoteSpec, extra: string[] = []): string {
  const lines = ["---", `title: ${spec.title}`, `kind: ${KIND[spec.folder] ?? "点前"}`];
  if (spec.lineage) lines.push(`lineage: ${spec.lineage}`);
  lines.push("status: 記述途中", `aliases: [${spec.title}]`, ...extra, `created: ${spec.today}`, "---", "");
  return lines.join("\n");
}

export function buildNewNote(spec: NewNoteSpec): { path: string; text: string } {
  const path = `${spec.folder}/${fileName(spec.title)}.md`;
  if (spec.from === "copy" && spec.source && spec.sourceText != null) {
    const body = spec.sourceText.replace(/^---\n[\s\S]*?\n---\n?/, "").replace(/^#\s+.*$/m, `# ${spec.title}`);
    return { path, text: fm(spec, [`copied_from: ${spec.source.path.replace(/\.md$/, "")}`]) + body.trimStart() };
  }
  const base = spec.from === "base" ? spec.source ?? null : null;
  const baseKey = base?.path.replace(/\.md$/, "");
  const out: string[] = [fm(spec, base ? [`bases: [${baseKey}]`] : []), `# ${spec.title}`, ""];
  if (base) out.push(`%%基準「${base.title}」を大項目ごとに参照しています。違う所は、参照の行の下に字下げして書きます。同じ所はそのままで構いません。%%`, "");
  out.push("## 基本的なこと", "- ", "");
  for (const sec of spec.sections) {
    out.push(`## ${sec}`, "");
    const bs = base ? matchSection(base, sec) : null;
    const phases = bs ? bs.phases.filter((p) => p.heading) : null;
    if (phases && phases.length) {
      for (const p of phases) out.push(`### ${p.heading}`, `- → [[${baseKey}#${bs!.heading}#${p.heading}]]`, "");
    } else {
      for (const p of standardPhases(sec)) out.push(`### ${p}`, "- ", "");
    }
  }
  out.push("## 疑問点", "- ", "");
  return { path, text: out.join("\n") };
}
