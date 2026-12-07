<script lang="ts" module>
  const foldMemory = new Map<string, Record<string, boolean>>();
</script>

<script lang="ts">
  // One note: sections and phases with a detail-level control, reference expansion,
  // sources, uncertain lines, and the practice records of the matching temae.
  import { onMount, tick, untrack } from "svelte";
  import { api } from "$lib/api";
  import { platform } from "$lib/platform.svelte";
  import { t, term } from "$lib/i18n.svelte";
  import { fmtDate } from "$lib/format";
  import { homeFilter, resetHomeFilter } from "$lib/homeFilter.svelte";
  import { notes, loadNotes, vaultIndex, obsidianUrl, temaeForNote } from "$lib/notes/store.svelte";
  import { expandPhase } from "$lib/notes/refs";
  import { noteHref } from "$lib/notes/inline";
  import type { ShownItem } from "$lib/notes/refs";
  import NoteLines from "./NoteLines.svelte";
  import { editNote } from "$lib/notes/store.svelte";
  import { replaceLine, confirmRaw, EditError } from "$lib/notes/edit";

  let { file, anchor = null }: { file: string; anchor?: string | null } = $props();

  let level = $state(99);
  let expand = $state(true);
  let sources = $state(false);
  let uncertain = $state(true);
  let images = $state<"show" | "hide" | "only">("show");
  let toc = $state(true);
  let msg = $state<string | null>(null);
  let scroller = $state<HTMLElement | null>(null);
  /** collapsed sections / phases ("s:<i>" / "p:<i>:<j>"), kept per note for the session */
  let folded = $state<Record<string, boolean>>(untrack(() => foldMemory.get(file) ?? {}));
  $effect(() => { foldMemory.set(file, { ...folded }); });
  function toggle(k: string) { folded[k] = !folded[k]; }
  function foldAll(v: boolean) {
    const f: Record<string, boolean> = {};
    if (v && doc) doc.sections.forEach((s, i) => s.phases.forEach((p, j) => { if (p.heading) f[`p:${i}:${j}`] = true; }));
    folded = f;
  }
  let practice = $state<{ id: string; label: string; n: number; last: string | null }[]>([]);

  onMount(async () => {
    if (!notes.loaded) await loadNotes();
    const lv = await api.settingGet("notes_level"); if (lv) level = Number(lv);
    const ex = await api.settingGet("notes_expand"); if (ex) expand = ex === "1";
    const so = await api.settingGet("notes_sources"); if (so) sources = so === "1";
    const im = await api.settingGet("notes_images"); if (im === "show" || im === "hide" || im === "only") images = im;
    const tc = await api.settingGet("notes_toc"); if (tc) toc = tc === "1";
  });
  const save = (k: string, v: string) => void api.settingSet(k, v);

  const doc = $derived.by(() => { void notes.version; return vaultIndex().byKey.get(file) ?? null; });

  function lines(items: import("$lib/notes/model").NoteItem[]): ShownItem[] {
    return expand ? expandPhase(vaultIndex(), items, 0, doc) : items;
  }

  // practice records of the matching temae
  $effect(() => {
    const d = doc;
    practice = [];
    if (!d) return;
    const ts = temaeForNote(d);
    void (async () => {
      const out: typeof practice = [];
      for (const v of ts) {
        const rows = await api.sessionSearch({ temae: [v.id] }, 500, 0);
        const dates = rows.map((r) => r.date).filter((x): x is string => !!x).sort();
        out.push({ id: v.id, label: term(v), n: rows.length, last: dates.length ? dates[dates.length - 1] : null });
      }
      practice = out;
    })();
  });

  function showRecords(id: string) {
    resetHomeFilter();
    homeFilter.temaeSel = "temae:" + id;
    homeFilter.showNotes = true;
    location.hash = "#/";
  }

  async function openObsidian() {
    const url = doc ? obsidianUrl(doc.path) : null;
    if (!url) return;
    try {
      const { openUrl } = await import("@tauri-apps/plugin-opener");
      await openUrl(url);
    } catch { location.href = url; }
  }

  async function confirmItem(it: ShownItem) {
    if (!doc) return;
    msg = null;
    try { await editNote(doc.path, (txt) => replaceLine(txt, it.line, it.raw, confirmRaw(it.raw))); }
    catch (e) { msg = e instanceof EditError ? t("notes.edit.stale") : String(e); }
  }
  async function editItem(it: ShownItem, body: string) {
    if (!doc) return;
    msg = null;
    const prefix = it.raw.match(/^\s*(?:[-*+]|\d+\.)\s+/)?.[0] ?? it.raw.match(/^\s*/)![0];
    try { await editNote(doc.path, (txt) => replaceLine(txt, it.line, it.raw, prefix + body)); }
    catch (e) { msg = e instanceof EditError ? t("notes.edit.stale") : String(e); }
  }
  function jump(id: string, smooth = true) {
    const el = document.getElementById(id);
    if (!el || !scroller) return;
    const top = el.getBoundingClientRect().top - scroller.getBoundingClientRect().top + scroller.scrollTop - 4;
    scroller.scrollTo({ top, behavior: smooth ? "smooth" : "auto" });
  }

  // scroll to "#section" / "#section#phase" anchors from links
  $effect(() => {
    void doc; const a = anchor;
    if (!a) return;
    void tick().then(() => jump("h-" + a.split("#").pop(), false));
  });
  const bases = $derived(Array.isArray(doc?.fm.bases) ? (doc!.fm.bases as unknown[]).map(String) : []);
</script>

{#if !doc}
  <div class="text-stone-500 text-sm">{notes.loading ? t("common.loading") : t("notes.notFound", { name: file })}</div>
  <a class="btn mt-2" href="#/notes">{t("notes.back")}</a>
{:else}
  <div class="h-full flex flex-col gap-2 min-h-0">
    <!-- fixed top: title + controls -->
    <div class="shrink-0 flex flex-col gap-2 border-b border-line pb-2">
      <div class="flex items-start gap-2 flex-wrap">
        <a class="btn" href="#/notes">←</a>
        <button class="btn" class:bg-stone-200={toc} onclick={() => { toc = !toc; save("notes_toc", toc ? "1" : "0"); }} title={t("notes.toc")}>☰</button>
        <div class="grow min-w-0">
          <h1 class="text-lg font-semibold truncate">{doc.title}</h1>
          <div class="text-xs text-stone-500 flex flex-wrap gap-2">
            <span>{doc.folder}</span>
            {#if doc.fm.lineage}<span>{doc.fm.lineage}</span>{/if}
            {#if doc.fm.status}<span class="rounded px-1 bg-stone-100">{doc.fm.status}</span>{/if}
            {#each bases as b}<a class="text-matcha-deep" href={noteHref(b)}>{t("notes.base")}: {b}</a>{/each}
            {#if doc.counts.guess}<span class="text-violet-700">#推測 {doc.counts.guess}</span>{/if}
            {#if doc.counts.check}<span class="text-amber-700">#要確認 {doc.counts.check}</span>{/if}
            {#each practice as p}
              <span>· {p.label}: {t("notes.practiceN", { n: p.n })}{#if p.last} {t("notes.lastPractice")} {fmtDate(p.last, "day")}{/if}
                {#if p.n}<button class="text-matcha-deep underline" onclick={() => showRecords(p.id)}>{t("notes.showRecords")}</button>{/if}</span>
            {/each}
          </div>
        </div>
        {#if !platform.mobile}<a class="btn" href={"#/edit-note/" + encodeURIComponent(doc.path.replace(/\.md$/, ""))}>{t("notes.edit.open")}</a>{/if}
        <button class="btn" onclick={openObsidian}>{t("notes.openObsidian")}</button>
      </div>
      <div class="flex flex-wrap gap-3 items-center text-sm">
        <label class="flex items-center gap-1">{t("notes.level")}
          <select class="field w-auto py-0.5" bind:value={level} onchange={() => save("notes_level", String(level))}>
            <option value={0}>{t("notes.level.summary")}</option>
            <option value={1}>{t("notes.level.normal")}</option>
            <option value={99}>{t("notes.level.all")}</option>
          </select>
        </label>
        <label class="flex items-center gap-1">{t("notes.images")}
          <select class="field w-auto py-0.5" bind:value={images} onchange={() => save("notes_images", images)}>
            <option value="show">{t("notes.images.show")}</option>
            <option value="hide">{t("notes.images.hide")}</option>
            <option value="only">{t("notes.images.only")}</option>
          </select>
        </label>
        <label class="flex items-center gap-1"><input type="checkbox" bind:checked={expand} onchange={() => save("notes_expand", expand ? "1" : "0")} /> {t("notes.expandRefs")}</label>
        <label class="flex items-center gap-1"><input type="checkbox" bind:checked={sources} onchange={() => save("notes_sources", sources ? "1" : "0")} /> {t("notes.showSources")}</label>
        <label class="flex items-center gap-1"><input type="checkbox" bind:checked={uncertain} /> {t("notes.markUncertain")}</label>
        <span class="grow"></span>
        <button class="btn py-0.5 text-xs" onclick={() => foldAll(true)}>{t("notes.foldAll")}</button>
        <button class="btn py-0.5 text-xs" onclick={() => foldAll(false)}>{t("notes.unfoldAll")}</button>
      </div>
      {#if msg}<div class="text-sm text-red-700">{msg}</div>{/if}
    </div>

    <div class="grow min-h-0 flex gap-3">
      {#if toc}
        <!-- outline -->
        <nav class="hidden md:block w-56 shrink-0 overflow-auto text-sm pr-1">
          {#each doc.sections as s, si (si)}
            {#if s.heading}
              <button class="block w-full text-left font-semibold text-matcha-deep hover:underline mt-2 truncate" onclick={() => jump("h-" + s.heading)}>{s.heading}</button>
            {/if}
            {#each s.phases as p}
              {#if p.heading}
                <button class="block w-full text-left pl-3 text-stone-600 hover:text-ink truncate" onclick={() => jump("h-" + p.heading)}>
                  {p.heading}{#if p.items.some((x) => x.uncertain)}<span class="text-amber-600"> ?</span>{/if}
                </button>
              {/if}
            {/each}
          {/each}
        </nav>
      {/if}

      <div class="grow min-w-0 overflow-auto flex flex-col gap-3 pr-1" bind:this={scroller}>
        {#each doc.sections as s, si (si)}
          <section class="card p-3" id={s.heading ? "h-" + s.heading : undefined}>
            {#if s.heading}
              <div class="flex items-center gap-2 mb-1">
                <button class="font-semibold text-matcha-deep text-left flex items-center gap-1" onclick={() => toggle("s:" + si)}>
                  <span class="text-xs text-stone-400 w-3">{folded["s:" + si] ? "▸" : "▾"}</span>{s.heading}
                </button>
                {#if s.variant}
                  <a class="text-xs text-stone-500 hover:text-ink" href={"#/compare/" + encodeURIComponent(doc.path + "#" + s.heading)}>{t("notes.compareThis")}</a>
                {/if}
              </div>
            {/if}
            {#if !folded["s:" + si]}
              {#each s.phases as p, pi (pi)}
                {@const shown = lines(p.items)}
                {#if !(images === "only" && !shown.some((x) => x.image))}
                  {#if p.heading}
                    <h3 class="text-sm font-semibold text-stone-600 mt-2" id={"h-" + p.heading}>
                      <button class="flex items-center gap-1 text-left" onclick={() => toggle(`p:${si}:${pi}`)}>
                        <span class="text-xs text-stone-400 w-3">{folded[`p:${si}:${pi}`] ? "▸" : "▾"}</span>{p.heading}
                        {#if folded[`p:${si}:${pi}`]}<span class="text-xs font-normal text-stone-400">（{shown.filter((x) => !x.replacedBy).length}）</span>{/if}
                      </button>
                    </h3>
                  {/if}
                  {#if !folded[`p:${si}:${pi}`]}
                    <NoteLines items={shown} maxDepth={level} showSources={sources} markUncertain={uncertain} {images}
                      editable={!platform.mobile} onconfirm={platform.mobile ? undefined : confirmItem} onedit={platform.mobile ? undefined : editItem} />
                  {/if}
                {/if}
              {/each}
            {/if}
          </section>
        {/each}
      </div>
    </div>
  </div>
{/if}
