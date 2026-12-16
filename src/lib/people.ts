// Participants, 役 and 内訳 of a temae row (v0.9). Mirrors crates/chanote-core/src/people.rs:
// everyone in a row is in `temae.persons` (the user = the self person, the host = role
// teishu). At 茶事・茶会 a row without participants of its own inherits the roster and the
// user's role at the event. host_id / my_role … of a Temae are derived on save.
import type { MyRole, Session, Temae, TemaePart, TemaePerson } from "./types";

export const isEvent = (form: string) => form === "chaji" || form === "chakai";

const FIXED_JA: Record<string, string> = { 貴人: "kinin", 清次: "kiyotsugu", 正客: "shokyaku", 詰: "tsume", お詰: "tsume" };

/** Trim, map fixed words to ids, drop empties and duplicates (like the backend). */
export function cleanYaku(v: string[]): string[] {
  const out: string[] = [];
  for (const raw of v) {
    const y = raw.trim();
    if (!y) continue;
    const id = FIXED_JA[y] ?? y;
    if (!out.includes(id)) out.push(id);
  }
  return out;
}

export function inherited(s: Session, selfId: string): TemaePerson[] {
  let out: TemaePerson[] = s.persons
    .filter((p) => ["host", "guest", "hanto", "mizuya", "kengaku"].includes(p.role) && p.person_id !== selfId)
    .map((p) => ({
      person_id: p.person_id, name_free: p.name_free,
      role: p.role === "host" ? "teishu" : p.role === "guest" ? "kyaku" : (p.role as TemaePerson["role"]),
      seat: p.seat, yaku: [...(p.yaku ?? [])], role_note: p.role_note,
      online: !!p.online, site_id: p.site_id ?? null, site_free: p.site_free ?? null,
    }));
  const st = stanceOf(s.my_role);
  if (st) {
    if (st.role === "teishu") out = out.filter((p) => p.role !== "teishu");
    out.unshift({ person_id: selfId, name_free: null, role: st.role, seat: st.role === "kyaku" ? s.my_seat : null, yaku: st.yaku ? [st.yaku] : [], role_note: null, online: s.online });
  }
  return out;
}

export function effective(s: Session, tm: Temae, selfId: string): TemaePerson[] {
  if (tm.persons.length) return tm.persons;
  return isEvent(s.form) ? inherited(s, selfId) : [];
}

/** my_role-style summary (MY_ROLES) of a participant */
export function myRoleOf(p: TemaePerson | undefined): MyRole | null {
  if (!p) return null;
  if (p.role === "kyaku") return p.yaku.includes("shokyaku") || p.seat === 1 ? "shokyaku" : p.yaku.includes("tsume") ? "tsume" : "kyaku";
  return p.role === "?" ? null : (p.role as MyRole);
}

function stanceOf(r: MyRole | null | undefined): { role: TemaePerson["role"]; yaku: string | null } | null {
  switch (r) {
    case "teishu": case "hanto": case "mizuya": case "kengaku": case "za": case "kyaku": return { role: r, yaku: null };
    case "shokyaku": return { role: "kyaku", yaku: "shokyaku" };
    case "tsume": return { role: "kyaku", yaku: "tsume" };
    default: return null;
  }
}

export const selfRow = (tm: Temae, selfId: string) => tm.persons.find((p) => p.person_id === selfId);
export const hostRow = (tm: Temae) => tm.persons.find((p) => p.role === "teishu");

/** Before editing a row that inherits (茶事・茶会), copy what it inherits into it. */
export function ownPersons(s: Session, tm: Temae, selfId: string) {
  if (!tm.persons.length && isEvent(s.form)) tm.persons = inherited(s, selfId).map((p) => ({ ...p, yaku: [...p.yaku] }));
}

/** What the row shows in the quick fields. */
export function quickHost(s: Session, tm: Temae, selfId: string): string {
  const h = effective(s, tm, selfId).find((p) => p.role === "teishu");
  return h?.person_id ?? "";
}
export function quickMine(s: Session, tm: Temae, selfId: string): MyRole | "" {
  return myRoleOf(effective(s, tm, selfId).find((p) => p.person_id === selfId)) ?? "";
}

export function nextSeat(list: TemaePerson[]): number {
  const used = new Set(list.map((p) => p.seat).filter((x): x is number => x != null));
  let n = 1;
  while (used.has(n)) n++;
  return n;
}

function demote(p: TemaePerson) {
  p.role = "kyaku";
  p.seat = null;
}

/** 亭主 quick field. */
export function setHost(s: Session, tm: Temae, personId: string, selfId: string) {
  ownPersons(s, tm, selfId);
  if (personId === selfId) return setMine(s, tm, "teishu", selfId);
  const me = selfRow(tm, selfId);
  if (me?.role === "teishu") me.role = "kengaku";
  // the previous host: drop a bare row, keep someone with more information as a guest
  for (const p of [...tm.persons]) {
    if (p.role !== "teishu" || p.person_id === personId) continue;
    if (!p.yaku.length && !p.role_note) tm.persons.splice(tm.persons.indexOf(p), 1);
    else demote(p);
  }
  if (!personId) return;
  const ex = tm.persons.find((p) => p.person_id === personId);
  if (ex) { ex.role = "teishu"; ex.seat = null; ex.yaku = ex.yaku.filter((y) => y !== "shokyaku" && y !== "tsume"); }
  else tm.persons.splice(me ? 1 : 0, 0, { person_id: personId, name_free: null, role: "teishu", seat: null, yaku: [], role_note: null });
}

/** 自分 quick field: 亭主 / 正客 / 客 / お詰 / 半東 / 水屋 / 見学, or "" (not in this row). */
export function setMine(s: Session, tm: Temae, role: MyRole | "", selfId: string) {
  ownPersons(s, tm, selfId);
  let me = selfRow(tm, selfId);
  const st = stanceOf(role || null);
  if (!st) { if (me) tm.persons.splice(tm.persons.indexOf(me), 1); return; }
  if (!me) {
    tm.persons.unshift({ person_id: selfId, name_free: null, role: st.role, seat: null, yaku: [], role_note: null });
    // read it back: in the editor tm.persons is reactive state, which stores a proxy of the
    // object, so the object we built is no longer `===` to the row (the loops below compare)
    me = tm.persons[0];
  }
  me.role = st.role;
  me.yaku = me.yaku.filter((y) => y !== "shokyaku" && y !== "tsume");
  if (st.role === "teishu") {
    for (const p of tm.persons) if (p !== me && p.role === "teishu") demote(p);
    me.seat = null;
  } else if (st.role === "kyaku") {
    if (st.yaku === "shokyaku") {
      for (const p of tm.persons) if (p !== me && p.seat === 1) { p.seat = null; p.yaku = p.yaku.filter((y) => y !== "shokyaku"); }
      me.seat = 1;
    } else if (me.seat == null || me.seat === 1) me.seat = nextSeat(tm.persons.filter((p) => p !== me));
    if (st.yaku) me.yaku.push(st.yaku);
  } else me.seat = null;
}

/** Problems worth a warning (saving still works). */
export function warnings(tm: Temae, selfId: string): string[] {
  const out: string[] = [];
  if (tm.persons.filter((p) => p.person_id === selfId).length > 1) out.push("people.warnSelfTwice");
  if (tm.persons.filter((p) => p.role === "teishu").length > 1) out.push("people.warnTwoHosts");
  const ids = tm.persons.map((p) => p.person_id).filter((x): x is string => !!x && x !== selfId);
  if (new Set(ids).size !== ids.length) out.push("people.warnTwice");
  return out;
}

/** The pack prefix of a row's procedure: temae.urasenke.kagetsu → "urasenke". */
function packOf(tm: Temae): string | null {
  const m = (tm.temae_id ?? "").match(/^temae\.([^.]+)\./);
  return m ? m[1] : null;
}

/** 内訳 lines implied by 付物 (濃茶付 → 濃茶 by the host; 炭付 → 初炭). Only adds what is
 *  missing; `exists` says whether a vocab id is known. */
export function addPartsForTsukimono(tm: Temae, exists: (id: string) => boolean) {
  const p = packOf(tm);
  if (!p) return;
  const id = (x: string) => `temae.${p}.${x}`;
  const has = (k: string) => tm.tsukimono.includes(k);
  const present = (ids: string[]) => tm.parts.some((x) => ids.includes(x.temae_alias_id ?? "") || ids.includes(x.temae_id ?? ""));
  const koicha = [id("hiradate.koicha"), id("kinin-kiyotsugu.koicha"), id("hiradate"), id("kinin-kiyotsugu")];
  if (has("koicha") && !present(koicha)) {
    const pick = has("kinin-kiyotsugu") ? id("kinin-kiyotsugu.koicha") : id("hiradate.koicha");
    if (exists(pick)) tm.parts.push(part(pick, "teishu"));
  }
  if (has("sumi") && !present([id("shozumi")]) && exists(id("shozumi"))) tm.parts.push(part(id("shozumi"), null));
}

export function part(temaeId: string | null, byRole: string | null): TemaePart {
  return { temae_id: temaeId, temae_alias_id: null, temae_free: null, person_id: null, name_free: null, by_role: byRole, count: 1, note: null };
}

/** Derive host_id / my_role … like the backend (browser mock). */
export function derive(s: Session, selfId: string) {
  for (const p of s.persons) if (p.person_id === selfId) p.online = s.online;
  for (const tm of s.temae) {
    for (const p of tm.persons) { p.yaku = cleanYaku(p.yaku ?? []); if (p.person_id === selfId) p.online = s.online; }
    const eff = effective(s, tm, selfId);
    const h = eff.find((p) => p.role === "teishu");
    tm.host_id = h?.person_id ?? null;
    tm.host_free = h && !h.person_id ? h.name_free : null;
    const me = eff.find((p) => p.person_id === selfId);
    tm.my_role = myRoleOf(me);
    tm.my_seat = me?.seat ?? null;
    tm.my_role_note = me?.role_note ?? null;
    tm.my_yaku = me ? [...me.yaku, ...(me.role === "kyaku" && me.seat === 1 && !me.yaku.includes("shokyaku") ? ["shokyaku"] : [])] : [];
    for (const x of tm.parts) {
      x.by_me = x.person_id ? x.person_id === selfId : x.name_free ? false : !!x.by_role && x.by_role === me?.role;
    }
  }
}
