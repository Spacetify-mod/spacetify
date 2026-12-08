<script lang="ts">
  import { onMount } from "svelte";
  import { Download, ExternalLink, FolderOpen, RefreshCw } from "@lucide/svelte";
  import { openUrl, revealItemInDir } from "@tauri-apps/plugin-opener";
  import { api, type SettingsView } from "../lib/api";
  import Logo from "../lib/Logo.svelte";
  import Toggle from "../lib/Toggle.svelte";
  import { app, installUpdate, refreshOverview, refreshUpdate, showError, toast, tr } from "../lib/state.svelte";

  const REPO = "https://github.com/spacetify-mod/spacetify";
  let settings = $state<SettingsView | null>(null);

  async function load() {
    try {
      settings = await api.getSettings();
    } catch (error) {
      showError(error);
    }
  }

  onMount(() => {
    load();
    if (!app.update) refreshUpdate();
  });

  let checking = $state(false);

  async function checkNow() {
    checking = true;
    await refreshUpdate(true);
    checking = false;
    const update = app.update;
    if (update && !update.available && update.checkedAt) {
      toast("good", tr(`You have the latest version (${update.current})`, `Tu as la dernière version (${update.current})`));
    }
  }

  async function setUpdateChecks(enabled: boolean) {
    try {
      app.update = await api.setUpdateChecks(enabled);
      if (enabled) await refreshUpdate();
    } catch (error) {
      showError(error);
    }
  }

  function checkedLabel(at: number | null): string {
    if (!at) return tr("Not checked yet", "Pas encore vérifié");
    const date = new Date(at * 1000).toLocaleString(app.lang === "fr" ? "fr-FR" : "en-GB", {
      dateStyle: "medium",
      timeStyle: "short",
    });
    return tr(`Last checked ${date}`, `Dernière vérification le ${date}`);
  }

  async function setLanguage(language: string) {
    try {
      await api.setLanguage(language);
      await load();
      if (settings) {
        app.lang = settings.lang;
        document.documentElement.lang = settings.lang;
      }
      refreshOverview();
    } catch (error) {
      showError(error);
    }
  }

  const languages = [
    { value: "system", label: () => tr("System", "Système") },
    { value: "fr", label: () => "Français" },
    { value: "en", label: () => "English" },
  ];

  const links = [
    { label: () => "GitHub", url: REPO },
    { label: () => tr("Report a problem", "Signaler un problème"), url: `${REPO}/issues` },
    { label: () => tr("Making a theme", "Créer un thème"), url: `${REPO}/blob/main/docs/themes.md` },
    { label: () => tr("Making an extension", "Créer une extension"), url: `${REPO}/blob/main/docs/extensions.md` },
  ];
</script>

<div class="page">
  <section class="page-head">
    <h1>{tr("Settings", "Réglages")}</h1>
  </section>

  {#if settings}
    <section class="card">
      <div class="rows">
        <div class="row">
          <div class="label">
            <p>{tr("Language", "Langue")}</p>
            <p class="meta">{tr("App, notifications and the spacetify command", "Appli, notifications et commande spacetify")}</p>
          </div>
          <div class="segmented" role="radiogroup" aria-label={tr("Language", "Langue")}>
            {#each languages as option (option.value)}
              <button
                role="radio"
                aria-checked={settings.language === option.value}
                class:on={settings.language === option.value}
                onclick={() => setLanguage(option.value)}>{option.label()}</button
              >
            {/each}
          </div>
        </div>
        <div class="row">
          <div class="label">
            <p>{tr("Look for new versions", "Rechercher les nouvelles versions")}</p>
            <p class="meta">
              {tr(
                "Once a day, asks GitHub for the latest version of spacetify and lets you know. Nothing is downloaded on its own.",
                "Une fois par jour, demande à GitHub la dernière version de spacetify et te prévient. Rien n'est téléchargé tout seul.",
              )}
            </p>
          </div>
          <Toggle
            checked={app.update?.enabled ?? true}
            label={tr("Look for new versions", "Rechercher les nouvelles versions")}
            onchange={setUpdateChecks}
          />
        </div>
        {#if app.update?.enabled ?? true}
          <div class="row">
            <div class="label">
              {#if app.update?.available}
                <p>{tr(`spacetify ${app.update.available} is available`, `spacetify ${app.update.available} est disponible`)}</p>
              {:else}
                <p>{tr(`spacetify ${settings.version}`, `spacetify ${settings.version}`)}</p>
              {/if}
              <p class="meta">{checkedLabel(app.update?.checkedAt ?? null)}</p>
            </div>
            {#if app.update?.available && app.update.installable}
              <button class="btn primary" disabled={app.updating != null} onclick={installUpdate}
                ><Download size={14} strokeWidth={1.5} />{app.updating
                  ? tr("Updating…", "Mise à jour…")
                  : tr("Update", "Mettre à jour")}</button
              >
            {:else if app.update?.available}
              <button class="btn primary" onclick={() => openUrl(app.update!.url).catch(showError)}
                ><Download size={14} strokeWidth={1.5} />{tr("Download", "Télécharger")}</button
              >
            {:else}
              <button class="btn" disabled={checking} onclick={checkNow}
                ><RefreshCw size={14} strokeWidth={1.5} />{checking
                  ? tr("Checking…", "Vérification…")
                  : tr("Check now", "Vérifier maintenant")}</button
              >
            {/if}
          </div>
        {/if}
        <div class="row">
          <div class="label">
            <p>{tr("Mods and settings", "Mods et réglages")}</p>
            <p class="meta mono">{settings.configDir}</p>
          </div>
          <button class="btn" onclick={() => revealItemInDir(settings!.configDir).catch(showError)}
            ><FolderOpen size={14} strokeWidth={1.5} />{tr("Open", "Ouvrir")}</button
          >
        </div>
        <div class="row">
          <div class="label">
            <p>{tr("Backups and service", "Sauvegardes et service")}</p>
            <p class="meta mono">{settings.dataDir}</p>
          </div>
          <button class="btn" onclick={() => revealItemInDir(settings!.dataDir).catch(showError)}
            ><FolderOpen size={14} strokeWidth={1.5} />{tr("Open", "Ouvrir")}</button
          >
        </div>
      </div>
    </section>

    <section class="card about">
      <div class="about-head">
        <Logo size={40} />
        <div>
          <p class="name">spacetify <span class="meta">{settings.version}</span></p>
          <p class="sub">{tr("Themes and extensions for Spotify on desktop", "Thèmes et extensions pour Spotify sur ordinateur")}</p>
        </div>
      </div>
      <div class="links">
        {#each links as link (link.url)}
          <button class="btn" onclick={() => openUrl(link.url).catch(showError)}
            ><ExternalLink size={14} strokeWidth={1.5} />{link.label()}</button
          >
        {/each}
      </div>
      <p class="meta">
        {tr(
          "GPL-3.0-or-later. Not affiliated with Spotify AB. Modifying the Spotify client may go against its terms of use.",
          "GPL-3.0-or-later. Sans lien avec Spotify AB. Modifier le client Spotify peut aller contre ses conditions d'utilisation.",
        )}
      </p>
    </section>
  {/if}
</div>

<style>
  .segmented {
    display: inline-flex;
    padding: 2px;
    gap: 2px;
    border-radius: var(--r-control);
    background: var(--bg);
    border: 1px solid var(--line);
  }
  .segmented button {
    height: 28px;
    padding: 0 12px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text-2);
    font-size: 13px;
    cursor: pointer;
    transition:
      background-color 150ms var(--ease),
      color 150ms var(--ease);
  }
  .segmented button.on {
    background: var(--raised);
    color: var(--text);
  }
  .label .mono {
    word-break: break-all;
  }
  .about {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 16px;
  }
  .about-head {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .name {
    font-weight: 500;
  }
  .links {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
</style>
