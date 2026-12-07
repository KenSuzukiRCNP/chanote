<script lang="ts">
  // 手順ノート: list of notes in the vault — in the order of the textbooks (every textbook
  // procedure is listed; those without a note are placeholders that start one) or by folder.
  import { onMount } from "svelte";
  import { t } from "$lib/i18n.svelte";
  import { notes, loadNotes, userDocs, vaultIndex } from "$lib/notes/store.svelte";
  import { variants } from "$lib/notes/parse";
  import { vocab } from "$lib/vocab.svelte";
  import { platform } from "$lib/platform.svelte";
  import { buildListing, curriculumOf, presetFor, nameKey, type NewNotePreset, type CurItem, type CurGroup } from "$lib/notes/curriculum";
  import type { NoteDoc } from "$lib/notes/model";
  import VaultSetup from "./VaultSetup.svelte";
  import NewNote from "./NewNote.svelte";

  let creating = $state(false);
  let preset = $state<NewNotePreset | null>(null);
  let presetKey = $state(0);

  const VIEW_KEY = "chanote.notes.view";
  let view = $state<"book" | "folder">((() => { try { return localStorage.getItem(VIEW_KEY) === "folder" ? "folder" : "book"; } catch { return "book"; } })());
  function setView(v: "book" | "folder") { view = v; try { localStorage.setItem(VIEW_KEY, v); } catch { /* ignore */ } }

  function startFor(it: CurItem, g: CurGroup) {
    preset = presetFor(it, g);
    presetKey++;
    creating = true;
    window.scrollTo({ top: 0, behavior: "smooth" });
  }
  function startBlank() { preset = null; presetKey++; creating = !creating; }

  let q = $state("");
  let only = $state<"" | "guess" | "check" | "question" | "procedure">("");
  onMount(() => { void loadNotes(); });

  const FOLDER_ORDER = ["基準", "点前", "割稽古", "七事式", "茶事", "資料"];
  function keep(d: NoteDoc): boolean {
    const needle = q.trim();
    if (needle && ![d.title, d.name, d.path, ...d.aliases].some((x) => x.includes(needle))) return false;
    if (only === "guess") return d.counts.guess > 0;
    if (only === "check") return d.counts.check > 0;
    if (only === "question") return d.counts.question > 0;
    if (only === "procedure") return variants(d).length > 0;
    return true;
  }
  const filtering = $derived(q.trim() !== "" || only !== "");
  const groups = $derived.by(() => {
    void notes.version;
    const docs = userDocs().filter(keep);
    const m = new Map<string, typeof docs>();
    for (const d of docs) { const k = d.folder || "—"; if (!m.has(k)) m.set(k, []); m.get(k)!.push(d); }
    return [...m.entries()].sort((a, b) => {
      const ia = FOLDER_ORDER.indexOf(a[0]), ib = FOLDER_ORDER.indexOf(b[0]);
      return (ia < 0 ? 99 : ia) - (ib < 0 ? 99 : ib) || a[0].localeCompare(b[0]);
    });
  });

  const curriculum = $derived(curriculumOf(vocab.byKind["school"] ?? []));
  /** Textbook order; while searching/filtering, only matching notes (and, for a name search, matching placeholders). */
  const listing = $derived.by(() => {
    void notes.version;
    const needle = q.trim();
    return buildListing(curriculum, userDocs()).map((l) => {
      const gs = l.groups.map((g) => ({
        ...g,
        extra: g.extra.filter(keep),
        items: g.items
          .map((it) => ({ ...it, notes: it.notes.filter(keep) }))
          .filter((it) => !filtering || it.notes.length > 0 || (only === "" && needle !== "" && it.item.ja.includes(needle))),
      })).filter((g) => g.items.length || g.extra.length);
      const all = buildCount(l.groups);
      return { ...l, groups: gs, have: all.have, total: all.total };
    }).filter((l) => l.groups.length);
  });
  function buildCount(gs: { items: { notes: NoteDoc[] }[] }[]) {
    let have = 0, total = 0;
    for (const g of gs) for (const it of g.items) { total++; if (it.notes.length) have++; }
    return { have, total };
  }
  const sameName = (it: CurItem, d: NoteDoc) => nameKey(d.title) === nameKey(it.ja);
  const groupTitle = (g: CurGroup) => (g.vol ? `${g.vol}　${g.ja}` : g.ja);
  const books = $derived.by(() => { void notes.version; return vaultIndex().docs.filter((d) => d.path.startsWith("_教則本/")).sort((a, b) => (a.name === "README" ? -1 : b.name === "README" ? 1 : a.path.localeCompare(b.path))); });
  const proposals = $derived.by(() => { void notes.version; return vaultIndex().docs.filter((d) => d.path.startsWith("_提案/")); });
  const openProposals = $derived(proposals.filter((p) => !["処理済み", "却下"].includes(String(p.fm.status ?? ""))).length);
</script>

<div class="max-w-4xl flex flex-col gap-3">
  <div class="flex items-center gap-2 flex-wrap">
    <h1 class="text-lg font-semibold">{t("notes.title")}</h1>
    <span class="grow"></span>
    {#if notes.path}
      {#if !platform.mobile}<button class="btn" onclick={startBlank}>{t("notes.new.button")}</button>{/if}
      <a class="btn" href="#/compare">{t("notes.compare")}</a>
      {#if books.length}<a class="btn" href={"#/note/" + encodeURIComponent(books[0].path.replace(/\.md$/, ""))}>{t("notes.books")}</a>{/if}
      {#if !platform.mobile}<a class="btn" href="#/proposals">{t("notes.proposals")}{#if openProposals}<span class="ml-1 rounded-full bg-amber-500 text-white text-[11px] px-1.5">{openProposals}</span>{/if}</a>{/if}
      <button class="btn" onclick={() => loadNotes(true)} disabled={notes.loading}>{notes.loading ? t("common.loading") : t("notes.reload")}</button>
    {/if}
  </div>

  {#if notes.error}<div class="card border-red-300 text-red-700 text-sm">{notes.error}</div>{/if}
  {#if notes.pending > 0}<div class="text-xs text-stone-500">{t("notes.downloading", { n: notes.pending })}</div>{/if}

  {#if creating && notes.path}
    {#key presetKey}<NewNote {preset} onclose={() => { creating = false; preset = null; }} />{/key}
  {/if}

  {#if !notes.path}
    <div class="card"><p class="text-sm mb-3">{t("notes.intro")}</p><VaultSetup /></div>
  {:else}
    <div class="flex flex-wrap gap-2 items-center">
      <input class="field max-w-xs" placeholder={t("notes.search")} bind:value={q} />
      <select class="field w-auto" bind:value={only}>
        <option value="">{t("notes.filter.all")}</option>
        <option value="procedure">{t("notes.filter.procedure")}</option>
        <option value="guess">{t("notes.filter.guess")}</option>
        <option value="check">{t("notes.filter.check")}</option>
        <option value="question">{t("notes.filter.question")}</option>
      </select>
      <span class="text-xs text-stone-500">{t("notes.countN", { n: userDocs().length })}</span>
      <span class="grow"></span>
      {#if curriculum.length}
        <span class="inline-flex rounded-md border border-line overflow-hidden text-xs">
          <button class="px-2 py-1 {view === 'book' ? 'bg-matcha text-white' : ''}" onclick={() => setView("book")}>{t("notes.view.book")}</button>
          <button class="px-2 py-1 {view === 'folder' ? 'bg-matcha text-white' : ''}" onclick={() => setView("folder")}>{t("notes.view.folder")}</button>
        </span>
      {/if}
    </div>
    {#if view === "book" && curriculum.length}
      {#each listing as l (l.bucket)}
        <section class="card p-3">
          <h2 class="text-sm font-semibold text-stone-600 mb-1">
            {t("notes.bucket." + l.bucket)}
            {#if l.total}<span class="text-stone-400 font-normal">{t("notes.haveOf", { have: l.have, total: l.total })}</span>{/if}
          </h2>
          {#each l.groups as g, gi (gi)}
            {#if g.group && (l.bucket === "kyosoku" || l.bucket === "shichijishiki")}
              <h3 class="text-xs text-stone-500 mt-2 mb-0.5">{groupTitle(g.group)}</h3>
            {:else if !g.group && l.bucket !== "chaji" && l.bucket !== "warigeiko" && l.bucket !== "other"}
              <h3 class="text-xs text-stone-500 mt-2 mb-0.5">{t("notes.notInBook")}</h3>
            {/if}
            <ul class="grid md:grid-cols-2 gap-x-4">
              {#each g.items as it, ii (ii)}
                <li class="py-0.5 flex items-baseline gap-2 flex-wrap">
                  {#if it.notes.length}
                    {#each it.notes as d (d.path)}
                      <a class="hover:underline" href={"#/note/" + encodeURIComponent(d.path.replace(/\.md$/, ""))}>{d.title}</a>
                      {#if !sameName(it.item, d)}<span class="text-[11px] text-stone-400">（{it.item.ja}）</span>{/if}
                      {@render badges(d)}
                    {/each}
                  {:else}
                    {#if platform.mobile}
                      <span class="text-stone-400 border border-dashed border-stone-300 rounded px-1.5">{it.item.ja}</span>
                    {:else}
                      <button class="text-stone-400 hover:text-matcha border border-dashed border-stone-300 hover:border-matcha rounded px-1.5 text-left" title={t("notes.placeholderHelp")} onclick={() => startFor(it.item, it.group)}>＋ {it.item.ja}</button>
                    {/if}
                  {/if}
                </li>
              {/each}
              {#each g.extra as d (d.path)}
                <li class="py-0.5 flex items-baseline gap-2">
                  <a class="hover:underline" href={"#/note/" + encodeURIComponent(d.path.replace(/\.md$/, ""))}>{d.title}</a>
                  {#if g.group}<span class="text-[11px] text-stone-400" title={t("notes.byLineageHelp")}>{t("notes.byLineage")}</span>{/if}
                  {@render badges(d)}
                </li>
              {/each}
            </ul>
          {/each}
        </section>
      {/each}
      <p class="text-xs text-stone-400">{t("notes.bookHelp")}</p>
    {:else}
    {#each groups as [folder, docs] (folder)}
      <section class="card p-3">
        <h2 class="text-sm font-semibold text-stone-600 mb-1">{folder} <span class="text-stone-400 font-normal">{docs.length}</span></h2>
        <ul class="grid md:grid-cols-2 gap-x-4">
          {#each docs as d (d.path)}
            <li class="py-0.5 flex items-baseline gap-2">
              <a class="hover:underline" href={"#/note/" + encodeURIComponent(d.path.replace(/\.md$/, ""))}>{d.title}</a>
              {#if d.fm.status}<span class="text-[11px] text-stone-400">{d.fm.status}</span>{/if}
              <span class="grow"></span>
              {@render badges(d)}
            </li>
          {/each}
        </ul>
      </section>
    {/each}
    {/if}
  {/if}
</div>

{#snippet badges(d: NoteDoc)}
  {#if d.counts.guess}<span class="text-[11px] rounded px-1 bg-violet-100 text-violet-700" title={t("notes.filter.guess")}>推{d.counts.guess}</span>{/if}
  {#if d.counts.check}<span class="text-[11px] rounded px-1 bg-amber-100 text-amber-800" title={t("notes.filter.check")}>確{d.counts.check}</span>{/if}
  {#if d.counts.question}<span class="text-[11px] rounded px-1 bg-stone-100 text-stone-600" title={t("notes.filter.question")}>？{d.counts.question}</span>{/if}
{/snippet}
