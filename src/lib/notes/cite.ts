// Citations of the instruction books in hidden comments: "%%教2 p.24%%", "%%教2 p.21, 27, 用語 p.124%%".
// Book n's transcription lives at "_教則本/<n>_*.md" with "## p.24–25 …" headings.
import type { NoteDoc } from "./model";

export interface Cite { book: string; pages: number[]; text: string }

export function parseCites(hidden: string): Cite | null {
  const m = hidden.match(/^教(\d+)\s*(.*)$/);
  if (!m) return null;
  const pages = [...m[2].matchAll(/(\d+)(?:[–-](\d+))?/g)].map((x) => Number(x[1]));
  return pages.length ? { book: m[1], pages, text: hidden } : null;
}

/** Transcription note of book n. */
export function bookDoc(docs: NoteDoc[], book: string): NoteDoc | null {
  return docs.find((d) => d.path.startsWith("_教則本/") && d.name.startsWith(book + "_")) ?? null;
}

/** Heading of the section that covers page p ("p.24–25 …" or "p.24 …"). */
export function headingForPage(doc: NoteDoc, p: number): string | null {
  for (const s of doc.sections) {
    const m = s.heading?.match(/^p\.(\d+)(?:[–-](\d+))?/);
    if (m && Number(m[1]) <= p && p <= Number(m[2] ?? m[1])) return s.heading;
  }
  return null;
}
