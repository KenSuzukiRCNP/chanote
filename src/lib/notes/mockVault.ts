// Fictional sample vault for browser development (vite dev without Tauri). Not real notes.
const files: Record<string, { text: string; mtime: number }> = {};
let vault: string | null = "/mock/点前ノート";
const put = (p: string, text: string) => (files[p] = { text, mtime: Date.now() });

put("基準/薄茶・風炉.md", `---
title: 薄茶・風炉
kind: 基準
lineage: 平点前
status: 記述途中
---

# 薄茶・風炉

## 薄茶・風炉

### 準備
- 茶碗に茶巾・茶筅・茶杓を仕組む %%S%%
- 水指に八分目の水 %%S%%

### 運び出し・展開
- 水指を運び、定座に置く
- 棗と茶碗を運び、水指正面に置き合わせる
- 建水を運び、柄杓を構えて蓋置を置く
  - 蓋置は敷板の左角

### 清め
- 棗を清めて水指の前左寄りに置く
- 茶杓を清めて棗の上に置く
- 湯を汲んで茶碗に入れ、置き柄杓
- 茶筅通し

### 点茶
- 茶を二杓入れる
- 湯を汲んで切り柄杓
- 茶を点てて出す
`);
put("基準/薄茶・炉.md", `---
title: 薄茶・炉
kind: 基準
bases: [基準/薄茶・風炉]
---

# 薄茶・炉

## 炉・薄茶

### 準備
- → [[基準/薄茶・風炉#薄茶・風炉#準備]]

### 運び出し・展開
- → [[基準/薄茶・風炉#薄茶・風炉#運び出し・展開]] と同様。ただし以下が異なる：
  - 蓋置は炉縁の左角の手前 #推測

### 清め
- → [[基準/薄茶・風炉#薄茶・風炉#清め]] と同様。ただし以下が異なる：
  - 茶筅通しのときに釜の蓋を閉める

### 点茶
- 茶を二杓入れる
- 湯を汲んで置き柄杓 #推測
- 茶を点てて出す？
`);
// a few short notes so the textbook-ordered list shows matches (名前の揺れ・系統・その他)
const stub = (path: string, title: string, extra = "") => put(path, `---
title: ${title}
${extra}status: 記述途中
---

# ${title}

## 基本的なこと
- （サンプル）
`);
stub("点前/茶箱 卯の花.md", "茶箱 卯の花", "lineage: 茶箱\n");
stub("点前/長板.md", "長板", "lineage: 小習\naliases: [長板総荘]\n");
stub("点前/炭手前.md", "炭手前");
stub("点前/唐物.md", "唐物", "lineage: 四ヶ伝\n");
stub("点前/重ね茶碗のメモ.md", "重ね茶碗のメモ", "lineage: 小習\n");
stub("七事式/且座.md", "且座", "lineage: 七事式\n");
stub("割稽古/帛紗の扱い.md", "帛紗の扱い");
stub("資料/道具の名前.md", "道具の名前");
put("基準/炭手前・炉.md", `---
title: 炭手前・炉
kind: 基準
---

# 炭手前・炉

## 炉・初炭
### 準備
- 炭斗に炭を組む
  - 胴炭を手前に
    - 割れ目を客側に向けない #要確認
- 灰器に湿し灰
### 釜をかける
- 鐶を掛けて釜を据える
  - 釜のゆがみを正す
- 前茶のあとは → [[#炉・初炭（前茶のあと）]]

## 炉・初炭（前茶のあと）
### 準備
- → [[#炉・初炭#準備]]
### 釜に水を注いで釜をかける
- 灰器を持って帰り、水次を持ち出す %%サンプル%%
  - 蓋置を扱って釜正面に
- 水を注ぎ、茶巾で釜を清める
`);
put("_提案/2026-11-30-サンプル.md", `---
kind: 表記統一
status: 未処理
---

# 表記統一の提案

## 窯 → 釜（1件・確実・変換ミス）

- [ ] このルールをすべて採用 %%rule: 窯=>釜%%
- [ ] [[基準/薄茶・炉]] 9行目　…柄杓を窯に預ける… %%item: 基準/薄茶・炉.md|窯=>釜|柄杓を窯に預ける%%
`);

export function mockNotes(cmd: string, args: Record<string, unknown>): unknown {
  switch (cmd) {
    case "notes_vault": return { path: vault, suggestions: ["/mock/点前ノート"] };
    case "notes_vault_set": vault = String(args.path) || null; return undefined;
    case "notes_vault_choose": vault = "/mock/点前ノート"; return vault;
    case "notes_prepare": return 0;
    case "notes_list": return Object.entries(files).map(([path, f]) => ({ path, mtime: f.mtime, size: f.text.length }));
    case "notes_read": {
      const f = files[String(args.path)];
      if (!f) throw new Error("not found " + args.path);
      return { text: f.text, mtime: f.mtime };
    }
    case "notes_write": {
      const p = String(args.path), f = files[p];
      if (f && args.expectedMtime != null && f.mtime !== args.expectedMtime) throw new Error(p + " was changed outside chanote");
      files[p] = { text: String(args.text), mtime: Date.now() + 1 };
      return files[p].mtime;
    }
    case "notes_asset": return "";
  }
  throw new Error("mock notes: " + cmd);
}
