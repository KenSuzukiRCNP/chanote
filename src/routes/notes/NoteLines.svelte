<script lang="ts">
  // Lines of one phase: indentation by depth, tags, hidden sources, expanded references,
  // and (when `editable`) one-click confirm and inline editing of the note's own lines.
  import { t } from "$lib/i18n.svelte";
  import { noteHref } from "$lib/notes/inline";
  import type { ShownItem } from "$lib/notes/refs";
  import Inline from "./Inline.svelte";
  import NoteImage from "./NoteImage.svelte";
  import { parseCites, bookDoc, headingForPage } from "$lib/notes/cite";
  import { vaultIndex } from "$lib/notes/store.svelte";

  let { items, maxDepth = 99, showSources = false, markUncertain = true, images = "show", editable = false, onconfirm, onedit }:
    { items: ShownItem[]; maxDepth?: number; showSources?: boolean; markUncertain?: boolean;
      images?: "show" | "hide" | "only"; editable?: boolean;
      onconfirm?: (it: ShownItem) => void; onedit?: (it: ShownItem, newBody: string) => void } = $props();

  let editing = $state<number | null>(null);
  let draft = $state("");

  function citeHref(h: string): string | null {
    const c = parseCites(h);
    if (!c) return null;
    const d = bookDoc(vaultIndex().docs, c.book);
    if (!d) return null;
    const head = headingForPage(d, c.pages[0]);
    return "#/note/" + encodeURIComponent(d.path.replace(/\.md$/, "")) + (head ? "/" + encodeURIComponent(head) : "");
  }
  const own = (it: ShownItem) => editable && !it.from && !it.replacedBy && !it.broken;
  function startEdit(i: number, it: ShownItem) {
    editing = i;
    draft = it.raw.replace(/^\s*(?:[-*+]|\d+\.)\s+/, "").replace(/^\s+/, "");
  }
  function commit(it: ShownItem) {
    const d = draft.trim();
    editing = null;
    if (d && onedit) onedit(it, d);
  }
  const visible = (it: ShownItem) =>
    it.depth <= maxDepth && (images === "only" ? !!it.image : images === "hide" ? !it.image : true);
</script>

<ul class="text-sm leading-relaxed">
  {#each items as it, i (i)}
    {#if visible(it)}
      <li
        class="group py-0.5 pr-1 flex gap-1 items-baseline rounded"
        class:text-stone-400={!!it.replacedBy}
        class:line-through={!!it.replacedBy}
        class:bg-sky-50={!!it.from && !it.diff && !it.replacedBy}
        class:bg-amber-50={!!it.diff}
        style="padding-left: 0.25rem"
        title={it.from ? t("notes.from", { ref: it.from }) : undefined}
      >
        <!-- one guide per level: a vertical line shows which line a detail belongs to -->
        {#if images !== "only"}
          {#each Array(it.depth) as _, d}<span class="shrink-0 self-stretch w-6 border-l-2 {d === 0 ? 'border-stone-300' : 'border-stone-200'} ml-1"></span>{/each}
        {/if}
        {#if it.image}
          <NoteImage path={it.image} />
        {:else if editing === i}
          <textarea class="field grow font-mono text-xs" rows="2" bind:value={draft}
            onkeydown={(e) => { if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); commit(it); } if (e.key === "Escape") editing = null; }}></textarea>
          <button class="btn py-0.5 text-xs" onclick={() => commit(it)}>{t("common.save")}</button>
          <button class="btn py-0.5 text-xs" onclick={() => (editing = null)}>{t("common.cancel")}</button>
        {:else}
          <span class="select-none shrink-0 w-3 text-center {it.depth === 0 ? 'text-matcha-deep' : 'text-stone-400'}">{it.bullet ? (it.depth === 0 ? "●" : it.depth === 1 ? "○" : "▪") : ""}</span>
          <span class="grow {it.depth === 0 ? 'text-ink' : it.depth === 1 ? 'text-[13px] text-stone-700' : 'text-[13px] text-stone-500'}" class:underline={markUncertain && it.uncertain} class:decoration-wavy={markUncertain && it.uncertain} class:decoration-amber-500={markUncertain && it.uncertain}>
            {#if it.ref}
              {#if it.broken}<span class="text-red-600">⚠ {t("notes.brokenRef")}</span>{/if}
              <a class="text-matcha-deep" href={noteHref(it.ref.target)}>→ {it.ref.target.split("#").filter(Boolean).join(" › ")}</a>
              {it.text.replace(/^→\s*\[\[[^\]]+\]\]/, "")}
            {:else}
              <Inline text={it.text} />
            {/if}
            {#each it.tags as tg}
              <span class="ml-1 text-[11px] rounded px-1 align-middle {tg === '推測' ? 'bg-violet-100 text-violet-700' : tg === '要確認' ? 'bg-amber-100 text-amber-800' : 'bg-stone-100 text-stone-600'}">#{tg}</span>
            {/each}
            {#if showSources && it.hidden.length}
              <span class="ml-1 text-[11px] text-stone-400">
                {#each it.hidden as h, hi}{#if hi} / {/if}{#if citeHref(h)}<a class="underline decoration-dotted hover:text-matcha-deep" href={citeHref(h)} title={t("notes.openCite")}>{h}</a>{:else}{h}{/if}{/each}
              </span>
            {/if}
          </span>
          {#if own(it)}
            <span class="shrink-0 flex gap-1 opacity-0 group-hover:opacity-100 transition">
              {#if it.uncertain && onconfirm}
                <button class="text-[11px] rounded px-1 border border-green-600 text-green-700 hover:bg-green-50" title={t("notes.edit.confirmHelp")} onclick={() => onconfirm?.(it)}>✓ {t("notes.edit.confirm")}</button>
              {/if}
              {#if onedit}
                <button class="text-[11px] rounded px-1 border border-line text-stone-500 hover:bg-stone-50" title={t("notes.edit.line")} onclick={() => startEdit(i, it)}>✎</button>
              {/if}
            </span>
          {/if}
        {/if}
      </li>
    {/if}
  {/each}
</ul>
