<script lang="ts" module>
  let seq = 0;
</script>

<script lang="ts">
  // v0.9.2: a participant's online flag and 拠点 (which room / place they were in — usually
  // left empty). The user's own flag is the record's (session.online).
  import { t, term } from "$lib/i18n.svelte";
  import { ranked, get } from "$lib/vocab.svelte";
  import type { Session, SessionPerson, TemaePerson } from "$lib/types";

  let { p, session, isSelf = false, cls = "" }: { p: SessionPerson | TemaePerson; session: Session; isSelf?: boolean; cls?: string } = $props();
  const listId = `site-options-${++seq}`;
  const places = $derived(ranked("place"));
  const siteText = $derived(p.site_free ?? (p.site_id ? term(get(p.site_id)) : ""));

  function setSite(v: string) {
    const x = v.trim();
    const hit = places.find((pl) => term(pl) === x);
    p.site_id = hit ? hit.id : null;
    p.site_free = hit || !x ? null : x;
  }
  function setOnline(on: boolean) {
    if (isSelf) session.online = on;
    p.online = on;
  }
</script>

<span class="flex items-center gap-1 {cls}">
  <label class="text-xs flex items-center gap-0.5 whitespace-nowrap" title={t(isSelf ? "person.onlineSelfHelp" : "person.onlineHelp")}>
    <input type="checkbox" checked={isSelf ? session.online : !!p.online} onchange={(e) => setOnline(e.currentTarget.checked)} />{t("person.online")}
  </label>
  <input class="field py-0.5 text-xs w-16 grow" list={listId} placeholder={t("person.site")} title={t("person.siteHelp")}
         value={siteText} onchange={(e) => setSite(e.currentTarget.value)} />
  <datalist id={listId}>{#each places as pl}<option value={term(pl)}></option>{/each}</datalist>
</span>
