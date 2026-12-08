<script lang="ts">
  import { onMount } from "svelte";
  import { Download, Settings2, X } from "@lucide/svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { api, events } from "./lib/api";
  import Logo from "./lib/Logo.svelte";
  import WindowControls from "./lib/WindowControls.svelte";
  import Overlays from "./lib/Overlays.svelte";
  import {
    app,
    installUpdate,
    refreshOverview,
    refreshUpdate,
    runAction,
    showError,
    tr,
    type Page,
  } from "./lib/state.svelte";
  import Home from "./pages/Home.svelte";
  import Themes from "./pages/Themes.svelte";
  import Extensions from "./pages/Extensions.svelte";
  import Compat from "./pages/Compat.svelte";
  import Repair from "./pages/Repair.svelte";
  import Submit from "./pages/Submit.svelte";
  import Terminal from "./pages/Terminal.svelte";
  import Settings from "./pages/Settings.svelte";

  const tabs: { page: Page; label: () => string }[] = [
    { page: "home", label: () => tr("Home", "Accueil") },
    { page: "themes", label: () => tr("Themes", "Thèmes") },
    { page: "extensions", label: () => "Extensions" },
    { page: "compat", label: () => tr("Compatibility", "Compatibilité") },
    { page: "repair", label: () => tr("Auto repair", "Réparation auto") },
    { page: "submit", label: () => tr("Submit", "Proposer") },
    { page: "terminal", label: () => "Terminal" },
  ];

  let ready = $state(false);
  // A newer spacetify, unless its banner was closed (it stays while it installs).
  const update = $derived(
    app.update?.enabled && app.update.available && (!app.update.dismissed || app.updating)
      ? app.update
      : null,
  );
  const updatePercent = $derived(
    app.updating?.share == null ? null : Math.round(app.updating.share * 100),
  );

  /** The notification of a new version asked for the update. */
  async function updateFromNotification() {
    await refreshUpdate(true);
    if (app.update?.available && app.update.installable) await installUpdate();
  }

  async function closeUpdate() {
    if (!update?.available) return;
    try {
      app.update = await api.dismissUpdate(update.available);
    } catch (error) {
      showError(error);
    }
  }
  // On Windows the system title bar is hidden: the header takes its place.
  const ownTitleBar = navigator.userAgent.includes("Windows");

  onMount(() => {
    // Focus rings only for keyboard users: on with Tab, off with the mouse.
    const root = document.documentElement;
    const keyboard = (e: KeyboardEvent) => {
      if (e.key === "Tab") root.dataset.keyboard = "";
    };
    const pointer = () => delete root.dataset.keyboard;
    window.addEventListener("keydown", keyboard);
    window.addEventListener("pointerdown", pointer);

    const unlisten = [
      events.progress((text) => {
        if (app.busy) app.busy = text;
      }),
      events.trayAction((action) => {
        app.page = "home";
        runAction(action);
      }),
      // The gallery in Spotify asks for the "Submit" page.
      events.openPage((page) => {
        if (page === "submit") app.page = "submit";
        if (page === "update") updateFromNotification();
      }),
    ];
    (async () => {
      try {
        app.lang = (await api.getSettings()).lang;
      } catch {
        // English if the settings cannot be read.
      }
      document.documentElement.lang = app.lang;
      try {
        const start = await api.takeStartPage();
        if (start === "submit") app.page = "submit";
        if (start === "update") updateFromNotification();
      } catch {
        // The home page, then.
      }
      ready = true;
      await refreshOverview();
      await refreshUpdate();
    })();
    // The app stays in the notification area for days: look again now and
    // then (GitHub is only asked when the last answer is a few hours old).
    const updateTimer = setInterval(() => refreshUpdate(), 60 * 60 * 1000);
    // Keeps the status fresh while the window is shown.
    const timer = setInterval(() => {
      if (!document.hidden && !app.busy) refreshOverview();
    }, 5000);
    return () => {
      window.removeEventListener("keydown", keyboard);
      window.removeEventListener("pointerdown", pointer);
      clearInterval(timer);
      clearInterval(updateTimer);
      unlisten.forEach((p) => p.then((stop) => stop()));
    };
  });
</script>

<div class="shell">
  <header data-tauri-drag-region class:own-title-bar={ownTitleBar}>
    <div class="brand" data-tauri-drag-region>
      <Logo size={22} />
      <span>spacetify</span>
    </div>
    <nav aria-label={tr("Sections", "Rubriques")}>
      {#each tabs as tab (tab.page)}
        <button
          class="tab"
          class:active={app.page === tab.page}
          aria-current={app.page === tab.page ? "page" : undefined}
          onclick={() => (app.page = tab.page)}>{tab.label()}</button
        >
      {/each}
    </nav>
    <div class="drag" data-tauri-drag-region></div>
    <button
      class="tab icon"
      class:active={app.page === "settings"}
      aria-label={tr("Settings", "Réglages")}
      title={tr("Settings", "Réglages")}
      onclick={() => (app.page = "settings")}
    >
      <Settings2 size={16} strokeWidth={1.5} />
    </button>
    {#if ownTitleBar}
      <WindowControls />
    {/if}
  </header>

  {#if update}
    <div class="update" role="status">
      <Download size={15} strokeWidth={1.75} />
      {#if app.updating}
        <p>
          {#if app.updating.installing}
            {tr(`Installing spacetify ${update.available}…`, `Installation de spacetify ${update.available}…`)}
          {:else}
            {tr(`Downloading spacetify ${update.available}…`, `Téléchargement de spacetify ${update.available}…`)}
            {#if updatePercent != null}<span class="meta">{updatePercent} %</span>{/if}
          {/if}
        </p>
        <div
          class="bar"
          class:waiting={updatePercent == null && !app.updating.installing}
          role="progressbar"
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={updatePercent ?? undefined}
        >
          <span style:width={app.updating.installing ? "100%" : `${updatePercent ?? 30}%`}></span>
        </div>
      {:else}
        <p>
          {tr(`spacetify ${update.available} is available.`, `spacetify ${update.available} est disponible.`)}
          <span class="meta">{tr(`You have ${update.current}.`, `Tu as la ${update.current}.`)}</span>
        </p>
        {#if update.installable}
          <button class="btn primary small" onclick={installUpdate}>{tr("Update", "Mettre à jour")}</button>
        {:else}
          <button class="btn primary small" onclick={() => openUrl(update.url).catch(showError)}
            >{tr("Download", "Télécharger")}</button
          >
        {/if}
        <button class="close" aria-label={tr("Later", "Plus tard")} title={tr("Later", "Plus tard")} onclick={closeUpdate}>
          <X size={14} strokeWidth={1.75} />
        </button>
      {/if}
    </div>
  {/if}

  <main class="scroll">
    {#if ready}
      {#key app.page}
        <div class="content enter">
          {#if app.page === "home"}
            <Home />
          {:else if app.page === "themes"}
            <Themes />
          {:else if app.page === "extensions"}
            <Extensions />
          {:else if app.page === "compat"}
            <Compat />
          {:else if app.page === "repair"}
            <Repair />
          {:else if app.page === "submit"}
            <Submit />
          {:else if app.page === "terminal"}
            <Terminal />
          {:else}
            <Settings />
          {/if}
        </div>
      {/key}
    {/if}
  </main>
</div>

<Overlays />

<style>
  .shell {
    height: 100%;
    display: flex;
    flex-direction: column;
  }
  header {
    display: flex;
    align-items: center;
    gap: 24px;
    height: 56px;
    padding: 0 20px;
    border-bottom: 1px solid var(--line);
    flex: none;
    user-select: none;
  }
  header.own-title-bar {
    padding-right: 8px;
  }
  .drag {
    flex: 1;
    align-self: stretch;
    min-width: 16px;
  }
  /* Drags start on the brand too. */
  .brand :global(*) {
    pointer-events: none;
  }
  .brand {
    flex: none;
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 15px;
    font-weight: 600;
  }
  nav {
    display: flex;
    gap: 4px;
    min-width: 0;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .tab {
    height: 32px;
    padding: 0 12px;
    border: 0;
    border-radius: var(--r-control);
    background: transparent;
    color: var(--text-2);
    font-size: 13px;
    font-weight: 500;
    white-space: nowrap;
    cursor: pointer;
    transition:
      background-color 150ms var(--ease),
      color 150ms var(--ease);
  }
  .tab:hover {
    color: var(--text);
  }
  .tab.active {
    background: var(--raised);
    color: var(--text);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.06);
  }
  :global(html[data-keyboard]) .tab:focus-visible {
    box-shadow: 0 0 0 2px rgba(255, 107, 129, 0.45);
  }
  .tab.icon {
    width: 32px;
    padding: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    flex: none;
  }
  .update {
    display: flex;
    align-items: center;
    gap: 12px;
    flex: none;
    padding: 8px 12px 8px 20px;
    border-bottom: 1px solid var(--line);
    background: var(--accent-soft);
    color: var(--text);
    font-size: 13px;
  }
  .update :global(svg) {
    color: var(--accent);
    flex: none;
  }
  .update p {
    flex: 1;
    min-width: 0;
  }
  .update .meta {
    margin-left: 4px;
  }
  .update .small {
    height: 28px;
  }
  .update .bar {
    position: relative;
    flex: none;
    width: 160px;
    height: 4px;
    margin-right: 8px;
    overflow: hidden;
    border-radius: 2px;
    background: rgba(255, 255, 255, 0.08);
  }
  .update .bar span {
    position: absolute;
    inset: 0 auto 0 0;
    border-radius: inherit;
    background: var(--accent);
    transition: width 0.2s ease;
  }
  .update .bar.waiting span {
    animation: update-wait 1.2s ease-in-out infinite;
  }
  @keyframes update-wait {
    from {
      left: -30%;
    }
    to {
      left: 100%;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .update .bar.waiting span {
      animation: none;
    }
  }
  .update .close {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    border: 0;
    border-radius: var(--r-control);
    background: transparent;
    color: var(--text-2);
    cursor: pointer;
  }
  .update .close:hover {
    color: var(--text);
    background: rgba(255, 255, 255, 0.06);
  }
  .update .close :global(svg) {
    color: inherit;
  }
  main {
    flex: 1;
    min-height: 0;
  }
  .content {
    max-width: 1040px;
    margin: 0 auto;
    padding: 32px 32px 48px;
  }
</style>
