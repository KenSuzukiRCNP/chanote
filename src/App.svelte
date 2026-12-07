<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "$lib/api";
  import { i18n, t, setLang, type UiLang, type TermMode } from "$lib/i18n.svelte";
  import { loadVocab, vocab } from "$lib/vocab.svelte";
  import { platform } from "$lib/platform.svelte";
  import { startAutoSync, sync } from "$lib/sync.svelte";
  import Home from "./routes/Home.svelte";
  import Editor from "./routes/Editor.svelte";
  import Stats from "./routes/Stats.svelte";
  import Lists from "./routes/Lists.svelte";
  import Settings from "./routes/Settings.svelte";
  import ProfilePicker from "./routes/ProfilePicker.svelte";
  import Notes from "./routes/notes/Notes.svelte";
  import NoteView from "./routes/notes/NoteView.svelte";
  import Compare from "./routes/notes/Compare.svelte";
  import Proposals from "./routes/notes/Proposals.svelte";
  import NoteEditor from "./routes/notes/NoteEditor.svelte";
  import { loadNotes } from "$lib/notes/store.svelte";
  import type { ProfileInfo } from "$lib/types";

  // Tiny hash router: #/  #/new  #/edit/12  #/stats  #/lists  #/settings
  //   procedure notes: #/notes  #/note/<file>[/<anchor>]  #/compare[/<a>[/<b>]]  #/proposals[/<file>]
  let hash = $state(location.hash || "#/");
  type Route = { name: string; id: number | null; a?: string; b?: string | null };
  const route = $derived.by((): Route => {
    const p = hash.replace(/^#/, "").split("/").filter(Boolean);
    if (p[0] === "new") return { name: "editor", id: null as number | null };
    if (p[0] === "edit") return { name: "editor", id: Number(p[1]) };
    if (p[0] === "stats") return { name: "stats", id: null };
    if (p[0] === "lists") return { name: "lists", id: null };
    if (p[0] === "settings") return { name: "settings", id: null };
    const dec = (x?: string) => (x ? decodeURIComponent(x) : "");
    if (p[0] === "notes") return { name: "notes", id: null };
    if (p[0] === "note") return { name: "note", id: null, a: dec(p[1]), b: dec(p[2]) || null };
    if (p[0] === "compare") return { name: "compare", id: null, a: dec(p[1]), b: dec(p[2]) };
    if (p[0] === "proposals") return { name: "proposals", id: null, a: dec(p[1]) };
    if (p[0] === "edit-note") return { name: "edit-note", id: null, a: dec(p[1]) };
    return { name: "home", id: null };
  });

  let ready = $state(false);
  let error = $state<string | null>(null);
  let profiles = $state<ProfileInfo | null>(null);
  let booted = false;
  let picking = $state(false);
  let switcherOpen = $state(false);

  const currentProfileName = $derived(profiles?.profiles.find((p) => p.id === profiles?.current)?.name ?? "");

  async function pickProfile(id: string) {
    if (profiles && id !== profiles.current) await api.profileSwitch(id);
    picking = false;
    switcherOpen = false;
    ready = false;
    location.hash = "#/";
    await boot();
  }

  onMount(() => {
    const onHash = () => (hash = location.hash || "#/");
    window.addEventListener("hashchange", onHash);
    void boot();
    return () => window.removeEventListener("hashchange", onHash);
  });

  async function boot() {
    try {
      profiles = await api.profileList();
      if (!ready && profiles.ask_on_start && profiles.profiles.length > 1 && !picking && !booted) {
        picking = true;
        booted = true;
        return;
      }
      booted = true;
      const lang = (await api.settingGet("ui_lang")) as UiLang | null;
      if (lang) setLang(lang);
      const mode = (await api.settingGet("term_mode")) as TermMode | null;
      if (mode) i18n.termMode = mode;
      const info = await api.appInfo();
      vocab.selfId = info.self_person_id;
      platform.os = info.platform; platform.mobile = info.mobile; platform.exportsDir = info.exports_dir;
      document.documentElement.classList.toggle("mobile", info.mobile);
      await loadVocab();
      ready = true;
      void startAutoSync();
      void loadNotes();
    } catch (e) {
      error = String(e);
    }
  }

  const NOTE_ROUTES = ["notes", "note", "compare", "proposals", "edit-note"];
  /** routes that manage their own scrolling (fixed top bar + scrolling body) */
  const FULL_ROUTES = ["note", "compare", "proposals", "edit-note"];
  const nav: { href: string; key: string; match: string; desktop?: boolean }[] = [
    { href: "#/", key: "nav.home", match: "home" },
    { href: "#/stats", key: "nav.stats", match: "stats" },
    { href: "#/notes", key: "nav.notes", match: "notes" },
    { href: "#/lists", key: "nav.lists", match: "lists" },
    { href: "#/settings", key: "nav.settings", match: "settings" },
  ];
</script>

{#if picking && profiles}
  <ProfilePicker info={profiles} onpick={pickProfile} />
{:else}
<div class="h-full flex flex-col md:flex-row">
  <!-- desktop / wide: side bar -->
  <aside class="hidden md:flex w-44 shrink-0 border-r border-line bg-white/60 flex-col p-3 gap-1">
    <div class="px-2 py-2 mb-2 font-semibold tracking-wide text-matcha-deep">{t("app.name")}</div>
    <a href="#/new" class="btn btn-primary justify-center mb-3">{t("nav.new")}</a>
    {#each nav.filter((n) => !n.desktop || !platform.mobile) as n}
      <a
        href={n.href}
        class="px-2 py-1.5 rounded-md text-sm hover:bg-stone-100"
        class:bg-stone-200={route.name === n.match || (n.match === "notes" && NOTE_ROUTES.includes(route.name))}
      >{t(n.key)}</a>
    {/each}
    <div class="grow"></div>
    {#if profiles}
      <div class="relative">
        <button class="w-full text-left px-2 py-1.5 rounded-md text-sm hover:bg-stone-100 flex items-center gap-1" onclick={() => (switcherOpen = !switcherOpen)} title={t("profile.switch")}>
          <span class="inline-block w-5 h-5 rounded-full bg-matcha/20 text-matcha-deep text-[11px] text-center leading-5">{currentProfileName.slice(0, 1)}</span>
          <span class="truncate">{currentProfileName}</span>
          <span class="ml-auto text-stone-400 text-xs">{switcherOpen ? "▾" : "▸"}</span>
        </button>
        {#if switcherOpen}
          <div class="absolute bottom-full left-0 right-0 mb-1 card p-1 flex flex-col">
            {#each profiles.profiles as p (p.id)}
              <button class="text-left px-2 py-1 rounded text-sm hover:bg-stone-100" class:font-medium={p.id === profiles.current} onclick={() => pickProfile(p.id)}>{p.name}</button>
            {/each}
            <a href="#/settings" class="text-left px-2 py-1 rounded text-xs text-stone-500 hover:bg-stone-100" onclick={() => (switcherOpen = false)}>{t("profile.manage")}</a>
          </div>
        {/if}
      </div>
    {/if}
    {#if sync.info?.enabled}
      <a href="#/settings" class="px-2 text-[11px] text-stone-500 hover:text-ink" title={sync.error ?? ""}>
        {sync.running ? t("sync.running") : sync.error ? "⚠ " + t("sync.error") : t("sync.ok")}{#if sync.info.conflicts} · {t("sync.conflictsN", { n: sync.info.conflicts })}{/if}
      </a>
    {/if}
    <div class="px-2 text-[10px] text-stone-400">{i18n.lang} · {i18n.termMode}</div>
  </aside>

  <!-- phone: compact header -->
  <header class="md:hidden flex items-center gap-2 px-3 pt-[max(env(safe-area-inset-top),0.5rem)] pb-2 border-b border-line bg-white/80">
    <span class="font-semibold tracking-wide text-matcha-deep">{t("app.name")}</span>
    {#if profiles && profiles.profiles.length > 1}
      <select class="field w-auto py-0.5 text-xs" value={profiles.current} onchange={(e) => pickProfile(e.currentTarget.value)}>
        {#each profiles.profiles as p (p.id)}<option value={p.id}>{p.name}</option>{/each}
      </select>
    {/if}
    <span class="grow"></span>
    {#if sync.info?.enabled}
      <span class="text-[11px] text-stone-500">{sync.running ? "⟳" : sync.error ? "⚠" : sync.info.conflicts ? "!" : "✓"}</span>
    {/if}
    <a href="#/new" class="btn btn-primary py-1 text-xs">{t("nav.new")}</a>
  </header>

  <main class="grow min-h-0 min-w-0 p-3 md:p-6 pb-[calc(3.5rem+env(safe-area-inset-bottom))] md:pb-6 {FULL_ROUTES.includes(route.name) ? 'overflow-hidden md:p-4' : 'overflow-auto'}">
    {#if error}
      <div class="card border-red-300 text-red-700">{error}</div>
    {:else if !ready}
      <div class="text-stone-500">{t("common.loading")}</div>
    {:else if route.name === "home"}
      <Home />
    {:else if route.name === "editor"}
      {#key route.id}<Editor id={route.id} />{/key}
    {:else if route.name === "stats"}
      <Stats />
    {:else if route.name === "lists"}
      <Lists />
    {:else if route.name === "settings"}
      <Settings />
    {:else if route.name === "notes"}
      <Notes />
    {:else if route.name === "note"}
      {#key route.a}<NoteView file={route.a ?? ""} anchor={route.b ?? null} />{/key}
    {:else if route.name === "compare"}
      <Compare a={route.a ?? ""} b={route.b ?? ""} />
    {:else if route.name === "proposals" && !platform.mobile}
      <Proposals file={route.a ?? ""} />
    {:else if route.name === "edit-note" && !platform.mobile}
      {#key route.a}<NoteEditor file={route.a ?? ""} />{/key}
    {:else if route.name === "proposals" || route.name === "edit-note"}
      <Notes />
    {/if}
  </main>

  <!-- phone: bottom tabs -->
  <nav class="md:hidden fixed bottom-0 inset-x-0 border-t border-line bg-white/95 backdrop-blur flex pb-[env(safe-area-inset-bottom)]">
    {#each nav.filter((n) => !n.desktop || !platform.mobile) as n}
      {@const on = route.name === n.match || (n.match === "notes" && NOTE_ROUTES.includes(route.name))}
      <a href={n.href} class="flex-1 text-center py-2 text-xs" class:text-matcha-deep={on} class:font-semibold={on} class:text-stone-500={!on}>{t(n.key)}</a>
    {/each}
  </nav>
</div>
{/if}
