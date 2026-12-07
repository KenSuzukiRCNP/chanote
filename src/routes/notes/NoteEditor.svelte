<script lang="ts">
  // Markdown editor for one note, with a live preview. Saves through the backend
  // (old version kept in _履歴/, refuses if the file changed in Obsidian meanwhile).
  import { onMount } from "svelte";
  import { api } from "$lib/api";
  import { t } from "$lib/i18n.svelte";
  import { notes, loadNotes, vaultIndex, writeNote, stampNow } from "$lib/notes/store.svelte";
  import { parseNote } from "$lib/notes/parse";
  import { expandPhase } from "$lib/notes/refs";
  import NoteLines from "./NoteLines.svelte";

  let { file }: { file: string } = $props();

  let path = $state("");
  let text = $state("");
  let saved = $state("");
  let mtime = $state<number | null>(null);
  let msg = $state<string | null>(null);
  let busy = $state(false);
  let preview = $state(true);
  let ta = $state<HTMLTextAreaElement | null>(null);

  onMount(async () => {
    if (!notes.loaded) await loadNotes();
    const d = vaultIndex().byKey.get(file);
    path = d?.path ?? (file.endsWith(".md") ? file : file + ".md");
    await reload();
  });
  async function reload() {
    try {
      const r = await api.notesRead(path);
      text = saved = r.text; mtime = r.mtime; msg = null;
    } catch (e) { msg = String(e); }
  }
  const dirty = $derived(text !== saved);
  const doc = $derived(parseNote(path || "x.md", text));

  async function save() {
    if (!dirty) return;
    busy = true; msg = null;
    try {
      mtime = await writeNote(path, text, mtime, stampNow());
      saved = text;
      msg = t("notes.edit.saved");
    } catch (e) {
      msg = String(e).includes("changed outside") ? t("notes.edit.conflict") : String(e);
    } finally { busy = false; }
  }
  function insert(s: string) {
    if (!ta) return;
    const a = ta.selectionStart, b = ta.selectionEnd;
    text = text.slice(0, a) + s + text.slice(b);
    queueMicrotask(() => { ta!.focus(); ta!.selectionStart = ta!.selectionEnd = a + s.length; });
  }
  function onkey(e: KeyboardEvent) {
    if ((e.metaKey || e.ctrlKey) && e.key === "s") { e.preventDefault(); void save(); }
    // Tab / Shift+Tab indent the current line(s) by two spaces
    if (e.key === "Tab" && ta) {
      e.preventDefault();
      const a = ta.selectionStart, b = ta.selectionEnd;
      const s0 = text.lastIndexOf("\n", a - 1) + 1;
      const block = text.slice(s0, b);
      const next = e.shiftKey ? block.replace(/^ {1,2}/gm, "") : block.replace(/^/gm, "  ");
      text = text.slice(0, s0) + next + text.slice(b);
      queueMicrotask(() => { ta!.selectionStart = s0; ta!.selectionEnd = s0 + next.length; });
    }
  }
</script>

<div class="h-full flex flex-col gap-2 min-h-0">
  <div class="shrink-0 flex items-center gap-2 flex-wrap border-b border-line pb-2">
    <a class="btn" href={"#/note/" + encodeURIComponent(path.replace(/\.md$/, ""))} onclick={(e) => { if (dirty && !confirm(t("notes.edit.discard"))) e.preventDefault(); }}>←</a>
    <h1 class="font-semibold truncate">{t("notes.edit.title")}: {path}</h1>
    {#if dirty}<span class="text-xs text-amber-700">● {t("notes.edit.unsaved")}</span>{/if}
    <span class="grow"></span>
    <button class="btn py-0.5 text-xs" onclick={() => insert(" #要確認")}>#要確認</button>
    <button class="btn py-0.5 text-xs" onclick={() => insert(" #推測")}>#推測</button>
    <button class="btn py-0.5 text-xs" onclick={() => insert(" %%教2 p.%%")}>%%教 p.%%</button>
    <button class="btn py-0.5 text-xs" onclick={() => insert("- → [[]]")}>→ [[参照]]</button>
    <label class="text-sm flex items-center gap-1"><input type="checkbox" bind:checked={preview} /> {t("notes.edit.preview")}</label>
    <button class="btn" onclick={reload} disabled={busy}>{t("notes.reload")}</button>
    <button class="btn btn-primary" onclick={save} disabled={busy || !dirty}>{t("common.save")}</button>
  </div>
  {#if msg}<div class="shrink-0 text-sm">{msg}</div>{/if}
  <div class="grow min-h-0 grid gap-3 {preview ? 'md:grid-cols-2' : ''}">
    <textarea bind:this={ta} bind:value={text} onkeydown={onkey} spellcheck="false"
      class="field h-full min-h-0 font-mono text-[13px] leading-relaxed resize-none"></textarea>
    {#if preview}
      <div class="overflow-auto min-h-0 card p-3">
        {#each doc.sections as s}
          {#if s.heading}<h2 class="font-semibold text-matcha-deep mt-2">{s.heading}</h2>{/if}
          {#each s.phases as p}
            {#if p.heading}<h3 class="text-sm font-semibold text-stone-600 mt-1">{p.heading}</h3>{/if}
            <NoteLines items={expandPhase(vaultIndex(), p.items, 0, doc)} showSources={true} />
          {/each}
        {/each}
      </div>
    {/if}
  </div>
</div>
