<script lang="ts">
  // One line of note text with [[links]], **bold** and ==highlights==.
  import { inlineSegments, noteHref } from "$lib/notes/inline";
  let { text }: { text: string } = $props();
  const segs = $derived(inlineSegments(text));
</script>

{#each segs as s}{#if s.k === "link"}<a class="text-matcha-deep underline decoration-dotted" href={noteHref(s.target)}>{s.v}</a>{:else if s.k === "bold"}<b>{s.v}</b>{:else if s.k === "mark"}<mark class="bg-amber-100">{s.v}</mark>{:else}{s.v}{/if}{/each}
