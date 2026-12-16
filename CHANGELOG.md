# Changelog

chanote の変更履歴です。形式は [Keep a Changelog](https://keepachangelog.com/ja/1.1.0/) に、
バージョン番号は [Semantic Versioning](https://semver.org/lang/ja/) に従います。
各版の冒頭に英語の要約を添えています。

All notable changes to chanote are listed here, newest first. Each version starts with a
one-paragraph English summary; the details are in Japanese.

## [Unreleased]

### 予定
- Android の同期フォルダ対応
- 同期フォルダの変更ログの整理(古いログをまとめる)
- 人物・場所の入力補完(コンボボックス)
- 統計の期間の任意指定、CSV の列選択
- 流派パック(裏千家以外)の追加 ── [docs/school-packs.md](docs/school-packs.md) 参照

## [0.9.3] - 2026-12-16

Fixes two small editor bugs: choosing yourself as host in a procedure row now makes your own
role 亭主 (it fell back to 客), and choosing 台子点前 (or 立礼) prefills its shelf.

### 修正
- 点前行の「亭主」に自分を選ぶと、右隣の「自分」が亭主にならず客になっていた（自分の参加者行を作った直後、同じ行を別の亭主とみなして客に戻していた）。
- 点前で「台子点前」を選んでも棚に台子が入らなかった。「台子点前」は台子、「立礼」は立礼棚を既定で入れる（流派パック 2026.12.3）。一覧で編集済みの点前は既定値を上書きしない。

## [0.9.2] - 2026-12-13

**Summary.** Better counting of who did what. Rows of a 七事式 can list people as "in the
party" (参加・一座) when roles are not fixed or not recorded — new participants of a 七事式 row
get it by default. Statistics show the number of days (distinct dates, so splitting a day
into several records no longer changes it) and count rows you only watched (見学) and
七事式 parties apart from rows as a guest. Every participant can be marked online and given a
site (which room, for lessons that connect several rooms; usually empty); your own online
mark is the record's "Online". Export format 6 (additive).

### 追加
- **点前行の参加者の役に「参加（一座）」**: 花月のように役が入れ替わる式や、誰が何の役をしたか残っていない七事式で使う。七事式の行で参加者を足すと、この役で入る。「?（不明）」は「役はあったが記録が無い」の意味のまま。
- **参加者ごとの「オンライン」と「拠点」**: 会の名簿（いた人・茶事の名簿）と点前行の参加者の両方。拠点は場所の一覧から選ぶか自由に書く（空でよい）。自分の「オンライン」は記録の「オンライン」と同じもの。
- **統計に「日」**: 記録のある日付の数。1回の稽古を複数の記録に分けても変わらない。

### 変更
- 統計の合計で、**見学**と**参加（七事式）**を「同席」（客・半東・水屋）から分けて数える。人・場所別の「同席」も同様。
- CSV の参加者欄に拠点 `<拠点>` とオンライン `~` を付ける。
- エクスポート形式 6（項目の追加のみ。古い形式はそのまま読み込める）。

## [0.9.1] - 2026-12-07

**Summary.** Procedure notes on iPhone/iPad: choose the Obsidian vault in iCloud Drive once
and browse the notes in textbook order, read them with references expanded and textbook
figures, and compare sections; editing stays in Obsidian ("Open in Obsidian"). Notes only in
iCloud are downloaded first. Sections of charcoal procedures (炉・初炭 …) and cases written
in brackets (炉・初炭（前茶のあと）) are procedure sections that can be compared, and
references inside the same note (`→ [[#炉・初炭#準備]]`) work. Nested list levels are easier
to tell apart.

### 追加
- **iPhone・iPad で手順ノートを見る**: 下のタブに「手順ノート」。「保管庫を選ぶ」でファイルの画面から iCloud Drive → Obsidian → 保管庫 を選ぶと、
  次回から自動で開きます。一覧(教則本順・フォルダ別)、ノート(記述レベル・参照の展開・図)、比較、記録の「手順」リンクが使えます。
  iCloud にしかないノートは先にダウンロードし、届いたものから表示します(「ダウンロード中 n件」)。
  iPhone では閲覧のみで、編集・新しいノート・修正提案は Mac で。「Obsidianで開く」で iPhone の Obsidian に渡せます。
- **場合分けの節**: `## 炉・初炭（前茶のあと）` のように、手順の語のあとに（　）で場合を書いた節も手順の節として扱い、比較できます。
- **同じノートの中の参照**: `- → [[#炉・初炭#準備]]`、文中の `[[#炉・初炭]]`。

### 変更
- 手順ノート: `## 風炉・初炭` `## 炉・後炭` のような炭手前の節も版（バリエーション）として扱い、比較できるようにした。
- ノートの箇条書き: 段ごとに字下げを深くし、縦の線でどの行にぶら下がるかを示し、行頭の記号を段で変え(● ○ ▪)、2段目以降は少し小さい字に。

## [0.9.0] - 2026-12-04

**Summary.** Who did what is recorded per row. Everyone in a row — you and the host
included — is a participant with a stance (亭主・客・半東・水屋・見学) and any number of
役: 貴人, 清次, 正客, 詰, or free text such as 月・花・東. The same 七事式 done twice with
different roles is two rows (a "duplicate row" button helps). A 七事式 row has a 内訳: the
procedures done inside it and who did them (the 濃茶 of 濃茶付花月, the 炭 of 炭付花月,
later the 花's 薄茶); 濃茶付 / 炭付 start a line by themselves. Statistics count procedures
you did inside a 七事式 in their own column ("式の中", or merged on request) and how
often you had each 役. At lessons and workshops the event-wide roster with roles is
replaced by a list of who was there; 茶事・茶会 keep it. The row's 貴人 axis is gone.
Existing records are converted on first start; the database is copied before the upgrade.

### 追加
- **行ごとの参加者に自分と亭主も**: 参加者の表に自分・亭主も入ります。立場(亭主・客・半東・水屋・見学・?)、席(客のみ、1=正客)、
  **役**(貴人・清次・正客・詰 と 月・花・香・炭・東 などの自由入力。複数可)、メモ。カード上段の「亭主」「自分」は、この表を書き換える近道です。
  自分が2回・亭主が2人・同じ人が2回 のときは注意を表示します。
- 貴人点・貴人清次・貴人清次花月 など **貴人の席がある点前** では、参加者の欄に「＋ 貴人」「＋ 清次」のボタン。
- **内訳**: 七事式などの行に「この中で行った点前とした人(役割でも可)、回数、メモ」。濃茶付 → 濃茶(亭主)、
  貴人清次＋濃茶付 → 貴人清次の濃茶(亭主)、炭付 → 初炭 を自動で追加。一覧には自分がした内訳を表示します。
- **この行を複製**: 同じ点前(式)をもう一度。役を入れ替える講習会などに。
- **稽古・講習会の「この会にいた人」**: 名前だけの一覧。行の参加者を選ぶときに「いた人から」で加えられます(引き継ぎはしません)。
- **統計**: カバレッジに「式の中」(内訳で自分がした点前)の列と「式の中の点前も合算」の切り替え。
  **役の回数**(貴人・清次・正客・詰・月・花 …、主な点前と最終日)の表。見出しに「式の中」の件数。
- 更新前のデータベースを自動で複製(`chanote.before-schema-7.sqlite`、データフォルダ内)。

### 変更
- 会全体の参加者(役割付き)と「会での役」は **茶事・茶会のときだけ**。参加者を書かない行はこれを引き継ぎます。
  稽古・講習会では役割のない「いた人」になり、引き継ぎもしません。
- 行の **「貴人」軸を廃止**(貴人点・貴人清次は v0.8 から独立の点前、七事式では付物、誰が貴人だったかは役)。クロス表の軸からも外しました。
  流派パックの `kinin` は「貴人の席がある」という目印として残します。
- 客の席 1 は正客の役と同じ扱い(どちらかを入れればもう片方も)。
- 「自分の役割メモ」欄は廃止し、参加者の表の自分の行のメモと役に。
- データベースはマイグレーション 007(参加者の役・内訳・形式)。書き出しは `schema_version: 5`。CSV は `kinin` 列の代わりに `my_yaku` と `parts`、参加者は自分と亭主を含み役付き。

### 既存の記録の変換(初回起動時に1回)
- 亭主の欄 → 参加者の「亭主」。自分の役割 → 自分の参加者の行(正客 → 客・席1・役 正客、お詰 → 客・役 詰)。
  役割メモの 貴人・清次・正客・詰・月・花・香・炭・東 は役に、それ以外はメモのまま。参加者のメモも同様。お詰の印 → 役 詰。
- 稽古・講習会で会の参加者を引き継いでいた行は、その人たちを行の参加者として持つようになり、会の名簿は「いた人」に。
- 茶事・茶会で引き継ぎどおりの行は引き継いだまま、違う行は自分の参加者を持つように。
- 付物 濃茶付・炭付 から内訳を作成(濃茶はした人=亭主、炭は ?)。行の貴人の値は捨てます。
- 古い版の端末から同期で届く記録や古い JSON の読み込みにも同じ変換をかけます。

## [0.8.1] - 2026-12-02

**Summary.** The list of procedure notes follows the order of the textbooks (『点前教則』
1–25, 七事式 1–8, then 四ヶ伝 and 奥伝). Every textbook procedure is listed; one without a
note is a placeholder that opens the new-note form with its name, folder, lineage and
sections filled in. Notes are matched to procedures more leniently (「茶箱 卯の花」 =
卯の花点前, 「且座」 = 且座之式), which also improves the 手順 link on records. Notes that
are not in the textbooks go under 四ヶ伝・奥伝・七事式 or a volume by their lineage, or under
茶事・割稽古・その他. The folder view is still available.

### 追加
- **手順ノートの「教則本順」表示**(既定): 教則本の巻の順に、点前ごとにノートを並べます。ノートの無い点前は点線の「＋ 点前名」で表示し、
  押すと題名・フォルダ・系統・節の入った「新しいノート」が開きます(始め方はそこで選びます)。中置・大炉・逆勝手・台目・向切・隅炉も巻として並びます。
  見出しに「ノートあり n / m」。教則本にないノートは系統(lineage)で 四ヶ伝・奥伝・七事式 や巻の末尾に、割稽古・茶事・資料のフォルダはそれぞれの欄に。
  「フォルダ別」に切り替えるとこれまでの一覧。
- 流派パックに `curriculum`(教則本の構成)。裏千家パックは『点前教則』1〜25 巻・七事式 1〜8 巻の収録内容に合わせました(2026.12.2)。

### 変更
- ノートと点前の照らし合わせを緩くしました(全角半角・空白・「・」、先頭の「茶箱」、末尾の「之式」「点前」を無視。教則本の一覧にある別名も使う)。
  記録の「手順」リンクと、ノートの画面の「この点前の記録」も同じ規則です。割稽古・茶事・資料のノートは点前に結び付けません。
- 新しいノートで節を選ばずに作れる場合を追加(七事式など)。

## [0.8.0] - 2026-12-02

**Summary.** The list of procedures now follows the 淡交社『裏千家茶道 点前教則』series
(入門 → 薄茶・濃茶 → 炭 → 棚 → 立礼 → 小習事 → 応用 → 茶箱 → 長板 → 台子, then 四ヶ伝・奥伝・
七事式). Procedures done with a shelf, long board or daisu — 棚点前, 長板総荘, 長板二つ置,
台子点前, 立礼, 和親棚, 座礼棚 — are procedures of their own, with their shelf filled in or
chosen from their own shelves; 貴人点, 貴人清次 and 続き薄茶 are no longer counted as 平点前.
Existing records are converted once. A new field records how the 炉 is cut (四畳半切, 隅炉,
向切, 台目切; with 本勝手/逆勝手 the 八炉). Attachments are no longer photos only: PDF,
documents, audio and video can be attached, opened in the system viewer, and marked as
茶会記 (shown in the list and filterable).

### 追加
- **炉の切り方**(四畳半切・隅炉・向切・台目切): 炉・釣釜・透木のときに表示。新しい記録は四畳半切が既定。
  勝手(本勝手/逆勝手)と合わせて八炉になります。クロス表の軸に「炉の切り方」。一覧には四畳半切以外と逆勝手を表示。
- **棚・長板・台子の点前**: 「棚点前」(小棚・大棚)、「立礼」(点茶盤・春秋棚)、「長板総荘」「長板二つ置」、
  「台子点前」(竹台子・及台子 など)、応用点前の「和親棚」「座礼棚」を独立した点前にしました。
  それぞれ 薄茶点前/濃茶点前 の呼び名付き。棚の欄は、その点前で使う棚だけから選びます(長板総荘などは自動)。
  平点前を選んだあとで棚の欄に長板総荘などを選ぶと、その点前に切り替わります。
- **添付の種類を拡大**: PDF・Word/Pages・Excel/Numbers・テキスト・音声・動画も添付できます。
  写真はサムネイル、それ以外は一覧(Mac では PDF などの1頁目をサムネイルに)。「開く」で既定のアプリ(プレビューなど)。
  iPhone では PDF・画像・音声・動画をアプリ内で表示。iPhone では「写真」と「ファイル」の2つのボタン。
  100MB を超えるファイルは注意を表示。ファイルは同期フォルダを経由して他の端末にも届きます。
- **茶会記の印**: 添付に「茶会記」の印。印の付いた記録は一覧に 📄、絞り込みに「茶会記あり」。
- 裏千家パック: 及台子・点茶盤・春秋棚・和親棚・座礼棚(棚の一覧)、初炭所望・後炭所望(炭所望の呼び名)、
  貴人清次濃茶付花月之式、貴人点/貴人清次の 薄茶点前・濃茶点前。

### 変更
- **点前一覧の構成と並び**を教則本に合わせました: 入門(盆略点前・千歳盆点前)/平点前(運び)/炭手前/棚/立礼/
  小習事/応用点前(続き薄茶・流し点・名水点・季節の点前・和親棚・座礼棚)/茶箱/長板/台子/四ヶ伝/奥伝/七事式。
  名前も教則本の表記に(卯の花点前・和敬点前・色紙点前、七事式は「…之式」)。
- **貴人点・貴人清次・続き薄茶**は平点前の呼び名ではなく、それぞれ独立した点前として数えます。
- 勝手の「順勝手」の表示を「本勝手」に。
- **既存の記録の変換**(初回起動時に1回): 平点前で棚が長板総荘・台子・小棚などの記録はその点前に、
  平点前の 貴人点・貴人清次・続き薄茶 はそれぞれの点前に、炉の記録で切り方が未入力のものは四畳半切に。
  平点前に棚を付けた自分の呼び名(例:「長板濃茶」)も、その棚の点前の呼び名に移ります。
  変換は各端末で同じ規則で行うので同期で食い違いません。古い版の端末から届いた記録や、古い JSON の読み込みにも同じ変換をかけます。
- データベースはマイグレーション 006(炉の切り方・添付の印)。書き出しは `schema_version: 4`。CSV に `ro_kiri` 列。

## [0.7.0] - 2026-12-01

**Summary.** Procedure notes get editing. The top of a note and of the comparison now stays
fixed while the body scrolls, with a table of contents on the left. Figures can be shown,
hidden, or shown alone. A built-in editor (with live preview, Cmd/Ctrl-S) edits a note; in
the note view, an uncertain line (`#要確認`, `#推測`, `？`) is confirmed with one click and
any own line can be edited in place. The comparison has an edit mode: copy a line that only
one side has to the other side, or adopt one side's wording for a step both sides have.
Every write keeps a backup in `_履歴/` and refuses to overwrite a file changed elsewhere.

### 追加
- ノートの編集: 「編集」でエディタ（左に Markdown、右にプレビュー）。Cmd/Ctrl-S で保存、Tab／Shift-Tab で字下げ、`#要確認`・`#推測`・出典・参照の挿入ボタン。
- ノート表示で、不確実な行に「✓確認済み」ボタン（`#要確認`／`#推測`／末尾の `？` を外し、`%%確認 日付%%` を付ける）。自分の行は ✎ でその場で書き換えられる。
- 比較の「編集モード」: 片側にしか無い行を → ／ ← で反対側に写す（直前の対応行の後ろに入る）。表現だけ違う同じ手順は、どちらかの言い回しを採用できる。
- 目次（左の欄。☰ で開閉）。
- 図の表示を「表示／隠す／図だけ」から選べる。

### 変更
- ノート表示・比較・提案の画面は、上の操作欄を固定し、本文だけがスクロールする。

### 修正
- 手順ノートでスクロールすると操作欄が画面から消えていた（0.6.1 の sticky が効いていなかった）。
- 書き込み時、ほかで変更されたファイルは上書きせず、再読込を促す。

## [0.6.2] - 2026-12-01

**Summary.** Procedure notes: source comments like `%%教2 p.24%%` become links to that page
of the book transcription (`_教則本/`), a "Books" button opens the transcriptions, images
written as `![[file|caption]]` display, and proposals without applicable items open as notes.

### 追加
- 出典リンク: 「出典を表示」で `%%教2 p.24%%` が教則本の文字起こし（`_教則本/2_…md`）の該当頁へのリンクになる。
- 手順ノート一覧に「教則本」ボタン（`_教則本/` がある場合）。

### 修正
- `![[画像|説明]]` 形式の画像が表示されなかった。
- 適用項目の無い提案（照合レポートなど）を開くと何も出なかった。ノートとして開くリンクを表示。

## [0.6.1] - 2026-11-30

**Summary.** Procedure notes: start a new note from a base note (every phase refers to the
base, so you write only the differences), from an empty skeleton of the standard phases, or
as a copy. Sections and phases fold, in the note view and in the comparison (where each phase
shows how many lines differ). The comparison's controls stay visible while scrolling.
Proposals in which two fixes touch the same sentence now apply both.

### 追加
- **新しいノート**(手順ノート → 「＋ 新しいノート」): 題名・フォルダ・節(風炉/炉 × 濃茶/薄茶 ほか)を選び、始め方を選ぶ。
  - 基準から: 基準ノートの大項目ごとに `→ [[基準#節#大項目]]` を並べた雛形。違う所だけを参照の行の下に字下げして書く。
  - 空の雛形: 標準の大項目(濃茶は問答、炉の濃茶は中仕舞いも)。
  - 複製: 既存のノートを写して書き換える。
  - 作成後に Obsidian で開く(既定でオン)。
- 節・大項目を畳む／開く(▸▾、「すべて畳む」「すべて開く」)。閲覧画面では畳んだ状態をノートごとに覚える。比較画面では大項目ごとに違いの行数を表示。

### 変更
- 比較画面の選択欄と「同じ行を隠す」などの操作欄を、スクロールしても上に残るようにした(閲覧・修正提案の操作欄も同様)。
- 内容の無い箇条書き(`- ` だけの行)は表示しない。

### 修正
- 修正提案で、同じ文に2つの修正がある場合(例: 「三尺救って」→「三杓掬って」)、2つ目が「見つからない」になっていたのを修正。採用済みの修正を当てはめた文でも探す。
- ルールの全項目を処理すると、ルールの行にも ✓ が付く。

## [0.6.0] - 2026-11-30

**Summary.** Procedure notes (手順ノート): chanote reads a folder of Markdown notes — an
Obsidian vault, e.g. in iCloud Drive, so the same notes are edited in Obsidian on the Mac
and iPhone — and adds what a plain editor cannot: a detail-level control, expansion of
"same as …" references, marks for inferred and to-be-checked lines, a side-by-side
comparison of any two procedures aligned by phase and line, and a review screen for
proposed corrections (accept / reject / keep, applied with a backup of the old version).
Temae in the records link to their note, and a note shows how often and when it was last
practised. Desktop only for now. Format: [docs/notes-format.md](docs/notes-format.md).

### 追加
- **手順ノート**(サイドバー「手順ノート」、設定 → 手順ノート): Obsidian の保管庫フォルダを選んで読み込む。本文の編集は Obsidian で行う(「Obsidian で開く」)。
  - 一覧: フォルダ別、検索、「#推測 あり」「#要確認 あり」「？ あり」「手順のあるノート」で絞り込み。
  - 閲覧: 記述レベル(概要/標準/詳細まで)、参照(`→ [[ノート#節#大項目]]`)の展開、出典(`%%…%%`)の表示、不確実な箇所の印。
  - 比較: 任意の2つの節を、大項目→行の順に揃えて左右に並べる。参照は展開して比べ、表記ゆれ(窯/釜、仕服/仕覆 など)は同じものとして扱う。「同じ行を隠す」「文ごとに分ける」。
  - 修正提案(`_提案/` の Markdown): 項目ごと・ルールごとに採用/却下/保留を選んで適用。旧版は `_履歴/日時/` に保存。ノートが外部で変更されていたら適用しない。Obsidian のチェックボックスで付けた採用もそのまま扱える。
  - 稽古記録との連携: 記録の点前に「手順」リンク(題名・別名が点前名と一致するノート)。ノートには稽古回数・最後に稽古した日と「記録を見る」。

## [0.5.1] - 2026-10-30

**Summary.** Sync between devices through a folder in iCloud Drive, Dropbox or similar:
each device keeps its own database and writes a log of its changes to the folder; the
others apply it. Joining with existing records merges matching ones instead of doubling
them; concurrent edits keep the later one and list the other under Settings → Sync →
Conflicts so it can be restored. Works on macOS, Windows, Linux and iOS (iCloud Drive);
not yet on Android. HEIC photos on iOS are converted to JPEG, so they get thumbnails.
iOS and Android app icons.

### 追加
- **同期**(設定 → 同期): iCloud Drive / Dropbox などのフォルダを選び、「新しい日記を作る」か「この日記に参加」。
  以後、起動時・保存の数秒後・3分ごと・アプリに戻ったときに自動で同期し、「今すぐ同期」もできます。
  データベース本体はフォルダに置かず、各端末が自分の変更だけを `chanote-sync/<日記>/log/<端末>/` に
  追記します(同じファイルを2台が書くことはありません)。写真の原本も同じフォルダを経由します。
- **参加時の統合**: 参加する端末に既にある記録は、日付・場所・点前の並びが同じなら同じ記録として扱い、
  二重になりません(JSON で移した記録など)。
- **競合**: 2台が同じ記録をほぼ同時に変えた場合は新しい変更を残し、もう一方を「競合」に置きます。
  「こちらに戻す」で復元できます。中身が同じなら競合にしません。
- iOS: フォルダ選択とアクセス保持のための小さなネイティブ部品(`crates/tauri-plugin-chanote-native`)。
  iCloud にしかないファイルはダウンロードを依頼し、次の同期で取り込みます。
- iOS / Android のアプリアイコン(デスクトップ版のアイコンから生成)。

### 変更
- データベースはマイグレーション 005 で更新されます(記録と写真に端末をまたいで使う ID を付与、同期用の表を追加)。
- バックアップから復元すると、その端末の同期設定は解除されます(別の端末の同期 ID を引き継がないため)。
  復元後にもう一度「この日記に参加」を選んでください。

### 修正
- iOS で HEIC の写真にサムネイルが付かなかった(取り込み時に JPEG へ変換)。

### 既知の制限
- Android ではまだ同期できません(JSON の書き出し/読み込みでやり取り)。
- 別々の端末で同じ人・場所を別々に登録すると、同期後に2件並びます(リスト編集で片方を非表示に)。

## [0.5.0] - 2026-10-16

**Summary.** chanote runs on phones: iOS (installed from Xcode on your own device for now)
and Android (APK on the Releases page). Single-column layout with bottom tabs below 768 px,
system file pickers, exports and backups to the Files app (iOS) or the save dialog (Android),
restore without restart. 灰形 added to the Urasenke pack. Release notes per version live in
`docs/releases/`.

### 追加
- **スマートフォン版**: 同じコードから iOS / Android をビルドできるようにしました(Tauri 2 モバイル)。
  幅 768px 未満では1列レイアウトと下部タブに切り替わります。入力欄は 16px(iOS のズーム防止)。
- **モバイルでのファイル操作**: 書き出し・バックアップは iOS では「ファイル」アプリ(このiPhone内 → chanote)、
  Android では保存ダイアログへ。読み込み・復元・写真の添付はファイルピッカーから(写真は WebView 側で読み、
  バイナリのまま Rust へ渡します)。
- **Android の APK** を GitHub Actions で作成し Release に添付(署名用 Secrets があればリリース署名、
  なければデバッグ署名)。`scripts/android-signing.py`。
- **裏千家パック**: 炭手前に 灰形 を追加(風炉・茶なし)。
- 設定に「動作環境」を表示。`docs/releases/vX.Y.Z.md` にリリースノート。

### 変更
- **復元**は再起動せず、その場でデータベースを開き直して画面を再読み込みします(iOS はアプリを再起動できないため)。
- 読み込み元はファイルパスまたは JSON 本文のどちらでも受け付けるようになりました(内部 API)。

### 既知の制限
- iOS で HEIC を添付すると原本は保存されますがサムネイルは作られません(次版で対応予定)。
- iOS 版は Apple Developer Program なしでは配布できないため、Releases には含まれません。

## [0.4.0] - 2026-10-11

**Summary.** A record is now an *event*: its form (lesson, chaji, chakai, workshop), the
kind of chaji / chakai, a practice-or-real flag, my role at the event and a roster (host,
guests with seats, assistant, back room) that every temae inherits unless it lists its own
participants. New "Events" statistics, form / practice filters, a Duplicate button, four more
七事式 procedures, and event kinds as editable vocabulary. Database migration 004 and export
schema 3 (older exports still import).

### 追加
- **会の形式と稽古/本番**: 「稽古 / 講習会 / 本番」の区分を、**形式**(点前・茶事・茶会・講習会)と
  **稽古**チェック(オフ=本番)の2軸に分けました。練習茶事は「茶事 + 稽古」、自宅でのおもてなしは
  「茶会 + 本番」のように迷わず記録できます。
- **会の種類**: 茶事(正午・朝・夜咄・暁・飯後・跡見・不時・夕去り・口切・立礼・一客一亭)と
  茶会(初釜・月釜・大寄せ・野点・追善・炉開き・名残)を選べます。リスト編集「会の種類」で追加できます。
- **会の参加者(名簿)**: 亭主・連客(席順・詰)・半東・水屋・見学を会全体で一度だけ書きます。
  点前に参加者が書かれていなければこの名簿を引き継ぎ、統計もそれを使います。「この点前だけ変える」で
  点前ごとの差分も書けます。
- **この会での自分**: 会全体での役割(亭主・正客・客・詰・半東・水屋・見学)と席。
  点前行の自分の役割の既定値にもなります。役割に「詰」を追加。
- **統計「会」タブ**: 形式別・種類別の回数(稽古 / 本番)、会での自分の役割別の回数と最終日。
  統計全体に「稽古のみ / 本番のみ」の切り替え。クロス表に 形式・会の種類・稽古/本番・会での自分の役割 の軸。
- **絞り込み**に 形式 と 稽古/本番 を追加。一覧には会の種類と「本番」のバッジ、名簿の行を表示。
- **複製**: 記録の編集画面から、日付以外をコピーした新しい記録を作れます(講習会2日目など)。
- **裏千家パック**: 七事式に 唱和之式・清友之式・花寄之式 を追加。且座之式を分類にし、
  東貴人且座之式をそのバリエーション(貴人点)として追加。
- サンプルデータを3年分(222件)に拡充。稽古茶事・本番の茶事・茶会・自主稽古を含みます。

### 変更
- 書き出し形式 `schema_version: 3`(`kind` → `form` / `practice`、名簿、会での役割)。
  schema 1・2 の JSON はそのまま読み込めます。CSV に form / event_kind / practice / session_my_role /
  roster 列を追加。参加者列は引き継ぎ後の値です。
- データベースはマイグレーション 004 で自動更新されます。既存の「稽古」は 点前+稽古、「講習会」は
  講習会+稽古、「本番」は 形式=不明+本番 になります(絞り込み「形式: 不明」で見つけて直せます)。

### 修正
- GitHub Actions の macOS ビルドが署名で失敗していたのを修正(ad-hoc 署名に変更)。

## [0.3.0] - 2026-09-27

**Summary.** Record filters (procedure or whole category, period, place, teacher, people,
utensils, note text), a notes toggle on the list, bigger multi-line notes, an import wizard
that can read a friend's export *as your own diary* with a per-record duplicate check,
editing of built-in procedures (with "reset to pack") and a YAML copy button, four missing
七事式 procedures, and correctly rotated photo thumbnails. Export format is now schema 2;
the database is upgraded automatically on first start.

### 追加
- **記録の絞り込み**: 点前(分類を選ぶと配下の全点前とその呼び名をまとめて)、自分が亭主の
  ものだけ、期間、場所、先生、同席した人(複数指定は AND)、使った道具(同じく AND)、
  メモの言葉。絞り込みは編集画面から戻っても保持されます。
- **メモの表示切り替え**: 一覧に「メモを表示」を追加(設定に保存)。点前で絞り込むと自動でオン。
- **読み込みウィザード**: JSON 読み込み前に全記録を一覧表示し、既存記録と一致しそうなものに
  「重複?」を付けて既定でチェックを外します。取り込む記録を選べます。
- **自分の入れ替え読み込み**: 稽古仲間の書き出しを「自分の日記として」読み込めます。
  ファイル内の人物を自分に指定すると、その人が亭主だった点前は自分の点前、客だった点前は
  自分の役割・席になり、元の記録者は指定した名前の人物として残ります。
- **点前一覧の編集画面**: 内蔵(パック由来)の点前も分類・既定値(炉/風炉・棚など)を編集
  できます。編集した行はパック更新で上書きされず、「パックの値に戻す」で元に戻せます。
- **YAML コピー**: 追加・編集した点前をパック形式でクリップボードにコピー。他流派パックや
  内蔵リストへの提案に使えます。一覧には内蔵リストの流派名を表示します。
- **裏千家パック**: 七事式に 雪月花之式・三友之式・仙遊之式・法磨之式 を追加。
  「御所籠」は「色紙点」の呼び名(別名)として登録。
- **サムネイルを作り直す**(設定): 既存の写真のサムネイルを再生成します。
- 点前を追加するとき、その場で分類を選べます。一覧に分類を表示します。

### 変更
- **点前メモ**は全幅・複数行の入力欄になり、ラベルを「先生からの指摘・気づき」に変更。
- **書き出し形式** `schema_version: 2`。点前・分類・棚の ID が `temae.<流派>.<id>` の形に
  なりました。旧形式(schema 1)の JSON はそのまま読み込めます。
- データベースは初回起動時に自動で更新されます(マイグレーション 003)。更新前に
  設定 → 「バックアップを保存」をお勧めします。

### 修正
- 写真のサムネイルが EXIF の向きを無視して横倒しになることがあった。原本には触れません。

## [0.2.0] - 2026-09-25

**Summary.** Several people can share one computer, each with their own diary. Drop-downs are
sorted by recent use. New statistics by category, teacher, place, host watched and
co-participants. Photos can be dragged onto a record and show as thumbnails in the list.
Your own seat and the orientation are filled in automatically. Utensils get categories,
free notes and pairs (chaire + shifuku).

### 追加
- **使う人(プロファイル)**: 1台のパソコンを複数人で使えます。設定で追加・改名し、
  起動時に選ぶかどうかも設定できます。日記・写真・設定は人ごとに完全に別です。
- **直近重視の並び順**: 点前・場所・人・道具のプルダウンを、最近よく使うものが上に来る順に
  (半減期 1 年の重み付き頻度)。
- **統計**: 分類別の達成バー、先生別・場所別、見た亭主別、同席者別の集計を追加。
- **写真**: 記録へのドラッグ&ドロップ、一覧でのサムネイル表示、キャプション。
- **自分の席の自動入力**: 役割を選ぶと席(正客=1 など)を補い、順勝手を既定にします。
  自分を参加者の一人として扱えるようになりました。
- **道具**: 分類(茶碗・薄器・濃茶器・仕覆・茶杓・水指・水次)、伝来・箱書などの自由メモ、
  組(茶入を選ぶと仕覆も一緒に入る)。
- `scripts/bump-version.sh` ── バージョン番号を一括で更新。

## [0.1.0] - 2026-09-23

**Summary.** First complete version: records with participants, seating, utensils, tsukimono
and photos; Urasenke procedure list with your own aliases; coverage, "not done recently",
timeline and cross-table statistics; JSON/CSV export and JSON re-import; zip backup with
photos and restore; HEIC photos; Japanese/English UI with three term modes; app icon and
release builds for macOS, Windows and Linux.

### 追加
- **記録**: 1日1件のセッション(日付は日・月・年・不明の精度、場所、稽古/講習会/本番、
  オンライン、先生、メモ)と、点前ごとの行(点前、亭主、先生、自分の役割 ── 亭主・正客・客・
  半東・水屋・見学、席順、参加者、道具、付物、メモ、写真)。
- **点前の二層構造**: 主点前 + 修飾(炉/風炉、勝手、部屋、濃茶/薄茶、棚、貴人、付物)。
  「長板濃茶」のような自分の呼び名を登録すると元の点前に展開して集計します。
- **裏千家の点前一覧**を内蔵: 平点前、小習十六ヶ条、炭手前、応用、茶箱、四ヶ伝、奥伝、七事式。
  リスト編集で追加・改名・並べ替え・非表示・削除(記録で使用中なら拒否)。
- **統計**: カバレッジ(点前×呼び名×炉風炉×役割)、久しくやっていない点前(季節で絞り込み)、
  月別の時系列(炉・風炉で色分け)、クロス表(点前×棚、場所×先生など任意の2軸)。
- **書き出し・読み込み**: JSON(完全)、CSV(1行=1点前)、JSON の再読み込み。
- **バックアップ**: 写真込みの zip を保存し、別のパソコンに復元。
- **写真**: ファイルを選んで添付、HEIC は JPEG に変換(macOS)。
- **日本語/英語 UI**。茶道用語は日本語・日本語+ローマ字・ローマ字から選択、英語の説明を
  ホバーで表示。名前は日本語かアルファベットのどちらか一方だけでも登録できます。
- アプリアイコン、macOS(Apple Silicon / Intel)・Windows・Linux 向けの配布ビルド。

[Unreleased]: https://github.com/KenSuzukiRCNP/chanote/compare/v0.9.1...HEAD
[0.9.1]: https://github.com/KenSuzukiRCNP/chanote/releases/tag/v0.9.1
[0.9.0]: https://github.com/KenSuzukiRCNP/chanote/releases/tag/v0.9.0
[0.8.1]: https://github.com/KenSuzukiRCNP/chanote/releases/tag/v0.8.1
[0.8.0]: https://github.com/KenSuzukiRCNP/chanote/releases/tag/v0.8.0
[0.7.0]: https://github.com/KenSuzukiRCNP/chanote/releases/tag/v0.7.0
[0.6.2]: https://github.com/KenSuzukiRCNP/chanote/releases/tag/v0.6.2
[0.6.1]: https://github.com/KenSuzukiRCNP/chanote/releases/tag/v0.6.1
[0.6.0]: https://github.com/KenSuzukiRCNP/chanote/releases/tag/v0.6.0
[0.5.1]: https://github.com/KenSuzukiRCNP/chanote/releases/tag/v0.5.1
[0.5.0]: https://github.com/KenSuzukiRCNP/chanote/releases/tag/v0.5.0
[0.4.0]: https://github.com/KenSuzukiRCNP/chanote/releases/tag/v0.4.0
[0.3.0]: https://github.com/KenSuzukiRCNP/chanote/releases/tag/v0.3.0
[0.2.0]: https://github.com/KenSuzukiRCNP/chanote/releases/tag/v0.2.0
[0.1.0]: https://github.com/KenSuzukiRCNP/chanote/releases/tag/v0.1.0
