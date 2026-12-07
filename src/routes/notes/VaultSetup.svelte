<script lang="ts">
  // Choose the procedure-note vault folder (an Obsidian vault, usually in iCloud Drive).
  import { t } from "$lib/i18n.svelte";
  import { pickFolder } from "$lib/dialogs";
  import { notes, setVault, loadNotes } from "$lib/notes/store.svelte";
  import { platform } from "$lib/platform.svelte";
  import { api } from "$lib/api";

  let msg = $state<string | null>(null);
  async function choose(path?: string | null) {
    msg = null;
    try {
      if (platform.mobile && !path) {
        // iOS: the system folder picker (iCloud Drive → Obsidian → the vault); access is kept
        await api.notesVaultChoose();
        await loadNotes(true);
        return;
      }
      const p = path ?? (await pickFolder(t("notes.chooseVault")));
      if (!p) return;
      await setVault(p);
    } catch (e) { msg = String(e); }
  }
</script>

<div class="flex flex-col gap-2">
  <div class="text-sm">
    {t("notes.vault")}: <span class="font-mono text-xs break-all">{notes.path ?? t("notes.vaultUnset")}</span>
  </div>
  <div class="flex flex-wrap gap-2">
    <button class="btn" onclick={() => choose()}>{t("notes.chooseVault")}</button>
    {#each notes.suggestions.filter((s) => s !== notes.path) as s}
      <button class="btn" onclick={() => choose(s)} title={s}>{t("notes.useVault", { name: s.split("/").pop() ?? s })}</button>
    {/each}
    {#if notes.path}<button class="btn" onclick={() => setVault("")}>{t("notes.vaultClear")}</button>{/if}
  </div>
  <p class="text-xs text-stone-500">{t(platform.mobile ? "notes.vaultHelpMobile" : "notes.vaultHelp")}</p>
  {#if msg}<div class="text-sm text-red-700">{msg}</div>{/if}
</div>
