<script lang="ts">
  // One temae as a compact line, mirroring the bullet style of the paper log:
  //   真之行台子 風炉 佐藤さん 山田先生 [客]
  import { t, term, axisLabel } from "$lib/i18n.svelte";
  import { get, vocab, tanaChoices, mainTemae } from "$lib/vocab.svelte";
  import type { Temae } from "$lib/types";
  import { noteForTemae } from "$lib/notes/store.svelte";

  let { temae }: { temae: Temae } = $props();

  const name = $derived(
    term(get(temae.temae_alias_id) ?? get(temae.temae_id)) || temae.temae_free || "—",
  );
  const note = $derived(noteForTemae(temae.temae_alias_id ?? temae.temae_id));
  const noteHash = $derived(note ? "#/note/" + encodeURIComponent(note.path.replace(/\.md$/, "")) : "");
  // the specific shelf of a shelf procedure (棚点前 → 丸卓; 長板総荘 needs no repeat)
  const shelf = $derived.by(() => {
    const choices = tanaChoices(mainTemae(temae.temae_id, temae.temae_alias_id));
    if (!choices || choices.length < 2 || !temae.tana_id || temae.tana_id === "?") return "";
    return term(get(temae.tana_id));
  });
  // 役 other than 正客・詰 (already in the role badge)
  const myYaku = $derived((temae.my_yaku ?? []).filter((y) => y !== "shokyaku" && y !== "tsume")
    .map((y) => (["kinin", "kiyotsugu"].includes(y) ? t("yaku." + y) : y)));
  // 内訳 lines I did: "貴人清次 濃茶点前 ×2"
  const myParts = $derived((temae.parts ?? []).filter((x) => x.by_me)
    .map((x) => `${term(get(x.temae_alias_id ?? x.temae_id)) || x.temae_free || "?"}${x.count > 1 ? " ×" + x.count : ""}`));
  const host = $derived(
    temae.host_id === vocab.selfId ? t("temae.myRole") : term(get(temae.host_id)) || temae.host_free || "",
  );
</script>

<span class="font-medium">{name}</span>
{#if note}
  <!-- the whole record card is a link, so this is a span (no nested <a>) -->
  <span role="link" tabindex="0" class="text-[11px] rounded px-1 border border-line text-matcha-deep hover:bg-stone-50 cursor-pointer" title={note.title}
    onclick={(e) => { e.preventDefault(); e.stopPropagation(); location.hash = noteHash; }}
    onkeydown={(e) => { if (e.key === "Enter") { e.preventDefault(); e.stopPropagation(); location.hash = noteHash; } }}>{t("temae.openNote")}</span>
{/if}
{#if shelf}<span class="text-stone-500">{shelf}</span>{/if}
{#if temae.hearth && temae.hearth !== "?"}
  <span class="text-stone-500">{term(get("hearth." + temae.hearth)) || temae.hearth}</span>
{/if}
{#if temae.ro_kiri && temae.ro_kiri !== "yojohan" && temae.ro_kiri !== "?"}
  <span class="text-stone-500">{axisLabel("ro_kiri", temae.ro_kiri)}</span>
{/if}
{#if temae.katte === "gyaku"}
  <span class="text-stone-500">{axisLabel("katte", "gyaku")}</span>
{/if}
{#if temae.tea && temae.tea !== "-" && temae.tea !== "?"}
  <span class="text-stone-500">{axisLabel("tea", temae.tea)}</span>
{/if}
{#if host}
  <span class:text-matcha-deep={temae.host_id === vocab.selfId}>{host}</span>
{/if}
{#if temae.teacher_id}
  <span class="text-stone-500">{term(get(temae.teacher_id))}</span>
{/if}
{#if temae.my_role && temae.my_role !== "teishu"}
  <span class="text-xs rounded px-1 bg-stone-100 text-stone-600">{t("role." + temae.my_role)}{temae.my_role_note ? "・" + temae.my_role_note : ""}</span>
{:else if temae.my_role_note}
  <span class="text-xs rounded px-1 bg-stone-100 text-stone-600">{temae.my_role_note}</span>
{/if}
{#each myYaku as y}
  <span class="text-xs rounded px-1 bg-amber-50 text-amber-900 border border-amber-200">{y}</span>
{/each}
{#each myParts as x}
  <span class="text-xs rounded px-1 border border-matcha/40 text-matcha-deep" title={t("parts.mine")}>{x}</span>
{/each}
