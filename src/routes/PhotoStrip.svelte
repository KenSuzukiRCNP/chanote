<script lang="ts">
  // Attachments of a saved session: photos (thumbnail grid) and other files — 茶会記 PDF,
  // documents, audio, video — as a list. Opening hands the file to the system viewer
  // (macOS Preview etc.); on iPhone PDF, images, audio and video open inside the app.
  import { syncSoon } from "$lib/sync.svelte";
  import { onMount, onDestroy } from "svelte";
  import { api, isTauri } from "$lib/api";
  import { pickOpenPaths, openWithSystem, readPickedBytes, baseName, heicToJpeg } from "$lib/dialogs";
  import { platform } from "$lib/platform.svelte";
  import { t } from "$lib/i18n.svelte";
  import type { Attachment } from "$lib/types";

  let { sessionId, editable = true }: { sessionId: number; editable?: boolean } = $props();

  let items = $state<Attachment[]>([]);
  let thumbs = $state<Record<number, string>>({});
  let busy = $state(false);
  let dragOver = $state(false);
  let err = $state<string | null>(null);
  let notice = $state<string | null>(null);
  let viewing = $state<{ src: string; kind: string; name: string } | null>(null);
  let unlisten: (() => void) | null = null;

  const IMG_EXT = ["jpg", "jpeg", "png", "heic", "heif", "webp", "gif", "tiff", "tif", "bmp"];
  const DOC_EXT = ["pdf", "doc", "docx", "pages", "xls", "xlsx", "numbers", "key", "ppt", "pptx", "txt", "md", "rtf", "csv"];
  const AV_EXT = ["mp3", "m4a", "aac", "wav", "aif", "aiff", "mp4", "mov", "m4v"];
  const ALL_EXT = [...IMG_EXT, ...DOC_EXT, ...AV_EXT];
  const BIG = 100 * 1024 * 1024;

  const ext = (p: string) => (p.split(".").pop() ?? "").toLowerCase();
  const isImage = (a: Attachment) => IMG_EXT.includes(ext(a.path));
  const photos = $derived(items.filter(isImage));
  const files = $derived(items.filter((a) => !isImage(a)));

  function icon(a: Attachment): string {
    const x = ext(a.path);
    if (x === "pdf") return "📄";
    if (["mp3", "m4a", "aac", "wav", "aif", "aiff"].includes(x)) return "🎵";
    if (["mp4", "mov", "m4v"].includes(x)) return "🎞";
    if (["xls", "xlsx", "numbers", "csv"].includes(x)) return "📊";
    return "📝";
  }
  function fmtSize(n: number | null | undefined): string {
    if (n == null) return "";
    if (n < 1024 * 1024) return `${Math.max(1, Math.round(n / 1024))} KB`;
    return `${(n / 1024 / 1024).toFixed(1)} MB`;
  }

  async function addPaths(paths: string[]) {
    // mobile pickers may hand back content:// URIs without an extension: accept all
    const list = platform.mobile ? paths : paths.filter((p) => ALL_EXT.includes(ext(p)));
    if (!list.length) return;
    busy = true; err = null; notice = null;
    try {
      const before = new Set(items.map((a) => a.id));
      if (platform.mobile) {
        for (const p of list) {
          const f = await heicToJpeg(baseName(p), await readPickedBytes(p));
          await api.attachmentAddBytes(sessionId, f.name, f.bytes);
        }
      } else {
        await api.attachmentAdd(sessionId, list);
      }
      await load();
      // documents keep their original name as the caption (the stored file is renamed)
      const added = items.filter((a) => !before.has(a.id));
      for (const [i, a] of added.entries()) {
        if (!isImage(a) && !a.caption) {
          const name = baseName(list[i] ?? a.path).replace(/\.[^.]+$/, "");
          await api.attachmentCaption(a.id, name);
          a.caption = name;
        }
        if ((a.size ?? 0) > BIG) notice = t("attach.big", { size: fmtSize(a.size) });
      }
      syncSoon();
    } catch (e) { err = String(e); } finally { busy = false; }
  }

  async function load() {
    items = await api.attachmentList(sessionId);
    for (const a of items) {
      if (thumbs[a.id] === undefined) thumbs[a.id] = (await api.attachmentThumb(a.id)) ?? "";
    }
  }
  onMount(async () => {
    await load();
    if (isTauri && !platform.mobile) {
      // Files dropped anywhere on the window arrive here with their absolute paths.
      const { getCurrentWebview } = await import("@tauri-apps/api/webview");
      unlisten = await getCurrentWebview().onDragDropEvent((ev) => {
        const p = ev.payload;
        if (p.type === "enter" || p.type === "over") dragOver = true;
        else if (p.type === "leave") dragOver = false;
        else if (p.type === "drop") { dragOver = false; void addPaths(p.paths); }
      });
    }
  });
  onDestroy(() => { unlisten?.(); });

  /** Desktop: one picker for everything. Phone: photos come from the photo library,
   *  other files from the Files app (the system picks the screen by the filter). */
  async function add(kind: "all" | "photo" | "file") {
    const filter = kind === "photo" ? IMG_EXT : kind === "file" ? [...DOC_EXT, ...AV_EXT] : ALL_EXT;
    const paths = await pickOpenPaths({ multiple: true, ext: filter, title: t("attach.add") });
    await addPaths(paths);
  }
  async function remove(a: Attachment) {
    await api.attachmentDelete(a.id);
    await load();
    syncSoon();
  }
  async function open(a: Attachment) {
    const p = await api.attachmentPath(a.id);
    if (!p) return;
    if (platform.mobile) {
      const x = ext(a.path);
      const kind = x === "pdf" ? "pdf" : IMG_EXT.includes(x) ? "image" : ["mp4", "mov", "m4v"].includes(x) ? "video" : AV_EXT.includes(x) ? "audio" : ["txt", "md", "csv"].includes(x) ? "pdf" : "";
      if (kind) {
        const { convertFileSrc } = await import("@tauri-apps/api/core");
        viewing = { src: convertFileSrc(p), kind, name: a.caption ?? baseName(a.path) };
        return;
      }
      try { await openWithSystem(p); } catch { err = t("attach.cannotOpen"); }
      return;
    }
    await openWithSystem(p);
  }
  async function caption(a: Attachment, v: string) {
    a.caption = v || null;
    await api.attachmentCaption(a.id, a.caption);
    syncSoon();
  }
  async function toggleChakaiki(a: Attachment) {
    a.tag = a.tag === "chakaiki" ? null : "chakaiki";
    await api.attachmentTag(a.id, a.tag);
    syncSoon();
  }
</script>

<div class="rounded-md transition {dragOver ? 'ring-2 ring-matcha bg-matcha/5' : ''}">
<div class="flex items-center gap-3 mb-2 flex-wrap">
  <span class="label mb-0">{t("attach.title")}</span>
  {#if !platform.mobile}<span class="text-[11px] text-stone-400">{t("attach.dropHint")}</span>{/if}
  <span class="grow"></span>
  {#if editable}
    {#if platform.mobile}
      <button class="btn py-0.5 text-xs" onclick={() => add("photo")} disabled={busy}>＋ {t("attach.photo")}</button>
      <button class="btn py-0.5 text-xs" onclick={() => add("file")} disabled={busy}>＋ {t("attach.file")}</button>
    {:else}
      <button class="btn py-0.5 text-xs" onclick={() => add("all")} disabled={busy}>＋ {t("attach.add")}</button>
    {/if}
  {/if}
</div>
{#if err}<p class="text-xs text-red-700">{err}</p>{/if}
{#if notice}<p class="text-xs text-clay">{notice}</p>{/if}
{#if items.length === 0}
  <p class="text-xs text-stone-400">{t("attach.none")}</p>
{/if}

{#if files.length}
  <ul class="flex flex-col gap-1 mb-3">
    {#each files as a (a.id)}
      <li class="flex items-center gap-2 border border-line rounded-md px-2 py-1">
        <button class="shrink-0 w-12 h-12 rounded border border-line bg-stone-50 overflow-hidden flex items-center justify-center text-2xl" onclick={() => open(a)} title={t("attach.open")}>
          {#if thumbs[a.id]}<img src={thumbs[a.id]} alt="" class="w-full h-full object-cover" />{:else}{icon(a)}{/if}
        </button>
        <span class="flex flex-col grow min-w-0">
          {#if editable}
            <input class="field py-0.5 text-sm" placeholder={t("photo.caption")} value={a.caption ?? ""} onchange={(e) => caption(a, e.currentTarget.value)} />
          {:else}
            <span class="text-sm truncate">{a.caption ?? baseName(a.path)}</span>
          {/if}
          <span class="text-[11px] text-stone-400">{ext(a.path).toUpperCase()} {fmtSize(a.size)}{a.path === "" ? " · " + t("attach.notArrived") : ""}</span>
        </span>
        <label class="text-xs flex items-center gap-1 whitespace-nowrap" title={t("attach.chakaikiHelp")}>
          <input type="checkbox" checked={a.tag === "chakaiki"} disabled={!editable} onchange={() => toggleChakaiki(a)} />{t("attach.chakaiki")}
        </label>
        <button class="btn py-0.5 text-xs" onclick={() => open(a)} disabled={a.path === ""}>{t("attach.open")}</button>
        {#if editable}<button class="px-1 text-stone-400 hover:text-red-600" onclick={() => remove(a)}>×</button>{/if}
      </li>
    {/each}
  </ul>
{/if}

{#if photos.length}
  <div class="flex flex-wrap gap-3">
    {#each photos as a (a.id)}
      <figure class="w-40 flex flex-col gap-1">
        <button class="block w-40 h-28 rounded-md overflow-hidden border border-line bg-stone-100" onclick={() => open(a)} title={a.caption ?? ""}>
          {#if thumbs[a.id]}
            <img src={thumbs[a.id]} alt={a.caption ?? ""} class="w-full h-full object-cover" />
          {:else}
            <span class="text-xs text-stone-400">{a.path === "" ? t("attach.notArrived") : t("photo.noThumb")}</span>
          {/if}
        </button>
        {#if editable}
          <span class="flex gap-1">
            <input class="field py-0.5 text-xs" placeholder={t("photo.caption")} value={a.caption ?? ""} onchange={(e) => caption(a, e.currentTarget.value)} />
            <button class="px-1 text-stone-400 hover:text-red-600" onclick={() => remove(a)}>×</button>
          </span>
          <label class="text-[11px] flex items-center gap-1" title={t("attach.chakaikiHelp")}>
            <input type="checkbox" checked={a.tag === "chakaiki"} onchange={() => toggleChakaiki(a)} />{t("attach.chakaiki")}
          </label>
        {:else if a.caption}
          <figcaption class="text-xs text-stone-500">{a.caption}</figcaption>
        {/if}
      </figure>
    {/each}
  </div>
{/if}
</div>

{#if viewing}
  <div class="fixed inset-0 z-50 bg-black/80 flex flex-col" role="dialog" aria-modal="true">
    <div class="flex items-center gap-2 p-2 pt-[max(env(safe-area-inset-top),0.5rem)] text-white text-sm">
      <span class="truncate grow">{viewing.name}</span>
      <button class="btn py-0.5" onclick={() => (viewing = null)}>{t("common.close")}</button>
    </div>
    <div class="grow min-h-0 bg-white">
      {#if viewing.kind === "image"}
        <img src={viewing.src} alt={viewing.name} class="w-full h-full object-contain bg-black" />
      {:else if viewing.kind === "video"}
        <!-- svelte-ignore a11y_media_has_caption -->
        <video src={viewing.src} controls class="w-full h-full bg-black"></video>
      {:else if viewing.kind === "audio"}
        <div class="p-6"><audio src={viewing.src} controls class="w-full"></audio></div>
      {:else}
        <iframe src={viewing.src} title={viewing.name} class="w-full h-full border-0"></iframe>
      {/if}
    </div>
  </div>
{/if}
