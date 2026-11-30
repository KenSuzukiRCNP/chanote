<script lang="ts">
  // Lines of one phase: indentation by depth, tags, hidden sources, expanded references.
  import { t } from "$lib/i18n.svelte";
  import { noteHref } from "$lib/notes/inline";
  import type { ShownItem } from "$lib/notes/refs";
  import Inline from "./Inline.svelte";
  import NoteImage from "./NoteImage.svelte";

  let { items, maxDepth = 99, showSources = false, markUncertain = true }:
    { items: ShownItem[]; maxDepth?: number; showSources?: boolean; markUncertain?: boolean } = $props();
</script>

<ul class="text-sm leading-relaxed">
  {#each items as it, i (i)}
    {#if it.depth <= maxDepth}
      <li
        class="py-0.5 pr-1 flex gap-1 items-baseline"
        class:text-stone-400={!!it.replacedBy}
        class:line-through={!!it.replacedBy}
        class:bg-sky-50={!!it.from && !it.diff && !it.replacedBy}
        class:bg-amber-50={!!it.diff}
        style="padding-left: {0.25 + it.depth * 1.25}rem"
        title={it.from ? t("notes.from", { ref: it.from }) : undefined}
      >
        {#if it.image}
          <NoteImage path={it.image} />
        {:else}
          <span class="text-stone-400 select-none">{it.bullet ? (it.depth ? "◦" : "•") : ""}</span>
          <span class="grow" class:underline={markUncertain && it.uncertain} class:decoration-wavy={markUncertain && it.uncertain} class:decoration-amber-500={markUncertain && it.uncertain}>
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
              <span class="ml-1 text-[11px] text-stone-400">{it.hidden.join(" / ")}</span>
            {/if}
          </span>
        {/if}
      </li>
    {/if}
  {/each}
</ul>
