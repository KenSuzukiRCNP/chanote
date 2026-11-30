<script lang="ts">
  import { api } from "$lib/api";
  let { path }: { path: string } = $props();
  let url = $state<string | null>(null);
  let failed = $state(false);
  $effect(() => {
    url = null; failed = false;
    api.notesAsset(path).then((u) => (url = u || null), () => (failed = true));
  });
</script>

{#if url}
  <img src={url} alt={path} class="max-w-full md:max-w-md rounded border border-line my-1" loading="lazy" />
{:else if failed}
  <span class="text-xs text-stone-400">[{path}]</span>
{/if}
