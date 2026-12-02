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
  import { editNote } from "$lib/notes/store.svelte";
  import { EditError } from "$lib/notes/edit";
  import { planCopy, applyCopy, canAdopt, applyAdopt, type Side } from "$lib/notes/transfer";
  import type { ComparePhase } from "$lib/notes/compare";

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

  let msg = $state<string | null>(null);
  let editing = $state(true);
  const pathOf = (key: string) => key.slice(0, key.indexOf("#"));
  async function act(ph: ComparePhase, i: number, from: Side, kind: "copy" | "adopt") {
    msg = null;
    const target = pathOf(from === "L" ? right : left);
    try {
      await editNote(target, (txt) => (kind === "copy" ? applyCopy(txt, ph, i, from) : applyAdopt(txt, ph, i, from)));
    } catch (e) {
      msg = e instanceof EditError ? t("notes.edit.stale") : String(e);
    }
  }
</script>

<div class="h-full flex flex-col gap-2 min-h-0">
  <div class="shrink-0 flex flex-col gap-2 border-b border-line pb-2">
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
    <label class="flex items-center gap-1" title={t("notes.edit.compareHelp")}><input type="checkbox" bind:checked={editing} /> {t("notes.edit.compareMode")}</label>
    {#if result}
      <span class="text-xs text-stone-500">{t("notes.stats", { same: result.stats.same, changed: result.stats.changed, left: result.stats.left, right: result.stats.right })}</span>
      <span class="grow"></span>
      <button class="btn py-0.5 text-xs" onclick={() => { const f: Record<string, boolean> = {}; for (const p of result!.phases) f[p.canon] = true; folded = f; }}>{t("notes.foldAll")}</button>
      <button class="btn py-0.5 text-xs" onclick={() => (folded = {})}>{t("notes.unfoldAll")}</button>
    {/if}
  </div>
  </div>

  {#if msg}<div class="shrink-0 text-sm text-red-700">{msg}</div>{/if}
  {#if result}
    <div class="grow min-h-0 overflow-auto">
    <table class="w-full table-fixed text-sm bg-white border border-line rounded">
      <tbody>
        {#each result.phases as ph (ph.canon)}
          {@const nDiff = ph.rows.filter((r) => r.kind !== "same").length}
          <tr class="bg-matcha/15 cursor-pointer" onclick={() => (folded[ph.canon] = !folded[ph.canon])}>
            <td colspan="3" class="px-2 py-1 font-semibold">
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
                <td class="w-14 px-0.5 py-0.5 text-center whitespace-nowrap">
                  {#if editing && r.kind !== "same"}
                    {#if (r.kind === "left" && planCopy(ph, i, "L")) || canAdopt(ph, i, "L")}
                      <button class="text-[11px] rounded px-1 border border-line hover:bg-matcha hover:text-white" title={r.kind === "left" ? t("notes.edit.copyRight") : t("notes.edit.adoptLeft")} onclick={() => act(ph, i, "L", r.kind === "left" ? "copy" : "adopt")}>→</button>
                    {/if}
                    {#if (r.kind === "right" && planCopy(ph, i, "R")) || canAdopt(ph, i, "R")}
                      <button class="text-[11px] rounded px-1 border border-line hover:bg-matcha hover:text-white" title={r.kind === "right" ? t("notes.edit.copyLeft") : t("notes.edit.adoptRight")} onclick={() => act(ph, i, "R", r.kind === "right" ? "copy" : "adopt")}>←</button>
                    {/if}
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
    <p class="text-xs text-stone-500 mt-2">{t("notes.compareHelp")}</p>
    </div>
  {:else}
    <p class="text-sm text-stone-500">{t("notes.compareEmpty")}</p>
  {/if}
</div>
