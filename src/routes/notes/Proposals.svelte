<script lang="ts">
  // Review proposals in _提案/: accept / reject / keep each item or a whole rule, then apply.
  // Same file format as the Obsidian checkbox workflow, so both can be used.
  import { onMount, untrack } from "svelte";
  import { api } from "$lib/api";
  import { t } from "$lib/i18n.svelte";
  import { notes, loadNotes, vaultIndex, writeNote, stampNow } from "$lib/notes/store.svelte";
  import { parseProposal, applyItems, markProposal, type PItem, type PState, type Proposal } from "$lib/notes/proposals";
  import { noteHref } from "$lib/notes/inline";

  let { file = "" }: { file?: string } = $props();

  let current = $state("");
  let text = $state("");
  let mtime = $state<number | null>(null);
  let prop = $state<Proposal | null>(null);
  /** decision per item line */
  let dec = $state<Record<number, PState>>({});
  let busy = $state(false);
  let msg = $state<string | null>(null);
  let hideDone = $state(true);

  onMount(async () => { if (!notes.loaded) await loadNotes(); });

  const list = $derived.by(() => { void notes.version; return vaultIndex().docs.filter((d) => d.path.startsWith("_提案/")).sort((x, y) => y.path.localeCompare(x.path)); });

  async function open(path: string) {
    current = path; msg = null;
    if (!path) { prop = null; return; }
    history.replaceState(null, "", "#/proposals/" + encodeURIComponent(path));
    const r = await api.notesRead(path);
    text = r.text; mtime = r.mtime;
    prop = parseProposal(text);
    const d: Record<number, PState> = {};
    for (const rule of prop.rules) for (const it of rule.items)
      d[it.line] = it.state === "pending" && rule.state === "accepted" ? "accepted" : it.state;
    dec = d;
  }
  // follow the route only (the dropdown changes `current` without changing `file`)
  $effect(() => { const f = file; if (f) untrack(() => void open(f)); });

  function setRule(items: PItem[], s: PState) { for (const it of items) if (dec[it.line] !== "applied") dec[it.line] = s; }
  const pendingCount = $derived(prop ? prop.rules.flatMap((r) => r.items).filter((it) =>
    (dec[it.line] === "accepted" && it.state !== "applied") || (dec[it.line] === "rejected" && it.state !== "rejected")).length : 0);
  const counts = $derived.by(() => {
    const c = { pending: 0, accepted: 0, applied: 0, rejected: 0 };
    for (const s of Object.values(dec)) c[s]++;
    return c;
  });

  function parts(it: PItem): [string, string, string] {
    const i = it.ctx.indexOf(it.before);
    return i < 0 ? [it.ctx, "", ""] : [it.ctx.slice(0, i), it.ctx.slice(i + it.before.length), ""];
  }

  async function apply() {
    if (!prop) return;
    busy = true; msg = null;
    try {
      const fresh = await api.notesRead(current);
      if (fresh.mtime !== mtime) { await open(current); msg = t("notes.prop.changed"); return; }
      const all = prop.rules.flatMap((r) => r.items);
      const acc = all.filter((it) => dec[it.line] === "accepted" && it.state !== "applied");
      const stamp = stampNow();
      const byFile = new Map<string, PItem[]>();
      for (const it of acc) { if (!byFile.has(it.rel)) byFile.set(it.rel, []); byFile.get(it.rel)!.push(it); }
      const changes: { line: number; state: PState; note?: string }[] = [];
      const missing: PItem[] = [];
      const today = new Date();
      const note = `${t("notes.prop.appliedOn")} ${today.getMonth() + 1}/${today.getDate()}`;
      for (const [rel, items] of byFile) {
        const r = await api.notesRead(rel);
        const prior = all.filter((x) => x.rel === rel && x.state === "applied");
        const res = applyItems(items, { [rel]: r.text }, prior);
        missing.push(...res.missing);
        if (res.applied.length) {
          await writeNote(rel, res.texts[rel], r.mtime, stamp);
          for (const it of res.applied) changes.push({ line: it.line, state: "applied", note });
        }
      }
      for (const it of all) if (dec[it.line] === "rejected" && it.state !== "rejected") changes.push({ line: it.line, state: "rejected" });
      // a rule line counts as handled once its items are
      const newText = markProposal(text, changes);
      await writeNote(current, newText, mtime, stamp);
      msg = t("notes.prop.done", { n: changes.filter((c) => c.state === "applied").length, r: changes.filter((c) => c.state === "rejected").length, m: missing.length });
      await loadNotes();
      await open(current);
    } catch (e) {
      msg = String(e);
    } finally { busy = false; }
  }

  const STATE_LABEL: Record<PState, string> = { pending: "notes.prop.pending", accepted: "notes.prop.accept", applied: "notes.prop.applied", rejected: "notes.prop.reject" };
</script>

<div class="h-full overflow-auto"><div class="max-w-5xl flex flex-col gap-3">
  <div class="flex items-center gap-2 flex-wrap">
    <a class="btn" href="#/notes">←</a>
    <h1 class="text-lg font-semibold">{t("notes.proposals")}</h1>
    <select class="field w-auto" value={current} onchange={(e) => open(e.currentTarget.value)}>
      <option value="">{t("notes.prop.pick")}</option>
      {#each list as d}<option value={d.path}>{d.name}（{d.fm.status ?? "?"}）</option>{/each}
    </select>
  </div>
  <p class="text-xs text-stone-500">{t("notes.prop.help")}</p>

  {#if prop}
    <div class="flex flex-wrap gap-3 items-center text-sm sticky top-0 bg-paper py-2 z-20 border-b border-line">
      <span>{t("notes.prop.counts", { p: counts.pending, a: counts.accepted, r: counts.rejected, d: counts.applied })}</span>
      <label class="flex items-center gap-1"><input type="checkbox" bind:checked={hideDone} /> {t("notes.prop.hideDone")}</label>
      <span class="grow"></span>
      <button class="btn btn-primary" disabled={busy || !pendingCount} onclick={apply}>{busy ? t("common.loading") : t("notes.prop.apply")}</button>
    </div>
    {#if msg}<div class="card text-sm">{msg}</div>{/if}
    {#if !prop.rules.length}
      <div class="card text-sm">{t("notes.prop.readOnly")} <a class="text-matcha-deep underline" href={"#/note/" + encodeURIComponent(current.replace(/\.md$/, ""))}>{t("notes.prop.openAsNote")}</a></div>
    {/if}

    {#each prop.rules as rule (rule.line)}
      {@const visible = rule.items.filter((it) => !hideDone || (dec[it.line] !== "applied" && it.state !== "rejected"))}
      {#if visible.length}
        <section class="card p-3">
          <div class="flex flex-wrap items-center gap-2 mb-1">
            <h2 class="font-semibold text-sm grow">{rule.title || `${rule.before} → ${rule.after}`}</h2>
            <button class="btn py-0.5 text-xs" onclick={() => setRule(rule.items, "accepted")}>{t("notes.prop.acceptAll")}</button>
            <button class="btn py-0.5 text-xs" onclick={() => setRule(rule.items, "rejected")}>{t("notes.prop.rejectAll")}</button>
            <button class="btn py-0.5 text-xs" onclick={() => setRule(rule.items, "pending")}>{t("notes.prop.resetAll")}</button>
          </div>
          <ul class="text-sm">
            {#each visible as it (it.line)}
              {@const [pre, post] = parts(it)}
              <li class="flex items-baseline gap-2 py-0.5 border-t border-stone-100">
                <a class="text-xs text-matcha-deep shrink-0 w-40 truncate" href={noteHref(it.rel.replace(/\.md$/, ""))} title={it.rel}>{it.rel.replace(/\.md$/, "")}</a>
                <span class="grow">…{pre}<del class="bg-red-100 text-red-700">{it.before}</del><ins class="bg-green-100 text-green-800 no-underline">{it.after}</ins>{post}…</span>
                {#if dec[it.line] === "applied"}
                  <span class="text-xs text-green-700">✓ {t("notes.prop.applied")}</span>
                {:else}
                  <div class="flex gap-1 shrink-0">
                    {#each ["accepted", "rejected", "pending"] as const as s}
                      <button class="text-xs rounded px-1.5 py-0.5 border border-line"
                        class:bg-green-600={dec[it.line] === s && s === "accepted"} class:text-white={dec[it.line] === s && s !== "pending"}
                        class:bg-red-600={dec[it.line] === s && s === "rejected"} class:bg-stone-200={dec[it.line] === s && s === "pending"}
                        onclick={() => (dec[it.line] = s)}>{t(STATE_LABEL[s])}</button>
                    {/each}
                  </div>
                {/if}
              </li>
            {/each}
          </ul>
        </section>
      {/if}
    {/each}
  {:else if !list.length}
    <p class="text-sm text-stone-500">{t("notes.prop.none")}</p>
  {/if}
</div>
</div>
