// Line alignment between two procedures: normalize, 2-gram similarity, Needleman–Wunsch.

/** Spelling variants treated as equal when comparing (left → right). */
export const NORM: [string, string][] = [
  ["窯", "釜"], ["水差", "水指"], ["茶入れ", "茶入"], ["懸垂", "建水"], ["尺立", "杓立"],
  ["刺し通し", "差通し"], ["差し通し", "差通し"], ["居住まい", "居ずまい"], ["居住い", "居ずまい"],
  ["救", "掬"], ["三尺", "三杓"], ["一尺", "一杓"], ["起き合わせ", "置き合わせ"], ["風呂", "風炉"],
  ["仕服", "仕覆"], ["私服", "仕覆"], ["袱紗", "帛紗"], ["大圓", "大円"], ["乃式", "之式"],
  ["お茶", "茶"], ["お湯", "湯"], ["水注ぎ", "水次"], ["廻", "回"], ["周", "回"],
  ["空け", "あけ"], ["開け", "あけ"],
];

export function norm(s: string): string {
  let t = s.normalize("NFKC").replace(/\*\*|__|==/g, "");
  for (const [a, b] of NORM) t = t.replaceAll(a, b);
  return t.replace(/[\s、。，．,.・()（）「」\-]/g, "");
}

function bigrams(s: string): Set<string> {
  const out = new Set<string>();
  for (let i = 0; i < s.length - 1; i++) out.add(s.slice(i, i + 2));
  if (!out.size && s) out.add(s);
  return out;
}

export function sim(a: string, b: string): number {
  const A = bigrams(norm(a)), B = bigrams(norm(b));
  if (!A.size || !B.size) return 0;
  let n = 0;
  for (const x of A) if (B.has(x)) n++;
  return (2 * n) / (A.size + B.size);
}

export interface Pair<T> { left: T | null; right: T | null; score: number }

/** Global alignment of two sequences by text similarity. */
export function align<T>(L: T[], R: T[], text: (x: T) => string, gap = -0.15, thr = 0.35): Pair<T>[] {
  const n = L.length, m = R.length;
  const S: number[][] = Array.from({ length: n + 1 }, () => new Array(m + 1).fill(0));
  const B: string[][] = Array.from({ length: n + 1 }, () => new Array(m + 1).fill(""));
  const lt = L.map(text), rt = R.map(text);
  for (let i = 1; i <= n; i++) { S[i][0] = S[i - 1][0] + gap; B[i][0] = "u"; }
  for (let j = 1; j <= m; j++) { S[0][j] = S[0][j - 1] + gap; B[0][j] = "l"; }
  const cache: number[][] = Array.from({ length: n }, () => new Array(m).fill(-1));
  const s = (i: number, j: number) => (cache[i][j] >= 0 ? cache[i][j] : (cache[i][j] = sim(lt[i], rt[j])));
  for (let i = 1; i <= n; i++)
    for (let j = 1; j <= m; j++) {
      const d = S[i - 1][j - 1] + s(i - 1, j - 1) - thr, u = S[i - 1][j] + gap, l = S[i][j - 1] + gap;
      if (d >= u && d >= l) { S[i][j] = d; B[i][j] = "d"; }
      else if (u >= l) { S[i][j] = u; B[i][j] = "u"; }
      else { S[i][j] = l; B[i][j] = "l"; }
    }
  const out: Pair<T>[] = [];
  let i = n, j = m;
  while (i > 0 || j > 0) {
    const b = B[i][j];
    if (b === "d") { out.push({ left: L[i - 1], right: R[j - 1], score: s(i - 1, j - 1) }); i--; j--; }
    else if (b === "u") { out.push({ left: L[i - 1], right: null, score: 0 }); i--; }
    else { out.push({ left: null, right: R[j - 1], score: 0 }); j--; }
  }
  return out.reverse();
}

/** Character diff for highlighting: returns segments [text, changed]. */
export function charDiff(a: string, b: string): [[string, boolean][], [string, boolean][]] {
  const n = a.length, m = b.length;
  if (n * m > 40000) return [[[a, true]], [[b, true]]];
  const L: number[][] = Array.from({ length: n + 1 }, () => new Array(m + 1).fill(0));
  for (let i = n - 1; i >= 0; i--)
    for (let j = m - 1; j >= 0; j--)
      L[i][j] = a[i] === b[j] ? L[i + 1][j + 1] + 1 : Math.max(L[i + 1][j], L[i][j + 1]);
  const A: [string, boolean][] = [], Bs: [string, boolean][] = [];
  const push = (arr: [string, boolean][], ch: string, chg: boolean) => {
    const last = arr[arr.length - 1];
    if (last && last[1] === chg) last[0] += ch; else arr.push([ch, chg]);
  };
  let i = 0, j = 0;
  while (i < n && j < m) {
    if (a[i] === b[j]) { push(A, a[i], false); push(Bs, b[j], false); i++; j++; }
    else if (L[i + 1][j] >= L[i][j + 1]) { push(A, a[i], true); i++; }
    else { push(Bs, b[j], true); j++; }
  }
  while (i < n) push(A, a[i++], true);
  while (j < m) push(Bs, b[j++], true);
  return [A, Bs];
}
