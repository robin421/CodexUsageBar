<script lang="ts">
  import type { Level } from "../lib/types";

  let {
    used,
    level = "normal",
    label = "",
    valueText,
  }: {
    used: number;
    level?: Level;
    label?: string;
    valueText: string;
  } = $props();

  const pct = $derived(
    Math.max(0, Math.min(100, used))
  );
</script>

<div
  class="meter-wrap"
  data-level={level}
  role="meter"
  aria-label={label}
  aria-valuemin="0"
  aria-valuemax="100"
  aria-valuenow={Math.round(pct)}
  aria-valuetext={valueText}
>
  <div class="track">
    <div class="fill" style:width="{pct}%"></div>
  </div>
</div>

<style>
  .meter-wrap {
    position: relative;
    width: 100%;
    padding: 3px 0;
  }
  .track {
    position: relative;
    height: var(--meter-h, 4px);
    border-radius: 99px;
    background: var(--inset);
  }
  .fill {
    height: 100%;
    min-width: 0;
    border-radius: inherit;
    background: var(--ok-fill);
    transition: width 400ms var(--ease);
  }
  [data-level="warning"] .fill { background: var(--warn-fill); }
  [data-level="critical"] .fill { background: var(--crit-fill); }
  @media (prefers-reduced-motion: reduce) {
    .fill { transition: none; }
  }
</style>
