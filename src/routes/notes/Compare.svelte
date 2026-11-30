<script lang="ts">
  // Two procedure sections side by side, aligned by phase and line.
  import { onMount } from "svelte";
  import { api } from "$lib/api";
  import { t } from "$lib/i18n.svelte";
  import { notes, loadNotes, userDocs, vaultIndex } from "$lib/notes/store.svelte";
  import { variants } from "$lib/notes/parse";
  import { charDiff } from "$lib/notes/align";
  import { compareSections } from "$lib/notes/compare";
  import Inline from "./Inline.svelte";

  let { a = "", b = "" }: { a?: string; b?: string } = $props();

  // "path#section"
  let left = $state("");
  let right = $state("");
  let hideSame = $state(false);
  let split = $state(true);
  let folded = $state<Record<string, boolean>>({});

  onMount(async () => {
    left = a; right = b;
    if (!notes.loaded) await loadNotes();
    hideSame = (await api.settingGet("notes_hide_same")) === "1";
  });

  const procDocs = $derived.by(() => { void notes.version; return userDocs().filter((d) => variants(d).length); });
  const options = $derived(procDocs.flatMap((d) => variants(d).map((s) => ({ key: d.path + "#" + s.heading, label: `${d.title} › ${s.heading}`, folder: d.folder }))));

  function sectionOf(key: string) {
    const i = key.indexOf("#");
    if (i < 0) return null;
    const doc = vaultIndex().docs.find((d) => d.path === key.slice(0, i));
    return doc?.sections.find((s) => s.heading === key.slice(i + 1)) ?? null;
  }
  const result = $derived.by(() => {
    void notes.version;
    const A = sectionOf(left), B = sectionOf(right);
    return A && B ? compareSections(vaultIndex(), A, B, { split }) : null;
  });

  $effect(() => {
    const h = "#/compare/" + encodeURIComponent(left) + (right ? "/" + encodeURIComponent(right) : "");
    if (left && location.hash !== h) history.replaceState(null, "", h);
  });
  function swap() { [left, right] = [right, left]; }
</script>

<div class="flex flex-col gap-3">
  <div class="sticky top-0 z-20 bg-paper pt-1 pb-2 flex flex-col gap-2 border-b border-line">
  <div class="flex items-center gap-2 flex-wrap">
    <a class="btn" href="#/notes">←</a>
    <h1 class="text-lg font-semibold">{t("notes.compare")}</h1>
  </div>
  <div class="grid md:grid-cols-[1fr_auto_1fr] gap-2 items-center">
    <select class="field" bind:value={left}>
      <option value="">{t("notes.pickSection")}</option>
      {#each options as o}<option value={o.key}>{o.folder} / {o.label}</option>{/each}
    </select>
    <button class="btn justify-center" onclick={swap} title={t("notes.swap")}>⇄</button>
    <select class="field" bind:value={right}>
      <option value="">{t("notes.pickSection")}</option>
      {#each options as o}<option value={o.key}>{o.folder} / {o.label}</option>{/each}
    </select>
  </div>
  <div class="flex flex-wrap gap-4 text-sm items-center">
    <label class="flex items-center gap-1"><input type="checkbox" bind:checked={hideSame} onchange={() => api.settingSet("notes_hide_same", hideSame ? "1" : "0")} /> {t("notes.hideSame")}</label>
    <label class="flex items-center gap-1"><input type="checkbox" bind:checked={split} /> {t("notes.splitSentences")}</label>
    {#if result}
      <span class="text-xs text-stone-500">{t("notes.stats", { same: result.stats.same, changed: result.stats.changed, left: result.stats.left, right: result.stats.right })}</span>
      <span class="grow"></span>
      <button class="btn py-0.5 text-xs" onclick={() => { const f: Record<string, boolean> = {}; for (const p of result!.phases) f[p.canon] = true; folded = f; }}>{t("notes.foldAll")}</button>
      <button class="btn py-0.5 text-xs" onclick={() => (folded = {})}>{t("notes.unfoldAll")}</button>
    {/if}
  </div>
  </div>

  {#if result}
    <table class="w-full table-fixed text-sm bg-white border border-line rounded">
      <tbody>
        {#each result.phases as ph (ph.canon)}
          {@const nDiff = ph.rows.filter((r) => r.kind !== "same").length}
          <tr class="bg-matcha/15 cursor-pointer" onclick={() => (folded[ph.canon] = !folded[ph.canon])}>
            <td colspan="2" class="px-2 py-1 font-semibold">
              <span class="text-xs text-stone-500 inline-block w-3">{folded[ph.canon] ? "▸" : "▾"}</span>{ph.canon}
              <span class="font-normal text-xs text-stone-500 ml-2">{ph.labelL || "—"} ｜ {ph.labelR || "—"}</span>
              <span class="font-normal text-xs ml-2 {nDiff ? 'text-amber-700' : 'text-stone-400'}">{t("notes.diffN", { n: nDiff })}</span>
            </td>
          </tr>
          {#each folded[ph.canon] ? [] : ph.rows as r, i (i)}
            {#if !(hideSame && r.kind === "same")}
              {@const L = r.pair.left}
              {@const R = r.pair.right}
              {@const d = r.kind === "changed" && L && R ? charDiff(L.text, R.text) : null}
              <tr class="border-t border-stone-100 align-top" class:text-stone-400={r.kind === "same"}>
                <td class="px-2 py-0.5 border-r-2 border-line {r.kind === 'left' ? 'bg-red-50' : r.kind === 'changed' ? 'bg-amber-50/60' : ''}"
                    style="padding-left: {0.5 + (L?.depth ?? 0)}rem" title={L?.from ? t("notes.from", { ref: L.from }) : undefined}>
                  {#if L}
                    {#if d}{#each d[0] as [s, c]}{#if c}<mark class="bg-amber-200">{s}</mark>{:else}{s}{/if}{/each}{:else}<Inline text={L.text} />{/if}
                    {#each L.tags as tg}<span class="ml-1 text-[10px] rounded px-1 bg-stone-100">#{tg}</span>{/each}
                  {/if}
                </td>
                <td class="px-2 py-0.5 {r.kind === 'right' ? 'bg-sky-50' : r.kind === 'changed' ? 'bg-amber-50/60' : ''}"
                    style="padding-left: {0.5 + (R?.depth ?? 0)}rem" title={R?.from ? t("notes.from", { ref: R.from }) : undefined}>
                  {#if R}
                    {#if d}{#each d[1] as [s, c]}{#if c}<mark class="bg-amber-200">{s}</mark>{:else}{s}{/if}{/each}{:else}<Inline text={R.text} />{/if}
                    {#each R.tags as tg}<span class="ml-1 text-[10px] rounded px-1 bg-stone-100">#{tg}</span>{/each}
                  {/if}
                </td>
              </tr>
            {/if}
          {/each}
        {/each}
      </tbody>
    </table>
    <p class="text-xs text-stone-500">{t("notes.compareHelp")}</p>
  {:else}
    <p class="text-sm text-stone-500">{t("notes.compareEmpty")}</p>
  {/if}
</div>
