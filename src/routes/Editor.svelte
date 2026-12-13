<script lang="ts">
  // Record editor: the event (date, form, place, teacher; at 茶事・茶会 my role and the
  // roster, at lessons who was there) and one card per temae. The card's 亭主 / 自分 fields
  // edit its participants (v0.9: everyone, me included, is a participant of the row);
  // "Details" shows the axes, the participants with 役, the 内訳, utensils and notes.
  import { onMount } from "svelte";
  import { api } from "$lib/api";
  import { t, term, axisLabel } from "$lib/i18n.svelte";
  import { active, ranked, get, teachers, vocab, eventKinds, mainTemae, tanaChoices, switchForTana, isTanaSwitcher, procedureForTana } from "$lib/vocab.svelte";
  import { setDraft, takeDraft } from "$lib/draft.svelte";
  import { syncSoon } from "$lib/sync.svelte";
  import { emptySession, emptyTemae, UNKNOWN, NONE, SESSION_FORMS, MY_ROLES, ROSTER_ROLES, PEOPLE_FORMAT } from "$lib/types";
  import type { Session, SessionPerson, Temae, MyRole, SessionRole } from "$lib/types";
  import { isEvent, inherited as inheritedOf, quickHost, quickMine, setHost as setHostOf, setMine, addPartsForTsukimono, selfRow, hostRow } from "$lib/people";
  import TemaeExtras from "./TemaeExtras.svelte";
  import PersonWhere from "./PersonWhere.svelte";
  import TemaePicker from "./TemaePicker.svelte";
  import PhotoStrip from "./PhotoStrip.svelte";

  let { id }: { id: number | null } = $props();

  let s = $state<Session>(emptySession());
  let loading = $state(true);
  let saving = $state(false);
  let err = $state<string | null>(null);
  let info = $state<string | null>(null);
  let open = $state<Record<number, boolean>>({});
  let showRoster = $state(false);

  onMount(async () => {
    if (id != null) {
      const got = await api.sessionGet(id);
      if (got) s = got;
    } else {
      const draft = takeDraft();
      if (draft) { s = draft; info = t("session.duplicated"); }
      else s.temae = [emptyTemae()];
    }
    showRoster = s.form === "chaji" || s.form === "chakai" || roster().length > 0;
    loading = false;
  });

  function isKagetsu(tm: Temae): boolean {
    const cat = (get(tm.temae_id)?.meta as { category?: string } | null)?.category ?? "";
    return cat === "kagetsu" || cat.endsWith(".kagetsu");
  }
  /** a 七事式 (or anything with 付物 / a 内訳): the card shows the 内訳 */
  function isShiki(tm: Temae): boolean {
    const cat = (get(tm.temae_id)?.meta as { category?: string } | null)?.category ?? "";
    return ["shichijishiki", "kagetsu", "shaza"].includes(cat) || tm.tsukimono.length > 0 || tm.parts.length > 0;
  }
  const event = $derived(isEvent(s.form));

  // people and places: most-recently-used first (self always on top)
  const persons = $derived.by(() => {
    const r = ranked("person");
    const me = r.find((p) => p.id === vocab.selfId);
    return me ? [me, ...r.filter((p) => p.id !== vocab.selfId)] : r;
  });
  const others = $derived(persons.filter((p) => p.id !== vocab.selfId));
  const places = $derived(ranked("place"));
  const tanas = $derived(active("tana"));
  const hearths = $derived(active("hearth"));
  const kinds = $derived(s.form === "chaji" || s.form === "chakai" ? eventKinds(s.form) : []);

  const teacherFromSession = $derived(s.persons.find((p) => p.role === "teacher")?.person_id ?? null);
  /** roster = session persons other than teachers */
  const roster = () => s.persons.filter((p) => p.role !== "teacher");
  /** what a row without its own participants inherits (茶事・茶会 only) */
  const inherited = $derived(event ? inheritedOf(s, vocab.selfId) : []);
  /** who was there (lessons): candidates for the rows' participants */
  const members = $derived(s.persons.filter((p) => p.role === "member"));
  const selfIsGuest = $derived(s.my_role === "kyaku" || s.my_role === "shokyaku" || s.my_role === "tsume");

  async function pickTemae(tm: Temae, chosen: string) {
    if (!chosen) { tm.temae_id = null; tm.temae_alias_id = null; return; }
    const r = await api.resolveTemae(chosen);
    tm.temae_id = r.temae_id;
    tm.temae_alias_id = r.temae_alias_id;
    // shelf: a shelf procedure keeps only a shelf it is done with; 平点前 drops a shelf that
    // belongs to a shelf procedure (otherwise saving would turn it back into that procedure)
    const choices = tanaChoices(r.temae_id);
    if (choices) {
      if (!tm.tana_id || !choices.some((x) => x.id === tm.tana_id)) tm.tana_id = r.axes.tana ?? null;
    } else if (isTanaSwitcher(r.temae_id) && procedureForTana(tm.tana_id)) {
      tm.tana_id = r.axes.tana ?? null;
    }
    switched[s.temae.indexOf(tm)] = null;
    // prefill axes only where the user hasn't set anything yet
    if (r.axes.tea && !tm.tea) tm.tea = r.axes.tea;
    if (r.axes.tana && !tm.tana_id) tm.tana_id = r.axes.tana;
    if (r.axes.hearth && !tm.hearth) tm.hearth = r.axes.hearth;
    if (r.axes.katte && !tm.katte) tm.katte = r.axes.katte;
    if (r.axes.room && !tm.room) tm.room = r.axes.room;
    if (!tm.katte) tm.katte = "jun";
    if (r.axes.tsukimono && tm.tsukimono.length === 0) tm.tsukimono = [...r.axes.tsukimono];
    addPartsForTsukimono(tm, (id) => !!get(id));
    if (!tm.hearth) tm.hearth = seasonHearth(s.date);
    setHearth(tm, tm.hearth);
  }

  const choicesFor = (tm: Temae) => tanaChoices(mainTemae(tm.temae_id, tm.temae_alias_id));

  /** Shelf chosen: 平点前 with a shelf of a shelf procedure becomes that procedure. */
  let switched = $state<Record<number, string | null>>({});
  function setTana(tm: Temae, tanaId: string | null) {
    tm.tana_id = tanaId;
    const sw = switchForTana(tm.temae_id, tm.temae_alias_id, tanaId);
    if (sw) {
      tm.temae_id = sw.temae_id;
      tm.temae_alias_id = sw.temae_alias_id;
      switched[s.temae.indexOf(tm)] = term(get(sw.temae_alias_id ?? sw.temae_id));
    }
  }

  /** 炉 → 炉の切り方 (default 四畳半切); other hearths have none. */
  function setHearth(tm: Temae, h: string | null) {
    tm.hearth = h;
    if (h && RO_HEARTHS.includes(h)) { if (!tm.ro_kiri) tm.ro_kiri = "yojohan"; }
    else if (h && h !== UNKNOWN) tm.ro_kiri = null;
  }

  function seasonHearth(date: string | null): string | null {
    if (!date) return null;
    const m = Number(date.slice(5, 7));
    return m >= 5 && m <= 10 ? "furo" : "ro";
  }

  /** 亭主 / 自分 quick fields: they edit the row's participants (people.ts). */
  function setHost(tm: Temae, hostId: string) {
    setHostOf(s, tm, hostId, vocab.selfId);
    if (hostId && hostId !== vocab.selfId && !selfRow(tm, vocab.selfId) && s.my_role && s.my_role !== "teishu") setMine(s, tm, s.my_role, vocab.selfId);
  }
  function setMyRole(tm: Temae, role: MyRole | "") {
    setMine(s, tm, role, vocab.selfId);
  }
  function nextSeat(list: { seat: number | null }[], mine: number | null): number {
    const used = new Set<number>(list.map((p) => p.seat).filter((x): x is number => x != null));
    if (mine != null) used.add(mine);
    let n = 1;
    while (used.has(n)) n++;
    return n;
  }

  /** My role for the whole event (茶事・茶会); rows without participants of their own follow it. */
  function setSessionMyRole(role: MyRole | null) {
    s.my_role = role;
    if (role === "shokyaku") s.my_seat = 1;
    else if (role === "kyaku" || role === "tsume") { if (s.my_seat == null || s.my_seat === 1) s.my_seat = nextSeat(roster(), null); }
    else s.my_seat = null;
  }

  /** Switching between an event (roster with roles, inherited) and a lesson (who was there). */
  function setForm(form: Session["form"]) {
    const wasEvent = isEvent(s.form);
    if (wasEvent && !isEvent(form)) {
      // rows keep what they inherited; the roster becomes a list of who was there
      for (const tm of s.temae) if (!tm.persons.length) tm.persons = inheritedOf(s, vocab.selfId);
      for (const p of s.persons) if (p.role !== "teacher") { p.role = "member"; p.seat = null; p.yaku = []; }
      s.my_role = null; s.my_seat = null;
    }
    s.form = form;
    if (!isEvent(form)) s.event_kind = null;
    else showRoster = true;
  }

  function setTeacher(personId: string) {
    s.persons = s.persons.filter((p) => p.role !== "teacher");
    if (personId) s.persons.unshift({ person_id: personId, name_free: null, role: "teacher", seat: null, yaku: [], role_note: null });
  }

  function addRosterPerson() {
    if (!event) { s.persons.push({ person_id: null, name_free: null, role: "member", seat: null, yaku: [], role_note: null }); return; }
    const guests = roster().filter((p) => p.role === "guest");
    s.persons.push({ person_id: null, name_free: null, role: "guest", seat: nextSeat(guests, selfIsGuest ? s.my_seat : null), yaku: [], role_note: null });
  }
  function setRosterRole(p: SessionPerson, role: SessionRole) {
    p.role = role;
    if (role !== "guest") { p.seat = null; p.yaku = p.yaku.filter((y) => y !== "tsume" && y !== "shokyaku"); }
  }
  function setRosterTsume(p: SessionPerson, on: boolean) {
    p.yaku = on ? [...p.yaku.filter((y) => y !== "tsume"), "tsume"] : p.yaku.filter((y) => y !== "tsume");
  }
  function moveRoster(p: SessionPerson, d: number) {
    const i = s.persons.indexOf(p), j = i + d;
    if (j < 0 || j >= s.persons.length || s.persons[j].role === "teacher") return;
    [s.persons[i], s.persons[j]] = [s.persons[j], s.persons[i]];
  }

  function addTemae() {
    const last = s.temae[s.temae.length - 1];
    const tm = emptyTemae();
    if (last) { tm.hearth = last.hearth; tm.teacher_id = last.teacher_id; }
    // at an event a new row follows the event (inherits); at a lesson it starts with the
    // previous row's host and my stance (seat and 役 are per row)
    if (!event && last) {
      const h = hostRow(last), me = selfRow(last, vocab.selfId);
      if (me) tm.persons.push({ ...me, seat: me.role === "kyaku" ? me.seat : null, yaku: me.yaku.filter((y) => y === "shokyaku" || y === "tsume"), role_note: null });
      if (h && h !== me) tm.persons.push({ ...h, yaku: [], role_note: null });
    }
    s.temae.push(tm);
  }

  /** The same row once more (e.g. the same 七事式 with roles changed). */
  function duplicateTemae(i: number) {
    const copy: Temae = JSON.parse(JSON.stringify($state.snapshot(s.temae[i])));
    copy.id = null;
    s.temae.splice(i + 1, 0, copy);
    open[i + 1] = true;
  }

  async function save() {
    saving = true; err = null;
    try {
      await api.sessionSave({ ...$state.snapshot(s), format: PEOPLE_FORMAT });
      syncSoon();
      location.hash = "#/";
    } catch (e) {
      err = String(e);
    } finally {
      saving = false;
    }
  }

  async function remove() {
    if (s.id == null) return;
    await api.sessionDelete(s.id);
    syncSoon();
    location.hash = "#/";
  }

  /** New record with everything but the ids and the date. */
  function duplicate() {
    const copy: Session = JSON.parse(JSON.stringify($state.snapshot(s)));
    copy.id = null;
    copy.date = new Date().toISOString().slice(0, 10);
    for (const tm of copy.temae) { tm.id = null; tm.note = null; }
    copy.note = null;
    setDraft(copy);
    location.hash = "#/new";
  }

  const teas = ["koicha", "usucha", "tsuzuki", NONE, UNKNOWN];
  const kattes = ["jun", "gyaku", UNKNOWN];
  const roKiris = ["yojohan", "sumiro", "mukogiri", "daimegiri", UNKNOWN];
  const RO_HEARTHS = ["ro", "tsurigama", "sukigi"];
  const rooms = ["koma", "yojohan", "hiroma", UNKNOWN];
</script>

{#if loading}
  <p class="text-stone-500">{t("common.loading")}</p>
{:else}
<div class="max-w-3xl flex flex-col gap-4">
  {#if info}<div class="text-sm text-matcha-deep">{info}</div>{/if}
  <div class="card flex flex-col gap-3">
    <div class="grid grid-cols-[auto_1fr] md:grid-cols-[auto_1fr_auto_1fr] gap-x-4 gap-y-2 items-center">
      <span class="label">{t("session.date")}</span>
      <span class="flex gap-2">
        <input type="date" class="field" bind:value={s.date} disabled={s.date_prec === "unknown"} />
        <select class="field w-auto" bind:value={s.date_prec}>
          {#each ["day", "month", "year", "unknown"] as p}<option value={p}>{t("session.datePrec." + p)}</option>{/each}
        </select>
      </span>
      <span class="label" title={t("session.formHelp")}>{t("session.form")}</span>
      <span class="flex gap-2 items-center flex-wrap">
        <select class="field w-auto" value={s.form} onchange={(e) => setForm(e.currentTarget.value as Session["form"])} title={t("session.formHelp")}>
          {#each SESSION_FORMS as f}<option value={f}>{t("session.form." + f)}</option>{/each}
        </select>
        {#if s.form === "chaji" || s.form === "chakai"}
          <select class="field" bind:value={s.event_kind}>
            <option value={null}>— {t("session.eventKind")} —</option>
            {#each kinds as k}<option value={k.id}>{term(k)}</option>{/each}
            <option value={UNKNOWN}>{t("value.unknown")}</option>
          </select>
        {/if}
        <label class="text-sm flex items-center gap-1 whitespace-nowrap" title={t("session.practiceHelp")}>
          <input type="checkbox" bind:checked={s.practice} />{t("session.practice")}
        </label>
      </span>

      <span class="label">{t("session.place")}</span>
      <span class="flex gap-3 items-center">
        <select class="field" bind:value={s.place_id}>
          <option value={null}>—</option>
          {#each places as p}<option value={p.id}>{term(p)}</option>{/each}
        </select>
        <label class="text-sm flex items-center gap-1 whitespace-nowrap"><input type="checkbox" bind:checked={s.online} />{t("session.online")}</label>
      </span>
      <span class="label">{t("session.teacher")}</span>
      <select class="field" value={teacherFromSession ?? ""} onchange={(e) => setTeacher(e.currentTarget.value)}>
        <option value="">—</option>
        {#each teachers() as p}<option value={p.id}>{term(p)}</option>{/each}
      </select>

      {#if event}
        <span class="label">{t("session.myRole")}</span>
        <span class="flex gap-2 items-center">
          <select class="field w-auto" value={s.my_role ?? ""} onchange={(e) => setSessionMyRole((e.currentTarget.value || null) as MyRole | null)}>
            <option value="">—</option>
            {#each MY_ROLES as r}<option value={r}>{t("role." + r)}</option>{/each}
          </select>
          <input type="number" min="1" class="field w-16" placeholder="#" bind:value={s.my_seat} disabled={!selfIsGuest} title={t("temae.mySeat")} />
        </span>
      {:else}
        <span></span><span></span>
      {/if}
      <span></span>
      <span class="flex justify-end">
        {#if !showRoster}
          <button class="btn py-0.5 text-xs" onclick={() => (showRoster = true)}>＋ {t(event ? "session.roster" : "session.members")}</button>
        {/if}
      </span>

      <span class="label">{t("session.note")}</span>
      <textarea class="field md:col-span-3 resize-y" rows="2" bind:value={s.note}></textarea>
    </div>

    {#if showRoster}
      <div class="pt-2 border-t border-line">
        <div class="flex items-center gap-3 mb-1">
          <span class="label mb-0 whitespace-nowrap">{t(event ? "session.roster" : "session.members")}</span>
          <span class="text-[11px] text-stone-400 hidden md:inline">{t(event ? "session.rosterHelp" : "session.membersHelp")}</span>
          <span class="grow"></span>
          <button class="btn py-0.5 text-xs" onclick={addRosterPerson}>＋ {t("session.addPerson")}</button>
        </div>
        <p class="text-[11px] text-stone-400 mb-1 md:hidden">{t(event ? "session.rosterHelp" : "session.membersHelp")}</p>
        {#if !event}
          <div class="flex flex-wrap gap-2">
            {#each s.persons as p, i (i)}
              {#if p.role !== "teacher"}
                <span class="flex gap-1 items-center border border-line rounded-md px-1 py-0.5">
                  <select class="field py-0.5 w-auto" bind:value={p.person_id}>
                    <option value={null}>—</option>
                    {#each others as v}<option value={v.id}>{term(v)}</option>{/each}
                  </select>
                  {#if !p.person_id}<input class="field py-0.5 w-28" placeholder={t("temae.nameFree")} bind:value={p.name_free} />{/if}
                  <PersonWhere {p} session={s} isSelf={p.person_id === vocab.selfId} cls="w-40" />
                  <button class="px-1 text-stone-400 hover:text-red-600" onclick={() => s.persons.splice(i, 1)}>×</button>
                </span>
              {/if}
            {/each}
          </div>
        {/if}
        {#each s.persons as p, i (i)}
          {#if event && p.role !== "teacher"}
            <div class="person-row">
              <input type="number" min="1" class="field py-0.5 order-1 md:order-none" placeholder="#" bind:value={p.seat} disabled={p.role !== "guest"} title={t("temae.seat")} />
              <select class="field py-0.5 order-2 md:order-none" bind:value={p.person_id}>
                <option value={null}>—</option>
                {#each others as v}<option value={v.id}>{term(v)}</option>{/each}
              </select>
              <input class="field py-0.5 order-5 md:order-none col-span-2 md:col-span-1" placeholder={t("temae.nameFree")} bind:value={p.name_free} />
              <select class="field py-0.5 order-3 md:order-none" value={p.role} onchange={(e) => setRosterRole(p, e.currentTarget.value as SessionRole)}>
                {#each [...ROSTER_ROLES, "member"] as r}<option value={r}>{t("role." + r)}</option>{/each}
              </select>
              <label class="text-xs flex items-center gap-1 whitespace-nowrap order-4 md:order-none"><input type="checkbox" checked={p.yaku.includes("tsume")} onchange={(e) => setRosterTsume(p, e.currentTarget.checked)} disabled={p.role !== "guest"} />{t("temae.isLast")}</label>
              <input class="field py-0.5 order-6 md:order-none" placeholder={t("temae.roleNote")} bind:value={p.role_note} />
              <PersonWhere {p} session={s} isSelf={p.person_id === vocab.selfId} cls="order-8 md:order-none col-span-2 md:col-span-1" />
              <span class="flex gap-0.5 text-stone-400 order-7 md:order-none">
                <button class="px-1 hover:text-ink" onclick={() => moveRoster(p, -1)} title="↑">↑</button>
                <button class="px-1 hover:text-ink" onclick={() => moveRoster(p, 1)} title="↓">↓</button>
                <button class="px-1 hover:text-red-600" onclick={() => s.persons.splice(i, 1)}>×</button>
              </span>
            </div>
          {/if}
        {/each}
      </div>
    {/if}
  </div>

  {#each s.temae as tm, i (i)}
    <div class="card flex flex-col gap-2">
      <div class="grid grid-cols-[1fr_auto] md:grid-cols-[1fr_1fr_auto_auto] gap-2 items-end">
        <label class="col-span-2 md:col-span-1">
          <div class="label">{t("temae.temae")}</div>
          <TemaePicker value={tm.temae_alias_id ?? tm.temae_id ? "temae:" + (tm.temae_alias_id ?? tm.temae_id) : ""}
                       onchange={(v) => pickTemae(tm, v.replace(/^temae:/, ""))} />
        </label>
        <label class="col-span-2 md:col-span-1">
          <div class="label">{t("temae.host")}</div>
          <select class="field" value={quickHost(s, tm, vocab.selfId)} onchange={(e) => setHost(tm, e.currentTarget.value)}>
            <option value="">—</option>
            {#each persons as p}<option value={p.id}>{term(p)}</option>{/each}
          </select>
        </label>
        <label>
          <div class="label">{t("temae.myRole")}</div>
          <select class="field" value={quickMine(s, tm, vocab.selfId)} onchange={(e) => setMyRole(tm, e.currentTarget.value as MyRole | "")}>
            <option value="">—</option>
            {#each MY_ROLES.filter((r) => r !== "-") as r}<option value={r}>{t("role." + r)}</option>{/each}
          </select>
        </label>
        <button class="btn" onclick={() => (open[i] = !open[i])}>{t("temae.details")} {open[i] ? "▴" : "▾"}</button>
      </div>

      {#if open[i]}
        <div class="grid grid-cols-2 md:grid-cols-4 gap-2 pt-2 border-t border-line">
          <label><div class="label">{t("temae.hearth")}</div>
            <select class="field" value={tm.hearth} onchange={(e) => setHearth(tm, e.currentTarget.value || null)}>
              <option value="">—</option>
              {#each hearths as h}<option value={h.id.replace("hearth.", "")}>{term(h)}</option>{/each}
              <option value={UNKNOWN}>{t("value.unknown")}</option>
            </select></label>
          {#if tm.hearth && RO_HEARTHS.includes(tm.hearth)}
            <label><div class="label">{t("temae.roKiri")}</div>
              <select class="field" bind:value={tm.ro_kiri}>
                {#each roKiris as x}<option value={x}>{axisLabel("ro_kiri", x)}</option>{/each}
              </select></label>
          {/if}
          <label><div class="label">{t("temae.tea")}</div>
            <select class="field" bind:value={tm.tea}>
              <option value={null}>—</option>
              {#each teas as x}<option value={x}>{axisLabel("tea", x)}</option>{/each}
            </select></label>
          <label><div class="label">{t("temae.tana")}</div>
            <select class="field" value={tm.tana_id ?? ""} onchange={(e) => setTana(tm, e.currentTarget.value || null)}>
              <option value="">—</option>
              {#if !choicesFor(tm)}<option value={NONE}>{axisLabel("tana", NONE)}</option>{/if}
              <option value={UNKNOWN}>{t("value.unknown")}</option>
              {#each choicesFor(tm) ?? tanas as x}<option value={x.id}>{x.parent_id && !choicesFor(tm) ? "　" : ""}{term(x)}</option>{/each}
            </select>
            {#if switched[i]}<div class="text-[11px] text-matcha-deep mt-0.5">{t("temae.switchedTo", { name: switched[i] ?? "" })}</div>{/if}
          </label>
          <label><div class="label">{t("temae.katte")}</div>
            <select class="field" bind:value={tm.katte}>
              <option value={null}>—</option>
              {#each kattes as x}<option value={x}>{axisLabel("katte", x)}</option>{/each}
            </select></label>
          <label><div class="label">{t("temae.room")}</div>
            <select class="field" bind:value={tm.room}>
              <option value={null}>—</option>
              {#each rooms as x}<option value={x}>{axisLabel("room", x)}</option>{/each}
            </select></label>
          <label><div class="label">{t("session.teacher")}</div>
            <select class="field" bind:value={tm.teacher_id}>
              <option value={null}>—</option>
              {#each teachers() as p}<option value={p.id}>{term(p)}</option>{/each}
            </select></label>
          <label><div class="label">{t("temae.time")}</div>
            <input type="time" class="field" bind:value={tm.time} /></label>
          <label class="col-span-2 md:col-span-4"><div class="label">{t("temae.note")}</div>
            <textarea class="field min-h-16 resize-y" rows="3" bind:value={tm.note} placeholder={t("temae.notePlaceholder")}></textarea></label>
          <TemaeExtras temae={tm} session={s} isKagetsu={isKagetsu(tm)} isShiki={isShiki(tm)} {inherited} {members} />
        </div>
      {/if}
      <div class="flex justify-end gap-4">
        <button class="text-xs text-stone-400 hover:text-ink" onclick={() => duplicateTemae(i)} title={t("temae.duplicateHelp")}>{t("temae.duplicate")}</button>
        <button class="text-xs text-stone-400 hover:text-red-600" onclick={() => s.temae.splice(i, 1)}>{t("common.delete")}</button>
      </div>
    </div>
  {/each}

  <button class="btn self-start" onclick={addTemae}>{t("temae.add")}</button>

  <div class="card">
    {#if s.id != null}
      <PhotoStrip sessionId={s.id} />
    {:else}
      <span class="label mb-0">{t("photo.title")}</span>
      <p class="text-xs text-stone-400">{t("photo.saveFirst")}</p>
    {/if}
  </div>

  {#if err}<div class="text-red-700 text-sm">{err}</div>{/if}
  <div class="flex gap-2 justify-end items-center">
    {#if s.id != null}
      <button class="btn text-red-700" onclick={remove}>{t("common.delete")}</button>
      <button class="btn" onclick={duplicate} title={t("session.duplicateHelp")}>{t("session.duplicate")}</button>
    {/if}
    <span class="grow"></span>
    <a href="#/" class="btn">{t("common.cancel")}</a>
    <button class="btn btn-primary" onclick={save} disabled={saving}>{t("common.save")}</button>
  </div>
</div>
{/if}
