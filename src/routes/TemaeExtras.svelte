<script lang="ts">
  // One temae row's 付物, participants (everyone, me included, with stance, seat and 役),
  // 内訳 (procedures done inside a 七事式 and who did them) and utensils. Loose by design:
  // every field is optional and seats can be partially filled.
  import { t, term } from "$lib/i18n.svelte";
  import { ranked, toolGroups, vocab, get } from "$lib/vocab.svelte";
  import { TSUKIMONO, TEMAE_ROLES, YAKU_FIXED, YAKU_SUGGEST, type Temae, type Session, type TemaePerson, type SessionPerson, type TemaePart } from "$lib/types";
  import { cleanYaku, effective, nextSeat, warnings, addPartsForTsukimono, part, isEvent } from "$lib/people";
  import TemaePicker from "./TemaePicker.svelte";
  import PersonWhere from "./PersonWhere.svelte";

  let { temae, session, isKagetsu, isShiki, inherited = [], members = [] }: {
    temae: Temae; session: Session; isKagetsu: boolean; isShiki: boolean; inherited?: TemaePerson[]; members?: SessionPerson[];
  } = $props();

  /** at 茶事・茶会: no rows of its own → shows (and statistics use) the event's participants */
  const inherits = $derived(temae.persons.length === 0 && isEvent(session.form));
  function makeOwn() {
    temae.persons = inherited.map((p) => ({ ...p, yaku: [...p.yaku] }));
    if (temae.persons.length === 0) addPerson();
  }

  // self first, then most recently used
  const persons = $derived.by(() => {
    const r = ranked("person");
    const me = r.find((p) => p.id === vocab.selfId);
    return me ? [me, ...r.filter((p) => p.id !== vocab.selfId)] : r;
  });
  const groups = $derived(toolGroups());
  const warn = $derived(warnings(temae, vocab.selfId));

  function addPerson(from: Partial<TemaePerson> = {}) {
    // 七事式: roles are often not fixed or not recorded → 参加 (一座) by default
    const role: TemaePerson["role"] = isShiki ? "za" : "kyaku";
    const p: TemaePerson = { person_id: null, name_free: null, role, seat: nextSeat(temae.persons), yaku: [], role_note: null, online: false, ...from };
    if (p.role !== "kyaku") p.seat = null;
    temae.persons.push(p);
  }
  /** lessons: add someone from "who was there" */
  function addMember(i: string) {
    const m = members[Number(i)];
    if (m) addPerson({ person_id: m.person_id, name_free: m.name_free });
  }
  function setRole(p: TemaePerson, role: TemaePerson["role"]) {
    p.role = role;
    if (role === "kyaku") { if (p.seat == null) p.seat = nextSeat(temae.persons.filter((x) => x !== p)); }
    else { p.seat = null; p.yaku = p.yaku.filter((y) => y !== "shokyaku" && y !== "tsume"); }
  }
  function move(i: number, d: number) {
    const j = i + d;
    if (j < 0 || j >= temae.persons.length) return;
    [temae.persons[i], temae.persons[j]] = [temae.persons[j], temae.persons[i]];
  }

  // 役
  const yakuLabel = (y: string) => ((YAKU_FIXED as readonly string[]).includes(y) ? t("yaku." + y) : y);
  const yakuOptions = $derived([...YAKU_FIXED.map((y) => t("yaku." + y)), ...YAKU_SUGGEST]);
  function addYaku(p: TemaePerson, v: string) {
    p.yaku = cleanYaku([...p.yaku, ...v.split(/[、,\s]+/)]);
  }
  function removeYaku(p: TemaePerson, y: string) {
    p.yaku = p.yaku.filter((x) => x !== y);
  }
  /** procedures with a 貴人 seat (貴人点, 貴人清次 …): offer the missing seats */
  const kininKind = $derived.by(() => {
    const a = get(temae.temae_alias_id)?.meta as { modifiers?: { kinin?: string } } | null;
    const m = get(temae.temae_id)?.meta as { defaults?: { kinin?: string } } | null;
    return a?.modifiers?.kinin ?? m?.defaults?.kinin ?? null;
  });
  const eff = $derived(effective(session, temae, vocab.selfId));
  const missingSeats = $derived.by(() => {
    if (!kininKind || kininKind === "-") return [] as string[];
    const want = kininKind === "kiyotsugu" ? ["kinin", "kiyotsugu"] : ["kinin"];
    return want.filter((y) => !eff.some((p) => p.yaku.includes(y)));
  });
  function addSeat(y: string) {
    if (inherits) makeOwn();
    addPerson({ yaku: [y] });
  }

  // 付物 and 内訳
  function toggleTsukimono(k: string) {
    const i = temae.tsukimono.indexOf(k);
    if (i >= 0) temae.tsukimono.splice(i, 1); else temae.tsukimono.push(k);
    addPartsForTsukimono(temae, (id) => !!get(id));
  }
  /** who did a 内訳 line: "p:<person>", "f:<free name>", "r:<role>" or "" */
  function whoValue(x: TemaePart): string {
    if (x.person_id) return "p:" + x.person_id;
    if (x.name_free) return "f:" + x.name_free;
    if (x.by_role) return "r:" + x.by_role;
    return "";
  }
  function setWho(x: TemaePart, v: string) {
    x.person_id = v.startsWith("p:") ? v.slice(2) : null;
    x.name_free = v.startsWith("f:") ? v.slice(2) : null;
    x.by_role = v.startsWith("r:") ? v.slice(2) : null;
  }
  const whoChoices = $derived.by(() => {
    const out: { v: string; label: string }[] = [];
    for (const p of eff) {
      const n = p.person_id ? term(get(p.person_id)) : p.name_free;
      if (!n) continue;
      const v = p.person_id ? "p:" + p.person_id : "f:" + p.name_free;
      if (!out.some((o) => o.v === v)) out.push({ v, label: `${n}（${t("role." + p.role)}）` });
    }
    return out;
  });

  // 道具
  function addTool(toolId: string | null = null) {
    temae.tools.push({ tool_id: toolId, name_free: null, external_ref: null });
    // 名物茶入 etc. come with their own 仕覆: add the paired utensil too
    const pair = toolId ? (vocab.byId[toolId]?.meta as { paired_with?: string } | null)?.paired_with : null;
    if (pair && !temae.tools.some((x) => x.tool_id === pair)) {
      temae.tools.push({ tool_id: pair, name_free: null, external_ref: null });
    }
  }
  function toolNote(id: string | null): string | undefined {
    return id ? ((vocab.byId[id]?.meta as { note?: string } | null)?.note ?? undefined) : undefined;
  }
</script>

<!-- 付物 -->
<div class="col-span-2 md:col-span-4 flex flex-wrap gap-x-4 gap-y-1 items-center pt-1">
  <span class="label mb-0">{t("temae.tsukimono")}{#if !isKagetsu}<span class="text-stone-300"> ({t("temae.kagetsuOnly")})</span>{/if}</span>
  {#each TSUKIMONO as k}
    <label class="text-sm flex items-center gap-1" class:opacity-50={!isKagetsu}>
      <input type="checkbox" checked={temae.tsukimono.includes(k)} onchange={() => toggleTsukimono(k)} />
      {t("tsukimono." + k)}
    </label>
  {/each}
</div>

<!-- 参加者 -->
<div class="col-span-2 md:col-span-4 pt-2 border-t border-line">
  <div class="flex items-center gap-2 mb-1 flex-wrap">
    <span class="label mb-0">{t("temae.participants")}</span>
    <span class="text-[11px] text-stone-400">{t("people.help")}</span>
    <span class="grow"></span>
    {#each missingSeats as y}
      <button class="btn py-0.5 text-xs" onclick={() => addSeat(y)} title={t("people.seatHint")}>＋ {t("yaku." + y)}</button>
    {/each}
    {#if inherits}
      <button class="btn py-0.5 text-xs" onclick={makeOwn}>{t("temae.ownPersons")}</button>
    {:else}
      {#if inherited.length}<button class="btn py-0.5 text-xs" onclick={() => (temae.persons = [])}>{t("temae.backToInherited")}</button>{/if}
      {#if members.length}
        <select class="field py-0.5 text-xs w-auto" value="" onchange={(e) => { addMember(e.currentTarget.value); e.currentTarget.value = ""; }}>
          <option value="">＋ {t("people.fromMembers")}</option>
          {#each members as m, i}<option value={String(i)}>{term(get(m.person_id)) || m.name_free || "—"}</option>{/each}
        </select>
      {/if}
      <button class="btn py-0.5 text-xs" onclick={() => addPerson()}>＋ {t("temae.addPerson")}</button>
    {/if}
  </div>
  {#if inherits}
    <div class="text-xs text-stone-500 pl-1">
      {inherited.length ? t("temae.inherited", { n: inherited.length }) : t("temae.inheritedNone")}
      {#if inherited.length}
        <span class="text-stone-400">: {inherited.map((p) => `${p.seat != null ? p.seat + "." : ""}${p.person_id === vocab.selfId ? t("temae.myRole") : term(get(p.person_id)) || p.name_free || "—"}(${t("role." + p.role)})${p.yaku.length ? "・" + p.yaku.map(yakuLabel).join("・") : ""}`).join("、")}</span>
      {/if}
    </div>
  {/if}
  {#each temae.persons as p, i (i)}
    <div class="person-row" class:text-matcha-deep={p.person_id === vocab.selfId}>
      <input type="number" min="1" class="field py-0.5 order-1 md:order-none" placeholder="#" bind:value={p.seat} disabled={p.role !== "kyaku"} title={t("temae.seat")} />
      <select class="field py-0.5 order-2 md:order-none" bind:value={p.person_id}>
        <option value={null}>—</option>
        {#each persons as v}<option value={v.id}>{term(v)}</option>{/each}
      </select>
      <input class="field py-0.5 order-5 md:order-none col-span-2 md:col-span-1" placeholder={t("temae.nameFree")} bind:value={p.name_free} disabled={!!p.person_id} />
      <select class="field py-0.5 order-3 md:order-none" value={p.role} onchange={(e) => setRole(p, e.currentTarget.value as TemaePerson["role"])}>
        {#each TEMAE_ROLES as r}<option value={r}>{r === "?" ? t("value.unknown") : t("role." + r)}</option>{/each}
      </select>
      <!-- 役: chips + input -->
      <span class="order-6 md:order-none col-span-2 md:col-span-1 flex flex-wrap gap-1 items-center">
        {#each p.yaku as y}
          <span class="text-xs rounded bg-amber-50 border border-amber-200 text-amber-900 px-1">{yakuLabel(y)}<button class="ml-0.5 text-amber-700 hover:text-red-600" onclick={() => removeYaku(p, y)}>×</button></span>
        {/each}
        <input class="field py-0.5 text-xs w-16 grow" list="yaku-options" placeholder={t("people.yaku")}
               onchange={(e) => { addYaku(p, e.currentTarget.value); e.currentTarget.value = ""; }} />
      </span>
      <input class="field py-0.5 order-7 md:order-none" placeholder={t("temae.roleNote")} bind:value={p.role_note} />
      <PersonWhere {p} {session} isSelf={p.person_id === vocab.selfId} cls="order-8 md:order-none col-span-2 md:col-span-1" />
      <span class="flex gap-0.5 text-stone-400 order-4 md:order-none">
        <button class="px-1 hover:text-ink" onclick={() => move(i, -1)} title="↑">↑</button>
        <button class="px-1 hover:text-ink" onclick={() => move(i, 1)} title="↓">↓</button>
        <button class="px-1 hover:text-red-600" onclick={() => temae.persons.splice(i, 1)}>×</button>
      </span>
    </div>
  {/each}
  {#each warn as w}<p class="text-xs text-clay">{t(w)}</p>{/each}
  <datalist id="yaku-options">{#each yakuOptions as o}<option value={o}></option>{/each}</datalist>
</div>

<!-- 内訳 -->
<div class="col-span-2 md:col-span-4 pt-2 border-t border-line">
  <div class="flex items-center gap-2 mb-1 flex-wrap">
    <span class="label mb-0">{t("parts.title")}</span>
    <span class="text-[11px] text-stone-400">{t("parts.help")}</span>
    <span class="grow"></span>
    <button class="btn py-0.5 text-xs" onclick={() => temae.parts.push(part(null, null))}>＋ {t("parts.add")}</button>
  </div>
  {#if !temae.parts.length && isShiki}
    <p class="text-xs text-stone-400 pl-1">{t("parts.none")}</p>
  {/if}
  {#each temae.parts as x, i (i)}
    <div class="grid grid-cols-[1fr_auto] md:grid-cols-[1.4fr_1fr_4rem_1fr_auto] gap-1 items-center mb-1">
      <span class="col-span-2 md:col-span-1">
        <TemaePicker value={x.temae_alias_id ?? x.temae_id ? "temae:" + (x.temae_alias_id ?? x.temae_id) : ""}
                     onchange={(v) => { x.temae_id = v.replace(/^temae:/, "") || null; x.temae_alias_id = null; }} />
      </span>
      <select class="field py-0.5" value={whoValue(x)} onchange={(e) => setWho(x, e.currentTarget.value)} title={t("parts.who")}>
        <option value="">{t("parts.whoUnknown")}</option>
        <optgroup label={t("parts.byRole")}>
          {#each ["teishu", "hanto", "kyaku"] as r}<option value={"r:" + r}>{t("role." + r)}</option>{/each}
        </optgroup>
        {#if whoChoices.length}
          <optgroup label={t("temae.participants")}>
            {#each whoChoices as c}<option value={c.v}>{c.label}</option>{/each}
          </optgroup>
        {/if}
      </select>
      <input type="number" min="1" class="field py-0.5" bind:value={x.count} title={t("parts.count")} />
      <input class="field py-0.5" placeholder={t("parts.note")} bind:value={x.note} />
      <button class="px-1 text-stone-400 hover:text-red-600" onclick={() => temae.parts.splice(i, 1)}>×</button>
    </div>
  {/each}
</div>

<!-- 道具 -->
<div class="col-span-2 md:col-span-4 pt-2 border-t border-line">
  <div class="flex items-center gap-3 mb-1">
    <span class="label mb-0">{t("temae.tools")}</span>
    <span class="grow"></span>
    <button class="btn py-0.5 text-xs" onclick={() => addTool()}>＋ {t("temae.addTool")}</button>
  </div>
  {#each temae.tools as tool, i (i)}
    <div class="grid grid-cols-[1fr_auto] md:grid-cols-[1fr_1fr_8rem_auto] gap-1 items-center mb-1">
      <select class="field py-0.5 order-1 md:order-none" value={tool.tool_id ?? ""} title={toolNote(tool.tool_id)}
              onchange={(e) => { const id = e.currentTarget.value || null; tool.tool_id = id; const pair = id ? (vocab.byId[id]?.meta as { paired_with?: string } | null)?.paired_with : null; if (pair && !temae.tools.some((x) => x.tool_id === pair)) temae.tools.push({ tool_id: pair, name_free: null, external_ref: null }); }}>
        <option value="">—</option>
        {#each groups as g}
          <optgroup label={g.cat ? term(g.cat) : t("stats.uncategorized")}>
            {#each g.items as v}<option value={v.id}>{term(v)}</option>{/each}
          </optgroup>
        {/each}
      </select>
      <input class="field py-0.5 order-3 md:order-none col-span-2 md:col-span-1" placeholder={t("temae.toolFree")} bind:value={tool.name_free} />
      <input class="field py-0.5 order-4 md:order-none col-span-2 md:col-span-1" placeholder={t("temae.toolRef")} bind:value={tool.external_ref} />
      <button class="px-1 text-stone-400 hover:text-red-600 order-2 md:order-none" onclick={() => temae.tools.splice(i, 1)}>×</button>
    </div>
  {/each}
</div>
