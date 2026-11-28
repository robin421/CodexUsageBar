<script lang="ts">
  import Icon from "./Icon.svelte";
  import Meter from "./Meter.svelte";
  import Monogram from "./Monogram.svelte";
  import { amounts, formatSubLine, isResetSoon, isUnallocated, levelOf, money, remaining, representativeScope, windowName } from "../lib/format";
  import { t } from "../lib/i18n";
  import { api } from "../lib/api";
  import { getDealUrl } from "../lib/affiliate";
  import type { Issue, Lang, ProviderReport, QuotaWindow, Thresholds } from "../lib/types";

  let {
    report,
    thresholds,
    lang,
    now,
    accounts = [],
    selectedAccount = null,
    activeAgyAccount = null,
    onSelectAccount,
    onRetry,
  }: {
    report: ProviderReport;
    thresholds: Thresholds;
    lang: Lang;
    now: number;
    accounts?: string[];
    selectedAccount?: string | null;
    activeAgyAccount?: string | null;
    onSelectAccount?: (email: string) => void;
    onRetry: () => void;
  } = $props();

  const snap = $derived(report.snapshot);
  let copied = $state(false);

  const isAgy = $derived(report.id === "agy");
  const currentAccount = $derived(isAgy ? (selectedAccount ?? accounts[0] ?? null) : (snap?.account ?? null));
  const plan = $derived(isAgy
    ? (currentAccount ? snap?.account_plans?.[currentAccount] : null)
    : snap?.plan);

  const quotaGroups = $derived.by(() => {
    const groups = new Map<string, QuotaWindow[]>();
    const legacySuffix = currentAccount ? ` (${currentAccount.split("@")[0]})` : "";
    for (const w of snap?.windows ?? []) {
      if (isAgy && currentAccount) {
        const belongsToAccount = w.account
          ? w.account === currentAccount
          : snap?.account === currentAccount || w.scope?.endsWith(legacySuffix);
        if (!belongsToAccount) continue;
      }
      const scope = w.scope ?? "";
      const label = isAgy && legacySuffix && scope.endsWith(legacySuffix)
        ? scope.slice(0, -legacySuffix.length)
        : scope;
      const group = groups.get(label);
      if (group) group.push(w);
      else groups.set(label, [w]);
    }
    return Array.from(groups, ([scope, windows]) => ({
      scope,
      windows: windows.sort((a, b) => (a.window_mins ?? Infinity) - (b.window_mins ?? Infinity)),
    }));
  });

  async function copy(cmd: string) {
    await api.copy(cmd);
    copied = true;
    setTimeout(() => (copied = false), 1600);
  }

  function issueText(issue: Issue): { title: string; body: string; cmd?: string } {
    const name = report.name;
    switch (issue.kind) {
      case "not_installed":
        return { title: $t("notInstalledTitle", { name }), body: $t("notInstalledBody", { name }) };
      case "not_logged_in":
        return { title: $t("notLoggedInTitle", { name }), body: $t("notLoggedInBody", { cmd: issue.command ?? "" }), cmd: issue.command ?? undefined };
      case "auth_expired":
        return {
          title: $t("expiredTitle"),
          body: report.id === "claude" ? $t("expiredBodyClaude") : $t("expiredBody", { name, cmd: issue.command ?? "" }),
          cmd: issue.command ?? undefined,
        };
      case "unsupported":
        if (issue.reason === "api_key_mode") return { title: $t("apiKeyModeTitle"), body: $t("apiKeyModeBody") };
        if (issue.reason === "no_subscription") return { title: $t("noSubTitle"), body: "" };
        return { title: $t("errorTitle"), body: issue.reason };
      case "error":
        return { title: $t("errorTitle"), body: issue.message };
      default:
        return { title: $t("errorTitle"), body: "" };
    }
  }
</script>

<section class="provider" aria-labelledby="p-{report.id}">
  <header>
    <div class="service-row">
      <Monogram id={report.id} size={32} />
      <div class="identity">
        <div class="service-name">
          <h3 id="p-{report.id}" title={report.name}>{report.name}</h3>
          {#if report.beta}<span class="beta">{$t("beta")}</span>{/if}
        </div>
        {#if currentAccount && !(isAgy && accounts.length > 1)}
          <span class="account" title={currentAccount}>{currentAccount}</span>
        {/if}
      </div>
      {#if plan || (isAgy && snap && currentAccount)}
        {@const planLabel = plan || $t("planUnknown")}
        <span class="plan-badge" class:premium={isAgy && plan === "Google AI Ultra"} title={planLabel}>{planLabel}</span>
      {/if}
    </div>

    {#if isAgy && accounts.length > 1}
      <div class="account-row">
        <label for="agy-account">{$t("accountLabel")}</label>
        <select id="agy-account" value={currentAccount} onchange={(e) => onSelectAccount?.(e.currentTarget.value)}>
          {#each accounts as acc (acc)}
            <option value={acc}>{acc}{acc === activeAgyAccount ? ` ${$t("cliActiveSuffix")}` : ""}</option>
          {/each}
        </select>
      </div>
    {/if}
  </header>

  {#if report.status === "stale" && report.issue}
    <p class="stale" role="status">
      <Icon name="alert" size={13} />
      {#if report.issue.kind === "error"}
        <span title={report.issue.message}>{$t("stale", { error: report.issue.message })}</span>
      {:else}
        <span>{$t("staleShort")}</span>
      {/if}
    </p>
  {/if}

  {#if snap}
    {#if quotaGroups.length === 0 && snap.balances.length === 0}
      <p class="muted">{$t("noWindows")}</p>
    {/if}
    {#each quotaGroups as { scope, windows } (scope)}
      <div class="quota-group">
        {#if scope}
          <h4 title={scope}>{isAgy ? scope : representativeScope(scope)}</h4>
        {/if}
        {#each windows as w (w.id)}
          {@const unallocated = isUnallocated(w, report.id)}
          {@const level = unallocated ? "normal" : levelOf(w, thresholds)}
          {@const amt = amounts(w, lang)}
          {@const usedPct = Math.round(100 - remaining(w))}
          {@const usedLabel = $t("usedPct", { pct: usedPct })}
          {@const resetDetails = formatSubLine(w, now, lang)}
          <div class="window" data-level={level}>
            <div class="row">
              <span class="window-kind">{windowName(w, lang)}</span>
              {#if unallocated}
                <span class="when unavailable">{$t("noQuotaAssigned")}</span>
              {:else}
                <div class="percentages">
                  <span class="used-pct">{usedLabel}</span>
                  <span class="pct">{$t("remainingPct", { pct: 100 - usedPct })}</span>
                </div>
              {/if}
            </div>
            {#if !unallocated}
              <Meter used={w.used_percent} {level} label={scope ? `${scope} · ${windowName(w, lang)}` : windowName(w, lang)} valueText={usedLabel} />
              <div class="row sub">
                <span class="reset-meta" class:soon={isResetSoon(w.resets_at, now)}>
                  {#if w.resets_at}<Icon name="clock" size={12} />{/if}
                  <span class="when" title={resetDetails}>{resetDetails}</span>
                </span>
                {#if report.status === "ok" && w.used_percent >= 80 && (!w.resets_at || Date.parse(w.resets_at) > now)}
                  <button
                    type="button"
                    class="deal-alert-link"
                    onclick={() => api.openUrl(getDealUrl(report.id, 'quota_alert', lang, { usedPercent: w.used_percent, scope: scope || undefined }))}
                    title={$t("dealAlert")}
                  >
                    {$t("dealAlert")}
                  </button>
                {/if}
                {#if amt}
                  <span class="right">{amt}</span>
                {/if}
              </div>
            {/if}
          </div>
        {/each}
      </div>
    {/each}
    {#each snap.balances as b (b.id)}
      <div class="balance">
        <span>{b.id === "reset_credits" ? $t("resetCredits") : $t("balance")}</span>
        <span class="value">{b.id === "reset_credits" && !b.unlimited ? b.amount : money(b, lang)}{#if b.total != null}<span class="of"> / {money({ ...b, amount: b.total }, lang)}</span>{/if}</span>
      </div>
    {/each}
  {:else if report.issue}
    {@const text = issueText(report.issue)}
    <div class="issue">
      <p class="issue-title">{text.title}</p>
      {#if text.body}<p class="issue-body">{text.body}</p>{/if}
      <div class="actions">
        {#if text.cmd}
          <button class="btn" onclick={() => copy(text.cmd!)}>
            <Icon name={copied ? "check" : "copy"} size={13} />{copied ? $t("copied") : $t("copyLogin")}
          </button>
        {/if}
        {#if report.issue.kind === "error"}
          <button class="btn" onclick={onRetry}><Icon name="refresh" size={13} />{$t("retry")}</button>
        {/if}
        {#if report.issue.kind === "not_installed"}
          <button class="btn" onclick={() => api.openUrl(report.dashboard_url)}><Icon name="external" size={13} />{$t("installGuide")}</button>
        {:else}
          <button class="btn quiet" onclick={() => api.openUrl(report.dashboard_url)}>{$t("openDashboard")}</button>
        {/if}
        {#if report.issue.kind === "unsupported" && report.issue.reason === "no_subscription"}
          <button class="btn quiet" onclick={() => api.openUrl(getDealUrl(report.id, 'no_subscription', lang))}>
            <Icon name="tag" size={13} />{$t("dealNoSub")}
          </button>
        {/if}
      </div>
    </div>
  {/if}
</section>

<style>
  .provider {
    min-width: 0;
    padding: var(--s-3);
    border: 1px solid var(--line);
    border-radius: var(--r-lg);
    background: var(--surface);
    box-shadow: 0 1px 2px rgb(16 18 20 / 5%);
  }
  header {
    margin-bottom: var(--s-3);
  }
  .service-row {
    display: flex;
    align-items: center;
    gap: var(--s-2);
    min-width: 0;
  }
  .identity {
    display: grid;
    gap: 3px;
    min-width: 0;
    flex: 1;
  }
  .service-name {
    display: flex;
    align-items: center;
    gap: var(--s-1);
    min-width: 0;
  }
  .account-row {
    display: flex;
    align-items: center;
    gap: var(--s-2);
    margin-top: var(--s-2);
    color: var(--ink-2);
    font-size: var(--fs-xs);
  }
  .account-row select {
    flex: 1;
    min-width: 0;
    text-overflow: ellipsis;
    padding: 5px var(--s-2);
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--inset);
    color: var(--ink);
    font: inherit;
  }
  .account-row select:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  h3 {
    margin: 0;
    font-size: var(--fs-lg);
    font-weight: 600;
    line-height: var(--lh-tight);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .beta {
    padding: 0 4px;
    border: 1px solid var(--line-strong);
    border-radius: var(--r-sm);
    font-size: 10px;
    font-weight: 500;
    line-height: 14px;
    color: var(--ink-3);
  }
  .plan-badge {
    max-width: 46%;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    padding: 3px var(--s-2);
    border: 1px solid var(--line);
    border-radius: 99px;
    background: var(--paper);
    font-size: var(--fs-xs);
    font-weight: 600;
    color: var(--ink-2);
  }
  .plan-badge.premium {
    border-color: color-mix(in srgb, var(--accent) 24%, var(--line));
    background: var(--accent-wash);
    color: var(--accent);
  }
  .account {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--fs-xs);
    color: var(--ink-2);
    line-height: var(--lh-tight);
  }
  .stale {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0 0 var(--s-3);
    padding: 5px var(--s-2);
    border-radius: var(--r-md);
    background: var(--warn-wash);
    color: var(--warn);
    font-size: var(--fs-xs);
  }
  .stale span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .quota-group + .quota-group {
    margin-top: var(--s-3);
    padding-top: var(--s-3);
    border-top: 1px solid var(--line);
  }
  h4 {
    margin: 0 0 var(--s-2);
    font-size: var(--fs-sm);
    font-weight: 600;
    color: var(--ink);
  }
  .window + .window {
    margin-top: 10px;
  }
  .quota-group + .balance {
    margin-top: var(--s-3);
  }
  .balance + .balance {
    margin-top: var(--s-1);
  }
  .row {
    display: flex;
    align-items: baseline;
    gap: var(--s-2);
    margin-bottom: 5px;
  }
  .window-kind {
    flex: 1;
    color: var(--ink);
    font-size: var(--fs-sm);
    font-weight: 500;
  }
  .percentages {
    display: flex;
    align-items: baseline;
    gap: var(--s-2);
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
    font-size: var(--fs-sm);
  }
  .used-pct { color: var(--ink-2); }
  .used-pct::after {
    content: "";
    display: inline-block;
    width: 1px;
    height: 9px;
    margin-inline-start: var(--s-2);
    background: var(--line-strong);
  }
  .pct { font-weight: 600; }
  [data-level="warning"] .pct { color: var(--warn); }
  [data-level="critical"] .pct { color: var(--crit); }
  .sub {
    flex-wrap: wrap;
    gap: 3px var(--s-2);
    margin: var(--s-1) 0 0;
    font-size: var(--fs-xs);
  }
  .reset-meta {
    flex: 1 1 auto;
    max-width: 100%;
    display: flex;
    align-items: baseline;
    gap: 5px;
    min-width: 0;
    color: var(--ink-2);
  }
  .reset-meta :global(svg) {
    flex: none;
    align-self: center;
  }
  .when {
    flex: 1;
    color: var(--ink-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .unavailable {
    flex: none;
    font-size: var(--fs-xs);
  }
  .reset-meta.soon, .reset-meta.soon .when {
    color: var(--warn);
    font-weight: 500;
  }
  .deal-alert-link {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 0;
    border: none;
    background: transparent;
    font-family: inherit;
    font-size: var(--fs-xs);
    color: var(--warn);
    white-space: nowrap;
    cursor: pointer;
    line-height: inherit;
    transition: opacity var(--dur-fast) var(--ease);
  }
  .deal-alert-link:hover {
    text-decoration: underline;
    opacity: 0.85;
  }
  [data-level="critical"] .deal-alert-link {
    color: var(--crit);
  }
  .right {
    color: var(--ink-2);
    margin-left: auto;
    white-space: nowrap;
  }
  .balance {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    font-size: var(--fs-sm);
    color: var(--ink-2);
  }
  .balance .value {
    font-weight: 600;
    color: var(--ink);
  }
  .balance .of {
    font-weight: 400;
    color: var(--ink-3);
  }
  .muted {
    margin: 0;
    font-size: var(--fs-sm);
    color: var(--ink-3);
  }
  .issue p {
    margin: 0;
  }
  .issue-title {
    font-weight: 500;
  }
  .issue-body {
    margin-top: 2px !important;
    font-size: var(--fs-sm);
    color: var(--ink-2);
    user-select: text;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s-2);
    margin-top: var(--s-3);
  }
</style>
