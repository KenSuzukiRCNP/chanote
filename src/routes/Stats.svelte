<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "$lib/api";
  import { t, term } from "$lib/i18n.svelte";
  import { active, get, vocab } from "$lib/vocab.svelte";
  import { buildCoverage, buildStale, daysSince, seasonOf, type CategoryBlock, type HearthGroup } from "$lib/stats";
  import { MY_ROLES, YAKU_FIXED, type ByRow, type CoverageRow, type CrossCell, type EventRow, type MonthlyRow, type StatsTotals, type YakuRow } from "$lib/types";
  import Timeline from "./Timeline.svelte";
  import CrossTable from "./CrossTable.svelte";

  const tabs = ["coverage", "interval", "timeline", "cross", "people", "events"] as const;
  let tab = $state<(typeof tabs)[number]>("coverage");

  // filters
  let period = $state<"all" | "1y" | "3y">("all");
  let placeId = $state<string | null>(null);
  let practiceSel = $state<"all" | "practice" | "real">("all");
  const practice = $derived(practiceSel === "all" ? null : practiceSel === "practice");
  let split = $state(false);          // split by ro / furo
  let seasonOnly = $state(true);      // interval tab
  let showUnseen = $state(true);      // coverage tab
  let mergeParts = $state(false);     // coverage: count procedures done inside a 七事式 as done

  let rows = $state<CoverageRow[]>([]);
  let totals = $state<StatsTotals | null>(null);
  let monthly = $state<MonthlyRow[]>([]);
  let sessionDates = $state<string[]>([]);
  let loading = $state(true);

  // timeline
  let includeOther = $state(false);
  // cross table
  let rowAxis = $state("temae");
  let colAxis = $state("hearth_group");
  let crossHostOnly = $state(true);
  let cross = $state<CrossCell[]>([]);
  // people / places tab
  const dims = ["teacher", "place", "host", "with"] as const;
  let dim = $state<(typeof dims)[number]>("teacher");
  let by = $state<ByRow[]>([]);
  async function loadBy() {
    by = await api.statsBy(dim, { since, place_id: placeId, practice });
  }
  $effect(() => { void since; void placeId; void dim; void practice; void loadBy(); });
  // events tab
  let events = $state<EventRow[]>([]);
  async function loadEvents() { events = await api.statsEvents({ since, place_id: placeId, practice }); }
  $effect(() => { void since; void placeId; void practice; void loadEvents(); });
  const forms = ["chaji", "chakai", "koshukai", "temae", "?"] as const;
  const sum = (rows: EventRow[]) => rows.reduce((a, r) => a + r.n, 0);
  const last = (rows: EventRow[]) => rows.map((r) => r.last_date).filter(Boolean).sort().at(-1) ?? "";
  const byForm = $derived(forms.map((f) => {
    const rows = events.filter((r) => r.form === f);
    return { form: f, practice: sum(rows.filter((r) => r.practice)), real: sum(rows.filter((r) => !r.practice)), last: last(rows) };
  }).filter((x) => x.practice || x.real));
  const byKind = $derived.by(() => {
    const keys = [...new Set(events.filter((r) => r.form === "chaji" || r.form === "chakai").map((r) => `${r.form}|${r.event_kind ?? ""}`))];
    return keys.map((k) => {
      const [form, kind] = k.split("|");
      const rows = events.filter((r) => r.form === form && (r.event_kind ?? "") === kind);
      return { form, kind, practice: sum(rows.filter((r) => r.practice)), real: sum(rows.filter((r) => !r.practice)), last: last(rows),
               order: kind ? (vocab.byKind["event-kind"] ?? []).findIndex((v) => v.id === kind) : 1e6 };
    }).sort((a, b) => a.form.localeCompare(b.form) || a.order - b.order);
  });
  const byRole = $derived(MY_ROLES.map((role) => {
    const rows = events.filter((r) => r.my_role === role && r.form !== "temae");
    return { role, practice: sum(rows.filter((r) => r.practice)), real: sum(rows.filter((r) => !r.practice)), last: last(rows) };
  }).filter((x) => x.practice || x.real));
  function keyLabel(k: string): string {
    if (k.startsWith("free:")) return k.slice(5);
    return term(get(k)) || k;
  }

  const axes = ["temae", "alias", "hearth_group", "hearth", "tana", "tea", "katte", "ro_kiri", "room", "host", "teacher", "place", "my_role", "year", "form", "event_kind", "practice", "session_my_role"];

  const since = $derived.by(() => {
    if (period === "all") return null;
    const d = new Date();
    d.setFullYear(d.getFullYear() - (period === "1y" ? 1 : 3));
    return d.toISOString().slice(0, 10);
  });

  async function load() {
    loading = true;
    const filter = { since, place_id: placeId, practice };
    const [r, tt, m, list, y] = await Promise.all([api.statsCoverage(filter), api.statsTotals(filter), api.statsMonthly(filter), api.sessionList(100000, 0), api.statsYaku(filter)]);
    rows = r; totals = tt; monthly = m; yaku = y;
    sessionDates = list
      .filter((x) => x.date && (!since || x.date >= since) && (!placeId || x.place_id === placeId) && (practice == null || x.practice === practice))
      .map((x) => x.date as string);
    loading = false;
  }
  async function loadCross() {
    cross = await api.statsCross(rowAxis, colAxis, crossHostOnly, { since, place_id: placeId, practice });
  }
  onMount(load);
  $effect(() => { void since; void placeId; void practice; void load(); });
  $effect(() => { void since; void placeId; void practice; void rowAxis; void colAxis; void crossHostOnly; void loadCross(); });

  const blocks: CategoryBlock[] = $derived(buildCoverage(rows, active("temae"), active("temae-cat"), mergeParts));
  const anyParts = $derived(rows.some((r) => r.role === "part"));
  // 役: 貴人・清次・正客・詰 first, then free ones by count
  let yaku = $state<YakuRow[]>([]);
  const yakuTable = $derived.by(() => {
    const m = new Map<string, { yaku: string; n: number; last: string | null; by: { id: string | null; n: number }[] }>();
    for (const r of yaku) {
      const e = m.get(r.yaku) ?? { yaku: r.yaku, n: 0, last: null, by: [] };
      e.n += r.n;
      if (r.last_date && (!e.last || r.last_date > e.last)) e.last = r.last_date;
      e.by.push({ id: r.temae_id, n: r.n });
      m.set(r.yaku, e);
    }
    const fixed = YAKU_FIXED as readonly string[];
    return [...m.values()].sort((a, b) => (fixed.includes(a.yaku) ? fixed.indexOf(a.yaku) : 99) - (fixed.includes(b.yaku) ? fixed.indexOf(b.yaku) : 99) || b.n - a.n);
  });
  const yakuLabel = (y: string) => ((YAKU_FIXED as readonly string[]).includes(y) ? t("yaku." + y) : y);
  const stale = $derived(buildStale(blocks, seasonOnly));
  // category summary: per category, how many of its temae I have done as host, total counts, last
  const categorySummary = $derived(blocks.map((b) => {
    const done = b.rows.filter((r) => r.host.n > 0).length;
    const nHost = b.rows.reduce((a, r) => a + r.host.n, 0);
    const nOther = b.rows.reduce((a, r) => a + r.other.n, 0);
    const nRecent = b.rows.reduce((a, r) => a + r.host.nRecent, 0);
    const last = b.rows.map((r) => r.host.last).filter(Boolean).sort().at(-1) ?? null;
    return { b, done, total: b.rows.length, nHost, nOther, nRecent, last };
  }));
  let showCategories = $state(true);

  const season: HearthGroup = seasonOf();
  const groups: HearthGroup[] = ["ro", "furo", "other"];

  function fmtDays(d: number | null) {
    if (d == null) return "";
    if (d < 31) return t("stats.days", { n: d });
    if (d < 365) return t("stats.months", { n: Math.floor(d / 30.4) });
    return t("stats.years", { n: (d / 365.25).toFixed(1) });
  }
  function aliasNote(a: Record<string, number>) {
    return Object.entries(a).map(([id, n]) => `${term(get(id))} ×${n}`).join("、");
  }
</script>

<h1 class="text-lg font-semibold mb-3">{t("stats.title")}</h1>

{#if totals}
  <div class="flex gap-x-6 gap-y-1 text-sm mb-4 text-stone-600 flex-wrap">
    <span><b class="text-ink text-lg">{totals.sessions}</b> {t("stats.sessions")}</span>
    <span title={t("stats.daysHelp")}><b class="text-ink text-lg">{totals.days}</b> {t("stats.dayCount")}</span>
    <span><b class="text-ink text-lg">{totals.temae_as_host}</b> {t("stats.asHost")}</span>
    {#if totals.parts_by_me}<span><b class="text-ink text-lg">{totals.parts_by_me}</b> {t("stats.asPart")}</span>{/if}
    <span><b class="text-ink text-lg">{totals.temae_as_other}</b> {t("stats.asOther")}</span>
    {#if totals.temae_as_za}<span title={t("stats.asZaHelp")}><b class="text-ink text-lg">{totals.temae_as_za}</b> {t("stats.asZa")}</span>{/if}
    {#if totals.temae_as_kengaku}<span><b class="text-ink text-lg">{totals.temae_as_kengaku}</b> {t("stats.asKengaku")}</span>{/if}
    {#if totals.first_date}<span class="text-stone-400">{totals.first_date} – {totals.last_date}</span>{/if}
  </div>
{/if}

<div class="flex gap-1 mb-3 items-center flex-wrap">
  {#each tabs as x}
    <button class="btn" class:bg-stone-200={tab === x} onclick={() => (tab = x)}>{t("stats." + x)}</button>
  {/each}
  <span class="grow"></span>
  <select class="field w-auto" bind:value={period}>
    <option value="all">{t("stats.period.all")}</option>
    <option value="1y">{t("stats.period.1y")}</option>
    <option value="3y">{t("stats.period.3y")}</option>
  </select>
  <select class="field w-auto" bind:value={placeId}>
    <option value={null}>{t("stats.allPlaces")}</option>
    {#each active("place") as p}<option value={p.id}>{term(p)}</option>{/each}
  </select>
  <select class="field w-auto" bind:value={practiceSel}>
    {#each ["all", "practice", "real"] as x}<option value={x}>{t("stats.practiceFilter." + x)}</option>{/each}
  </select>
</div>

{#if loading}
  <p class="text-stone-500">{t("common.loading")}</p>

{:else if tab === "coverage"}
  <div class="flex gap-4 mb-2 text-sm">
    <label class="flex items-center gap-1"><input type="checkbox" bind:checked={showCategories} />{t("stats.byCategory")}</label>
    <label class="flex items-center gap-1"><input type="checkbox" bind:checked={split} />{t("stats.splitHearth")}</label>
    <label class="flex items-center gap-1"><input type="checkbox" bind:checked={showUnseen} />{t("stats.showUnseen")}</label>
    {#if anyParts}<label class="flex items-center gap-1" title={t("stats.mergePartsHelp")}><input type="checkbox" bind:checked={mergeParts} />{t("stats.mergeParts")}</label>{/if}
  </div>
  {#if yakuTable.length}
    <table class="text-sm max-w-3xl w-full mb-6">
      <thead class="text-xs text-stone-500"><tr class="border-b border-line">
        <th class="text-left py-1 font-normal">{t("stats.yaku")}</th>
        <th class="text-right py-1 px-2 font-normal">{t("stats.times")}</th>
        <th class="text-left py-1 px-2 font-normal">{t("stats.yakuIn")}</th>
        <th class="text-right py-1 px-2 font-normal">{t("stats.last")}</th>
      </tr></thead>
      <tbody>
        {#each yakuTable as y (y.yaku)}
          <tr class="border-b border-line/60">
            <td class="py-1">{yakuLabel(y.yaku)}</td>
            <td class="text-right px-2 tabular-nums font-medium">{y.n}</td>
            <td class="px-2 text-xs text-stone-500">{y.by.slice(0, 4).map((b) => `${term(get(b.id)) || "—"} ×${b.n}`).join("、")}{y.by.length > 4 ? " …" : ""}</td>
            <td class="text-right px-2 tabular-nums text-stone-500">{y.last ?? ""}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
  {#if showCategories}
    <table class="text-sm max-w-3xl w-full mb-6">
      <thead class="text-xs text-stone-500"><tr class="border-b border-line">
        <th class="text-left py-1 font-normal">{t("stats.category")}</th>
        <th class="text-right py-1 px-2 font-normal">{t("stats.covered")}</th>
        <th class="text-left py-1 px-2 font-normal w-40"></th>
        <th class="text-right py-1 px-2 font-normal">{t("stats.asHost")}</th>
        <th class="text-right py-1 px-2 font-normal">{t("stats.recent")}</th>
        <th class="text-right py-1 px-2 font-normal">{t("stats.asOther")}</th>
        <th class="text-right py-1 px-2 font-normal">{t("stats.last")}</th>
      </tr></thead>
      <tbody>
        {#each categorySummary as c (c.b.category?.id ?? "_")}
          <tr class="border-b border-line/60" class:text-stone-400={c.nHost === 0 && c.nOther === 0}>
            <td class="py-1">{c.b.path.map((x) => term(x)).join(" › ") || t("stats.uncategorized")}</td>
            <td class="text-right px-2 tabular-nums whitespace-nowrap">{c.done} / {c.total}</td>
            <td class="px-2">
              <div class="h-2 rounded bg-stone-100 overflow-hidden"><div class="h-full bg-matcha" style="width:{c.total ? (100 * c.done) / c.total : 0}%"></div></div>
            </td>
            <td class="text-right px-2 tabular-nums whitespace-nowrap font-medium">{c.nHost || ""}</td>
            <td class="text-right px-2 tabular-nums whitespace-nowrap text-stone-500">{c.nRecent || ""}</td>
            <td class="text-right px-2 tabular-nums whitespace-nowrap text-stone-400">{c.nOther || ""}</td>
            <td class="text-right px-2 tabular-nums whitespace-nowrap text-stone-500">{c.last ?? ""}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
  <div class="overflow-x-auto">
  <table class="text-sm w-full max-w-4xl">
    <thead class="text-xs text-stone-500">
      <tr class="border-b border-line">
        <th class="text-left py-1 font-normal">{t("temae.temae")}</th>
        {#if split}
          {#each groups as g}
            <th class="text-center py-1 font-normal px-2" colspan="2">{t("stats.hearth." + g)}</th>
          {/each}
        {:else}
          <th class="text-right py-1 font-normal px-2 whitespace-nowrap">{t("stats.asHost")}</th>
          <th class="text-right py-1 font-normal px-2 whitespace-nowrap">{t("stats.recent")}</th>
          <th class="text-right py-1 font-normal px-2 whitespace-nowrap">{t("stats.last")}</th>
          <th class="text-right py-1 font-normal px-2 whitespace-nowrap">{t("stats.ago")}</th>
        {/if}
        {#if anyParts && !mergeParts}<th class="text-right py-1 font-normal px-2 whitespace-nowrap" title={t("stats.asPartHelp")}>{t("stats.asPart")}</th>{/if}
        <th class="text-right py-1 font-normal px-2 whitespace-nowrap">{t("stats.asOther")}</th>
      </tr>
    </thead>
    <tbody>
      {#each blocks as b}
        {@const visible = b.rows.filter((r) => showUnseen || r.host.n > 0 || r.other.n > 0 || r.part.n > 0)}
        {#if visible.length}
          <tr class="bg-stone-100/70">
            <td colspan={(split ? 8 : 6) + (anyParts && !mergeParts ? 1 : 0)} class="py-1 px-1 text-xs font-medium text-stone-600">
              {b.path.map((c) => term(c)).join(" › ") || t("stats.uncategorized")}
            </td>
          </tr>
          {#each visible as r (r.temae.id)}
            {@const seen = r.host.n > 0 || r.other.n > 0 || r.part.n > 0}
            <tr class="border-b border-line/60" class:text-stone-400={!seen}>
              <td class="py-1 px-1">
                <span title={r.temae.en ?? undefined}>{term(r.temae)}</span>
                {#if Object.keys(r.aliases).length}
                  <div class="text-[11px] text-stone-400 max-w-md">{aliasNote(r.aliases)}</div>
                {/if}
              </td>
              {#if split}
                {#each groups as g}
                  {@const h = r.byHearth[g].host}
                  <td class="text-right px-2 tabular-nums whitespace-nowrap" class:font-medium={h.n > 0}>{h.n || ""}</td>
                  <td class="text-right px-1 text-xs text-stone-400 tabular-nums">{h.last ?? ""}</td>
                {/each}
              {:else}
                <td class="text-right px-2 tabular-nums whitespace-nowrap font-medium">{r.host.n || ""}</td>
                <td class="text-right px-2 tabular-nums whitespace-nowrap text-stone-500">{r.host.nRecent || ""}</td>
                <td class="text-right px-2 tabular-nums whitespace-nowrap text-stone-500">{r.host.last ?? ""}</td>
                <td class="text-right px-2 tabular-nums whitespace-nowrap text-stone-500">{fmtDays(daysSince(r.host.last))}</td>
              {/if}
              {#if anyParts && !mergeParts}<td class="text-right px-2 tabular-nums whitespace-nowrap text-matcha-deep">{r.part.n || ""}</td>{/if}
              <td class="text-right px-2 tabular-nums whitespace-nowrap text-stone-400">{r.other.n || ""}</td>
            </tr>
          {/each}
        {/if}
      {/each}
    </tbody>
  </table>
  </div>

{:else if tab === "interval"}
  <div class="flex gap-4 mb-2 text-sm items-center">
    <label class="flex items-center gap-1">
      <input type="checkbox" bind:checked={seasonOnly} />
      {t("stats.seasonOnly", { season: t("stats.hearth." + season) })}
    </label>
    <span class="text-xs text-stone-400">{t("stats.intervalHelp")}</span>
  </div>
  {#if stale.length === 0}
    <p class="text-stone-500">{t("stats.noData")}</p>
  {:else}
    <table class="text-sm max-w-3xl w-full">
      <thead class="text-xs text-stone-500">
        <tr class="border-b border-line">
          <th class="text-left py-1 font-normal">{t("temae.temae")}</th>
          <th class="text-right py-1 font-normal px-2 whitespace-nowrap">{t("stats.last")}</th>
          <th class="text-right py-1 font-normal px-2 whitespace-nowrap">{t("stats.ago")}</th>
          <th class="text-right py-1 font-normal px-2 whitespace-nowrap">{t("stats.asHost")}</th>
        </tr>
      </thead>
      <tbody>
        {#each stale as r (r.stat.temae.id)}
          <tr class="border-b border-line/60" class:text-clay={r.days != null && r.days > 365}>
            <td class="py-1 px-1">{term(r.stat.temae)}{#if r.n === 1}<span class="ml-1 text-[10px] rounded px-1 bg-stone-100 text-stone-500">{t("stats.once")}</span>{/if}</td>
            <td class="text-right px-2 tabular-nums whitespace-nowrap">{r.last ?? ""}</td>
            <td class="text-right px-2 tabular-nums whitespace-nowrap">{fmtDays(r.days)}</td>
            <td class="text-right px-2 tabular-nums whitespace-nowrap text-stone-500">{r.n}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}

{:else if tab === "timeline"}
  <label class="text-sm flex items-center gap-1 mb-2"><input type="checkbox" bind:checked={includeOther} />{t("stats.includeOther")}</label>
  <Timeline rows={monthly} {includeOther} {sessionDates} />

{:else if tab === "cross"}
  <div class="flex gap-3 items-center mb-3 text-sm flex-wrap">
    <label class="flex items-center gap-1">{t("stats.rows")}
      <select class="field w-auto" bind:value={rowAxis}>{#each axes as a}<option value={a}>{t("stats.axis." + a)}</option>{/each}</select></label>
    <label class="flex items-center gap-1">{t("stats.cols")}
      <select class="field w-auto" bind:value={colAxis}>{#each axes as a}<option value={a}>{t("stats.axis." + a)}</option>{/each}</select></label>
    <button class="btn py-0.5" onclick={() => { const r = rowAxis; rowAxis = colAxis; colAxis = r; }} title="swap">⇄</button>
    <label class="flex items-center gap-1"><input type="checkbox" bind:checked={crossHostOnly} />{t("stats.hostOnly")}</label>
  </div>
  <CrossTable cells={cross} {rowAxis} {colAxis} />

{:else if tab === "people"}
  <div class="flex gap-1 mb-3">
    {#each dims as d}
      <button class="btn py-0.5" class:bg-stone-200={dim === d} onclick={() => (dim = d)}>{t("stats.dim." + d)}</button>
    {/each}
  </div>
  <p class="text-xs text-stone-400 mb-2">{t("stats.dimHelp." + dim)}</p>
  {#if by.length === 0}
    <p class="text-stone-500">{t("stats.noData")}</p>
  {:else}
    <table class="text-sm max-w-3xl w-full">
      <thead class="text-xs text-stone-500"><tr class="border-b border-line">
        <th class="text-left py-1 font-normal">{t("stats.dim." + dim)}</th>
        <th class="text-right py-1 px-2 font-normal">{t("stats.sessionsLabel")}</th>
        {#if dim !== "host"}<th class="text-right py-1 px-2 font-normal">{t("stats.asHost")}</th>{/if}
        {#if dim !== "with"}<th class="text-right py-1 px-2 font-normal">{t("stats.asOther")}</th>{/if}
        <th class="text-right py-1 px-2 font-normal">{t("stats.first")}</th>
        <th class="text-right py-1 px-2 font-normal">{t("stats.last")}</th>
      </tr></thead>
      <tbody>
        {#each by as r (r.key)}
          <tr class="border-b border-line/60">
            <td class="py-1">{keyLabel(r.key)}</td>
            <td class="text-right px-2 tabular-nums whitespace-nowrap">{r.n_sessions}</td>
            {#if dim !== "host"}<td class="text-right px-2 tabular-nums whitespace-nowrap font-medium">{r.n_host || ""}</td>{/if}
            {#if dim !== "with"}<td class="text-right px-2 tabular-nums whitespace-nowrap text-stone-400">{r.n_other || ""}</td>{/if}
            <td class="text-right px-2 tabular-nums whitespace-nowrap text-stone-500">{r.first_date ?? ""}</td>
            <td class="text-right px-2 tabular-nums whitespace-nowrap text-stone-500">{r.last_date ?? ""}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}

{:else if tab === "events"}
  <p class="text-xs text-stone-400 mb-2">{t("stats.eventsHelp")}</p>
  {#if events.length === 0}
    <p class="text-stone-500">{t("stats.noData")}</p>
  {:else}
    {#snippet evTable(title: string, rows: { label: string; practice: number; real: number; last: string }[])}
      <table class="text-sm max-w-xl w-full mb-6">
        <thead class="text-xs text-stone-500"><tr class="border-b border-line">
          <th class="text-left py-1 font-normal">{title}</th>
          <th class="text-right py-1 px-2 font-normal">{t("stats.practiceCol")}</th>
          <th class="text-right py-1 px-2 font-normal">{t("stats.realCol")}</th>
          <th class="text-right py-1 px-2 font-normal">{t("stats.total")}</th>
          <th class="text-right py-1 px-2 font-normal">{t("stats.last")}</th>
        </tr></thead>
        <tbody>
          {#each rows as r (r.label)}
            <tr class="border-b border-line/60">
              <td class="py-1">{r.label}</td>
              <td class="text-right px-2 tabular-nums">{r.practice || ""}</td>
              <td class="text-right px-2 tabular-nums font-medium">{r.real || ""}</td>
              <td class="text-right px-2 tabular-nums text-stone-500">{r.practice + r.real}</td>
              <td class="text-right px-2 tabular-nums text-stone-500">{r.last}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/snippet}
    {@render evTable(t("stats.byForm"), byForm.map((x) => ({ label: t("session.form." + x.form), practice: x.practice, real: x.real, last: x.last })))}
    {#if byKind.length}
      {@render evTable(t("stats.byKind"), byKind.map((x) => ({ label: `${t("session.form." + x.form)} › ${x.kind ? (x.kind === "?" ? t("value.unknown") : term(get(x.kind)) || x.kind) : t("value.unset")}`, practice: x.practice, real: x.real, last: x.last })))}
    {/if}
    {#if byRole.length}
      {@render evTable(t("stats.myRoleAtEvents"), byRole.map((x) => ({ label: t("role." + x.role), practice: x.practice, real: x.real, last: x.last })))}
    {/if}
  {/if}
{/if}
