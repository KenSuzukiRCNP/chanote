<script lang="ts">
  // Start a new note: empty skeleton, refer to a base note phase by phase, or copy a note.
  // The file is created in the vault and opened in Obsidian for writing.
  import { untrack } from "svelte";
  import { api } from "$lib/api";
  import { t } from "$lib/i18n.svelte";
  import { notes, loadNotes, userDocs, writeNote, stampNow, obsidianUrl } from "$lib/notes/store.svelte";
  import { variants } from "$lib/notes/parse";
  import { buildNewNote, type StartFrom } from "$lib/notes/template";
  import type { NewNotePreset } from "$lib/notes/curriculum";

  let { onclose, preset = null }: { onclose: () => void; preset?: NewNotePreset | null } = $props();

  const SECTIONS = ["風炉・薄茶", "風炉・濃茶", "炉・薄茶", "炉・濃茶"];
  // a textbook placeholder fills in its name, folder, lineage and sections
  const p0 = untrack(() => preset);
  let title = $state(p0?.title ?? "");
  let folder = $state(p0?.folder ?? "点前");
  let lineage = $state(p0?.lineage ?? "");
  let secs = $state<string[]>(p0 ? p0.sections.filter((s) => SECTIONS.includes(s)) : ["風炉・濃茶", "炉・濃茶"]);
  let extra = $state(p0 ? p0.sections.filter((s) => !SECTIONS.includes(s)).join("、") : "");
  const sectionsOptional = !!p0 && p0.sections.length === 0;
  let from = $state<StartFrom>("base");
  let source = $state("");
  let openAfter = $state(true);
  let msg = $state<string | null>(null);
  let busy = $state(false);

  const folders = $derived.by(() => { void notes.version; return [...new Set(["基準", "点前", "割稽古", "七事式", "茶事", ...userDocs().map((d) => d.folder).filter(Boolean)])]; });
  const sources = $derived.by(() => {
    void notes.version;
    const ds = userDocs().filter((d) => (from === "base" ? variants(d).length > 0 : true));
    // base notes first
    return ds.sort((a, b) => (a.folder === "基準" ? 0 : 1) - (b.folder === "基準" ? 0 : 1) || a.path.localeCompare(b.path));
  });
  $effect(() => { if (from === "base" && !source) source = sources.find((d) => d.folder === "基準")?.path ?? ""; });

  async function create() {
    msg = null;
    if (!title.trim()) { msg = t("notes.new.needTitle"); return; }
    const sections = [...secs, ...extra.split(/[,、\n]/).map((s) => s.trim()).filter(Boolean)];
    if (from !== "copy" && !sections.length && !sectionsOptional) { msg = t("notes.new.needSection"); return; }
    busy = true;
    try {
      const src = source ? userDocs().find((d) => d.path === source) ?? null : null;
      const sourceText = from === "copy" && src ? (await api.notesRead(src.path)).text : undefined;
      const d = new Date();
      const today = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
      const n = buildNewNote({ title: title.trim(), folder, lineage: lineage.trim() || undefined, sections, from, source: src, sourceText, today });
      if (notes.files.some((f) => f.path === n.path)) { msg = t("notes.new.exists", { path: n.path }); return; }
      await writeNote(n.path, n.text, null, stampNow());
      await loadNotes();
      location.hash = "#/note/" + encodeURIComponent(n.path.replace(/\.md$/, ""));
      if (openAfter) {
        const url = obsidianUrl(n.path);
        if (url) { try { const { openUrl } = await import("@tauri-apps/plugin-opener"); await openUrl(url); } catch { /* browser */ } }
      }
      onclose();
    } catch (e) { msg = String(e); } finally { busy = false; }
  }
</script>

<div class="card flex flex-col gap-3 max-w-2xl">
  <h2 class="font-semibold">{t("notes.new.title")}</h2>
  <div class="grid grid-cols-[6rem_1fr] gap-2 items-center text-sm">
    <span class="label">{t("notes.new.name")}</span>
    <input class="field" bind:value={title} placeholder="例: 丸卓" />
    <span class="label">{t("notes.new.folder")}</span>
    <select class="field w-auto" bind:value={folder}>{#each folders as f}<option value={f}>{f}</option>{/each}</select>
    <span class="label">{t("notes.new.lineage")}</span>
    <input class="field" bind:value={lineage} placeholder="平点前 / 小習 / 四ヶ伝 / 奥伝 …" />
  </div>

  <div class="text-sm">
    <div class="label">{t("notes.new.start")}</div>
    <div class="flex flex-col gap-1">
      <label class="flex gap-2 items-baseline"><input type="radio" bind:group={from} value="base" /> <span><b>{t("notes.new.fromBase")}</b> — {t("notes.new.fromBaseHelp")}</span></label>
      <label class="flex gap-2 items-baseline"><input type="radio" bind:group={from} value="blank" /> <span><b>{t("notes.new.fromBlank")}</b> — {t("notes.new.fromBlankHelp")}</span></label>
      <label class="flex gap-2 items-baseline"><input type="radio" bind:group={from} value="copy" /> <span><b>{t("notes.new.fromCopy")}</b> — {t("notes.new.fromCopyHelp")}</span></label>
    </div>
  </div>

  {#if from !== "blank"}
    <label class="text-sm flex flex-col">
      <span class="label">{from === "base" ? t("notes.new.base") : t("notes.new.copySource")}</span>
      <select class="field" bind:value={source}>
        <option value="">—</option>
        {#each sources as d}<option value={d.path}>{d.folder} / {d.title}</option>{/each}
      </select>
    </label>
  {/if}

  {#if from !== "copy"}
    <div class="text-sm">
      <div class="label">{t("notes.new.sections")}</div>
      <div class="flex flex-wrap gap-3">
        {#each SECTIONS as s}<label class="flex items-center gap-1"><input type="checkbox" bind:group={secs} value={s} /> {s}</label>{/each}
      </div>
      <input class="field mt-1" bind:value={extra} placeholder={t("notes.new.extraSections")} />
    </div>
  {/if}

  <label class="text-sm flex items-center gap-1"><input type="checkbox" bind:checked={openAfter} /> {t("notes.new.openAfter")}</label>
  {#if msg}<div class="text-sm text-red-700">{msg}</div>{/if}
  <div class="flex gap-2">
    <button class="btn btn-primary" disabled={busy} onclick={create}>{t("notes.new.create")}</button>
    <button class="btn" onclick={onclose}>{t("common.cancel")}</button>
  </div>
</div>
