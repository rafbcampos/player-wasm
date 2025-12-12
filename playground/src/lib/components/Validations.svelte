<script lang="ts">
  import type { ValidationResult } from '../../types/player';

  interface Props {
    validations: ValidationResult[];
  }

  let { validations }: Props = $props();
</script>

{#if validations.length === 0}
  <div class="no-errors">No validation errors</div>
{:else}
  {#each validations as validation}
    <div class="validation-item {validation.severity}">
      <div class="message">{validation.message}</div>
      <div class="meta">
        {validation.binding} ({validation.validatorType})
      </div>
    </div>
  {/each}
{/if}

<style>
  .no-errors {
    color: #888;
    font-size: 0.85rem;
  }

  .validation-item {
    padding: 0.5rem;
    border-radius: 4px;
    margin-bottom: 0.5rem;
  }

  .validation-item.error {
    background: rgba(233, 69, 96, 0.2);
    border-left: 3px solid #e94560;
  }

  .validation-item.warning {
    background: rgba(255, 193, 7, 0.2);
    border-left: 3px solid #ffc107;
  }

  .message {
    color: #eee;
    font-size: 0.85rem;
  }

  .meta {
    color: #888;
    font-size: 0.75rem;
    margin-top: 0.25rem;
    font-family: monospace;
  }
</style>
