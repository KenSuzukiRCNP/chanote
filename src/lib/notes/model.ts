// Procedure notes (手順ノート): Markdown files in an Obsidian-style vault.
// Format: brainstorming FORMAT.md v0.1 — mirrored in docs/notes-format.md.

export interface NoteFile {
  /** path relative to the vault root, with "/" separators, e.g. "点前/台子.md" */
  path: string;
  /** modification time, ms since epoch */
  mtime: number;
  size: number;
}

export interface NoteItem {
  /** 0 = top level bullet (概要), 1.. = details. Plain paragraphs get depth 0 and bullet=false */
  depth: number;
  bullet: boolean;
  /** text without the bullet marker, hidden comments and tags removed */
  text: string;
  /** original line */
  raw: string;
  /** 1-based line number in the file */
  line: number;
  /** #tags on the line (without '#'), e.g. ["推測", "要確認"] */
  tags: string[];
  /** contents of %%…%% comments (sources, notes) */
  hidden: string[];
  /** "- → [[target]]" reference line */
  ref?: { target: string; partial: boolean };
  /** ![[assets/x.jpg]] */
  image?: string;
  /** contains a question mark or #要確認 / #推測 */
  uncertain: boolean;
}

export interface NotePhase {
  /** heading text as written, e.g. "清め（道具を清める）"; null for lines before the first ### */
  heading: string | null;
  /** canonical phase name (清め, 点茶, …) or null */
  canon: string | null;
  /** 1-based file line of the ### heading (0 when there is none) */
  line: number;
  items: NoteItem[];
}

export interface NoteSection {
  heading: string | null;
  /** true when the heading names a variant (風炉・濃茶, 点前・炉, …) */
  variant: boolean;
  /** 1-based file line of the ## heading (0 for the preamble) */
  line: number;
  phases: NotePhase[];
}

export interface NoteDoc {
  path: string;
  /** file name without folder and .md */
  name: string;
  title: string;
  folder: string;
  fm: Record<string, unknown>;
  aliases: string[];
  sections: NoteSection[];
  counts: { guess: number; check: number; question: number; refs: number };
}
