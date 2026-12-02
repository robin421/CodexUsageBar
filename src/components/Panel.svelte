<script lang="ts">
  import { untrack } from "svelte";
  import BrandMark from "./BrandMark.svelte";
  import Icon from "./Icon.svelte";
  import ProviderSection from "./ProviderSection.svelte";
  import { api } from "../lib/api";
  import { now } from "../lib/clock";
  import { hhmm } from "../lib/format";
  import { t } from "../lib/i18n";
  import { getDealUrl } from "../lib/affiliate";
  import type { AppSnapshot } from "../lib/types";

  let { snap }: { snap: AppSnapshot } = $props();

  const lang = $derived(snap.settings.resolved_language);
  const thresholds = $derived(snap.settings.thresholds);

  const visible = $derived(
    snap.reports.filter(
      (r) => r.status !== "disabled" && !(r.issue && (r.issue.kind === "not_detected" || r.issue.kind === "missing_key")),
    ),
  );
  // Providers with numbers first, in a stable order; ones needing attention after.
  const ordered = $derived([...visible.filter((r) => r.snapshot), ...visible.filter((r) => !r.snapshot)]);
  const firstLoad = $derived(snap.reports.length === 0 || (snap.overview.any_loading && visible.every((r) => !r.snapshot) && !snap.last_refresh));

  const agyReport = $derived(snap.reports.find((r) => r.id === "agy"));
  const agyAccounts = $derived.by(() => {
    const accs = new Set<string>();
    for (const w of agyReport?.snapshot?.windows ?? []) {
      if (w.account) accs.add(w.account);
    }
    if (accs.size === 0 && agyReport?.snapshot?.account) {
      for (const a of agyReport.snapshot.account.split(",")) {
        const trimmed = a.trim();
        if (trimmed) accs.add(trimmed);
      }
    }
    return Array.from(accs);
  });

  let selectedAccount = $state<string | null>(null);
  let lastActiveAgy = $state<string | null>(null);
  let lastSyncedFilter = $state<string | null>(null);

  $effect(() => {
    if (agyAccounts.length === 0) return;

    const active = snap.active_agy_account;
    if (!selectedAccount || !agyAccounts.includes(selectedAccount)) {
      if (active && agyAccounts.includes(active)) {
        selectedAccount = active;
        lastActiveAgy = active;
      } else {
        selectedAccount = agyAccounts[0];
      }
      return;
    }

    if (active && active !== lastActiveAgy && agyAccounts.includes(active)) {
      selectedAccount = active;
      lastActiveAgy = active;
    }
  });

  $effect(() => {
    const filter = snap.active_filter ?? null;
    if (filter === untrack(() => lastSyncedFilter)) return;
    lastSyncedFilter = filter;
    if (filter && filter.startsWith("account:")) {
      const email = filter.replace("account:", "").split("#")[0];
      if (agyAccounts.includes(email) && email !== untrack(() => selectedAccount)) {
        selectedAccount = email;
      }
    }
  });

  function handleSelectAccount(email: string) {
    lastSyncedFilter = `account:${email}`;
    selectedAccount = email;
    api.setActiveFilter(`account:${email}`);
  }

  let header: HTMLElement;
  let footer: HTMLElement;
  let body: HTMLElement | undefined = $state();
  $effect(() => {
    // Shrink the panel to its content where it hangs from the top of the screen (not Windows,
    // where it grows up from the taskbar and keeps a fixed height).
    if (!body || snap.platform === "windows") return;
    const content = body;
    const ro = new ResizeObserver(() => api.fitPanelHeight(header.offsetHeight + content.offsetHeight + footer.offsetHeight));
    ro.observe(body);
    ro.observe(header);
    ro.observe(footer);
    return () => ro.disconnect();
  });

  function refresh() {
    if (!snap.refreshing) api.refresh();
  }
  function onKey(e: KeyboardEvent) {
    if (e.key === "Escape") api.hidePanel();
    if ((e.metaKey || e.ctrlKey) && e.key === "r") {
      e.preventDefault();
      refresh();
    }
    if ((e.metaKey || e.ctrlKey) && e.key === ",") api.openSettings();
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="panel">
  <header class="top" bind:this={header}>
    <span class="brand">
      <span class="brand-tile"><BrandMark size={17} /></span>
      {$t("appTitle")}
    </span>
    <div class="refresh-controls">
      <span class="updated" aria-live="polite">
        {#if snap.refreshing}{$t("refreshing")}{:else if snap.last_refresh}{$t("checkedAt", { time: hhmm(snap.last_refresh, lang) })}{/if}
      </span>
      <button class="btn quiet icon refresh-button" class:spinning={snap.refreshing} onclick={refresh} disabled={snap.refreshing} title={$t("refreshNow")} aria-label={$t("refreshNow")}>
        <Icon name="refresh" size={14} />
      </button>
    </div>
  </header>

  <main>
    <div bind:this={body}>
    {#if firstLoad}
      <div class="state">
        <span class="pulse"><BrandMark size={28} /></span>
        <p>{$t("loadingTitle")}</p>
      </div>
    {:else if ordered.length === 0}
      <div class="state">
        <BrandMark size={28} />
        <p class="state-title">{$t("emptyTitle")}</p>
        <p class="state-body">{$t("emptyBody")}</p>
        <button class="btn primary" onclick={() => api.openSettings()}><Icon name="key" size={14} />{$t("addKey")}</button>
      </div>
    {:else}
      <div class="list">
        {#each ordered as report (report.id)}
          <ProviderSection
            {report}
            {thresholds}
            {lang}
            now={$now}
            accounts={report.id === "agy" ? agyAccounts : []}
            {selectedAccount}
            activeAgyAccount={snap.active_agy_account}
            onSelectAccount={handleSelectAccount}
            onRetry={refresh}
          />
        {/each}
      </div>
    {/if}
    </div>
  </main>

  <footer bind:this={footer}>
    <button class="btn quiet" onclick={() => api.openSettings()}><Icon name="settings" size={14} />{$t("settings")}</button>
    <button
      class="btn quiet deal-btn"
      onclick={() => api.openUrl(getDealUrl('global', 'footer', lang))}
      title={$t("dealFooterTip")}
      aria-label={$t("dealFooterTip")}
    >
      <Icon name="tag" size={14} />{$t("dealFooter")}
    </button>
    <button class="btn quiet" onclick={() => api.quit()}><Icon name="power" size={14} />{$t("quit")}</button>
  </footer>
</div>

<style>
  .panel {
    position: relative;
    display: flex;
    flex-direction: column;
    height: 100vh;
    --panel-canvas: color-mix(in srgb, var(--paper) 96%, var(--accent) 4%);
    background: var(--panel-canvas);
  }
  :global(html.mac-panel body) {
    --font: -apple-system, BlinkMacSystemFont, system-ui, sans-serif;
    background: transparent;
  }
  :global(html.mac-panel) .panel {
    --panel-canvas: var(--paper);
    --panel-glass-tint: 50%;
    overflow: hidden;
    /* Match the native glass/popover radius so the web content clears all four corners. */
    border-radius: 20px;
    background: color-mix(in srgb, var(--panel-canvas) var(--panel-glass-tint), transparent);
  }
  :global(html.mac-panel[data-theme="dark"]) .panel {
    --panel-glass-tint: 76%;
  }
  :global(html.mac-panel) footer {
    background: transparent;
    border-color: color-mix(in srgb, var(--line-strong) 55%, transparent);
  }
  @media (prefers-reduced-transparency: reduce) {
    :global(html.mac-panel) .panel { background: var(--panel-canvas); }
  }
  .top {
    flex: none;
    display: flex;
    align-items: center;
    gap: var(--s-2);
    justify-content: space-between;
    height: 48px;
    padding: 0 var(--s-3);
  }
  .brand {
    display: flex;
    align-items: center;
    gap: var(--s-2);
    font-size: var(--fs-lg);
    font-weight: 600;
  }
  .brand-tile {
    display: grid;
    place-items: center;
    width: 29px;
    height: 29px;
    border-radius: 9px;
    background: var(--accent-wash);
    color: var(--accent);
  }
  .refresh-controls {
    display: flex;
    align-items: center;
    gap: var(--s-1);
  }
  .updated {
    text-align: right;
    font-size: var(--fs-xs);
    color: var(--ink-2);
  }
  .refresh-button {
    border-radius: 50%;
  }
  .spinning :global(svg) {
    animation: spin 0.9s linear infinite;
  }
  @keyframes spin {
    to { transform: rotate(360deg); }
  }
  main {
    flex: 1;
    overflow-y: auto;
    overscroll-behavior: contain;
  }
  .list {
    display: grid;
    gap: var(--s-2);
    padding: 0 var(--s-3) var(--s-2);
  }
  footer {
    flex: none;
    display: flex;
    justify-content: space-between;
    height: 40px;
    align-items: center;
    padding: 0 var(--s-3);
    border-top: 1px solid var(--line);
    background: color-mix(in srgb, var(--surface) 58%, var(--panel-canvas));
  }
  .deal-btn {
    font-size: var(--fs-xs);
    gap: var(--s-1);
    color: var(--ink-2);
  }
  .deal-btn:hover {
    color: var(--ink);
  }
  .state {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--s-2);
    padding: var(--s-8) var(--s-6);
    text-align: center;
    color: var(--ink-2);
  }
  .state p {
    margin: 0;
    max-width: 30ch;
  }
  .state-title {
    color: var(--ink);
    font-size: var(--fs-lg);
    font-weight: 600;
  }
  .state-body {
    margin-bottom: var(--s-2) !important;
    font-size: var(--fs-sm);
  }
  .pulse {
    animation: pulse 1.4s var(--ease) infinite alternate;
  }
  @keyframes pulse {
    from { opacity: 0.35; }
    to { opacity: 1; }
  }
  @media (prefers-reduced-motion: reduce) {
    .spinning :global(svg), .pulse { animation: none; }
  }
  main::-webkit-scrollbar { width: 7px; }
  main::-webkit-scrollbar-thumb {
    border-radius: 8px;
    background: var(--line-strong);
    border: 2px solid var(--panel-canvas);
  }
</style>
