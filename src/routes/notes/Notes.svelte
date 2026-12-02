<script lang="ts">
  // 手順ノート: list of notes in the vault, grouped by folder, with search and filters.
  import { onMount } from "svelte";
  import { t } from "$lib/i18n.svelte";
  import { notes, loadNotes, userDocs, vaultIndex } from "$lib/notes/store.svelte";
  import { variants } from "$lib/notes/parse";
  import VaultSetup from "./VaultSetup.svelte";
  import NewNote from "./NewNote.svelte";

  let creating = $state(false);

  let q = $state("");
  let only = $state<"" | "guess" | "check" | "question" | "procedure">("");
  onMount(() => { void loadNotes(); });

  const FOLDER_ORDER = ["基準", "点前", "割稽古", "七事式", "茶事", "資料"];
  const groups = $derived.by(() => {
    void notes.version;
    const needle = q.trim();
    const docs = userDocs().filter((d) => {
      if (needle && ![d.title, d.name, d.path, ...d.aliases].some((x) => x.includes(needle))) return false;
      if (only === "guess") return d.counts.guess > 0;
      if (only === "check") return d.counts.check > 0;
      if (only === "question") return d.counts.question > 0;
      if (only === "procedure") return variants(d).length > 0;
      return true;
    });
    const m = new Map<string, typeof docs>();
    for (const d of docs) { const k = d.folder || "—"; if (!m.has(k)) m.set(k, []); m.get(k)!.push(d); }
    return [...m.entries()].sort((a, b) => {
      const ia = FOLDER_ORDER.indexOf(a[0]), ib = FOLDER_ORDER.indexOf(b[0]);
      return (ia < 0 ? 99 : ia) - (ib < 0 ? 99 : ib) || a[0].localeCompare(b[0]);
    });
  });
  const books = $derived.by(() => { void notes.version; return vaultIndex().docs.filter((d) => d.path.startsWith("_教則本/")).sort((a, b) => (a.name === "README" ? -1 : b.name === "README" ? 1 : a.path.localeCompare(b.path))); });
  const proposals = $derived.by(() => { void notes.version; return vaultIndex().docs.filter((d) => d.path.startsWith("_提案/")); });
  const openProposals = $derived(proposals.filter((p) => !["処理済み", "却下"].includes(String(p.fm.status ?? ""))).length);
</script>

<div class="max-w-4xl flex flex-col gap-3">
  <div class="flex items-center gap-2 flex-wrap">
    <h1 class="text-lg font-semibold">{t("notes.title")}</h1>
    <span class="grow"></span>
    {#if notes.path}
      <button class="btn" onclick={() => (creating = !creating)}>{t("notes.new.button")}</button>
      <a class="btn" href="#/compare">{t("notes.compare")}</a>
      {#if books.length}<a class="btn" href={"#/note/" + encodeURIComponent(books[0].path.replace(/\.md$/, ""))}>{t("notes.books")}</a>{/if}
      <a class="btn" href="#/proposals">{t("notes.proposals")}{#if openProposals}<span class="ml-1 rounded-full bg-amber-500 text-white text-[11px] px-1.5">{openProposals}</span>{/if}</a>
      <button class="btn" onclick={() => loadNotes(true)} disabled={notes.loading}>{notes.loading ? t("common.loading") : t("notes.reload")}</button>
    {/if}
  </div>

  {#if notes.error}<div class="card border-red-300 text-red-700 text-sm">{notes.error}</div>{/if}

  {#if creating && notes.path}<NewNote onclose={() => (creating = false)} />{/if}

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
    </div>
    {#each groups as [folder, docs] (folder)}
      <section class="card p-3">
        <h2 class="text-sm font-semibold text-stone-600 mb-1">{folder} <span class="text-stone-400 font-normal">{docs.length}</span></h2>
        <ul class="grid md:grid-cols-2 gap-x-4">
          {#each docs as d (d.path)}
            <li class="py-0.5 flex items-baseline gap-2">
              <a class="hover:underline" href={"#/note/" + encodeURIComponent(d.path.replace(/\.md$/, ""))}>{d.title}</a>
              {#if d.fm.status}<span class="text-[11px] text-stone-400">{d.fm.status}</span>{/if}
              <span class="grow"></span>
              {#if d.counts.guess}<span class="text-[11px] rounded px-1 bg-violet-100 text-violet-700" title={t("notes.filter.guess")}>推{d.counts.guess}</span>{/if}
              {#if d.counts.check}<span class="text-[11px] rounded px-1 bg-amber-100 text-amber-800" title={t("notes.filter.check")}>確{d.counts.check}</span>{/if}
              {#if d.counts.question}<span class="text-[11px] rounded px-1 bg-stone-100 text-stone-600" title={t("notes.filter.question")}>？{d.counts.question}</span>{/if}
            </li>
          {/each}
        </ul>
      </section>
    {/each}
  {/if}
</div>
