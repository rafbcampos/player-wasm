<script lang="ts">
  import type { StateInfo as StateInfoType } from '../../types/player';

  interface Props {
    stateInfo: StateInfoType | null;
  }

  let { stateInfo }: Props = $props();
</script>

{#if !stateInfo}
  <div class="state-item">
    <span class="state-label">No state</span>
  </div>
{:else}
  <div class="state-item">
    <span class="state-label">Flow ID</span>
    <span class="state-value">{stateInfo.flowId}</span>
  </div>
  <div class="state-item">
    <span class="state-label">State ID</span>
    <span class="state-value">{stateInfo.stateId}</span>
  </div>
  <div class="state-item">
    <span class="state-label">Type</span>
    <span class="state-value">{stateInfo.stateType}</span>
  </div>
  {#if stateInfo.viewRef}
    <div class="state-item">
      <span class="state-label">View Ref</span>
      <span class="state-value">{stateInfo.viewRef}</span>
    </div>
  {/if}
{/if}

<style>
  .state-item {
    display: flex;
    justify-content: space-between;
    padding: 0.5rem 0;
    border-bottom: 1px solid #0f3460;
  }

  .state-item:last-child {
    border-bottom: none;
  }

  .state-label {
    color: #888;
    font-size: 0.85rem;
  }

  .state-value {
    color: #eee;
    font-size: 0.85rem;
    font-family: monospace;
  }
</style>
