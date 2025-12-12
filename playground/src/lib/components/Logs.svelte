<script lang="ts">
  interface Props {
    logs: string[];
  }

  let { logs }: Props = $props();

  function escapeHtml(str: string): string {
    return str
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#039;');
  }
</script>

<div class="logs">
  {#each logs.slice(-20) as log}
    <div class="log-entry">{escapeHtml(log)}</div>
  {/each}
  {#if logs.length === 0}
    <div class="no-logs">No logs yet</div>
  {/if}
</div>

<style>
  .logs {
    font-family: monospace;
    font-size: 0.7rem;
    line-height: 1.4;
  }

  .log-entry {
    padding: 0.2rem 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
  }

  .log-entry:last-child {
    border-bottom: none;
  }

  .no-logs {
    color: #888;
  }
</style>
