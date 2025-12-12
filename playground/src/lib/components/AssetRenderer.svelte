<script lang="ts">
  import { playerStore } from '../stores/player.svelte';
  import type { ValidationResult } from '../../types/player';
  import Self from './AssetRenderer.svelte';

  interface Props {
    asset: Record<string, unknown>;
    validations: ValidationResult[];
  }

  let { asset, validations }: Props = $props();

  // Get errors for a specific binding
  function getErrors(binding: string | undefined): ValidationResult[] {
    if (!binding) return [];
    return validations.filter((v) => v.binding === binding && v.severity === 'error');
  }

  function handleInput(event: Event, binding: string) {
    const target = event.target as HTMLInputElement;
    playerStore.setData(binding, target.value);
  }

  function handleNumberInput(event: Event, binding: string) {
    const target = event.target as HTMLInputElement;
    const value = target.value === '' ? null : Number(target.value);
    playerStore.setData(binding, value);
  }

  function handleTransition(action: string) {
    playerStore.transition(action);
  }

  // Get child assets from various possible field names
  function getChildren(asset: Record<string, unknown>): Record<string, unknown>[] {
    const values = asset.values ?? asset.items ?? asset.assets;
    if (Array.isArray(values)) {
      return values as Record<string, unknown>[];
    }
    return [];
  }
</script>

{#if asset.type === 'text'}
  <div class="asset asset-text">
    {asset.value ?? ''}
  </div>
{:else if asset.type === 'input'}
  {@const binding = asset.binding as string | undefined}
  {@const errors = getErrors(binding)}
  {@const hasError = errors.length > 0}
  {@const inputType = (asset.inputType as string) || 'text'}
  {#key binding}
    <div class="asset asset-input" class:has-error={hasError}>
      <label>
        {asset.label ?? binding ?? 'Input'}
        {#if inputType === 'textarea'}
          <textarea
            placeholder={(asset.placeholder as string) ?? ''}
            value={(asset.value as string) ?? ''}
            oninput={(e) => binding && handleInput(e, binding)}
          ></textarea>
        {:else if inputType === 'number'}
          <input
            type="number"
            placeholder={(asset.placeholder as string) ?? ''}
            value={(asset.value as string) ?? ''}
            oninput={(e) => binding && handleNumberInput(e, binding)}
          />
        {:else}
          <input
            type={inputType}
            placeholder={(asset.placeholder as string) ?? ''}
            value={(asset.value as string) ?? ''}
            oninput={(e) => binding && handleInput(e, binding)}
          />
        {/if}
      </label>
      {#each errors as error}
        <div class="error-message">{error.message}</div>
      {/each}
    </div>
  {/key}
{:else if asset.type === 'action' || asset.type === 'button'}
  <div class="asset asset-button">
    <button onclick={() => handleTransition(asset.value as string)}>
      {asset.label ?? asset.value ?? 'Action'}
    </button>
  </div>
{:else if asset.type === 'collection'}
  <div class="asset asset-collection">
    {#each getChildren(asset) as child}
      <Self asset={child} {validations} />
    {/each}
  </div>
{:else if asset.type === 'info'}
  <div class="asset asset-info">
    {#if asset.title}
      <h2>{asset.title}</h2>
    {/if}
    {#if asset.text}
      <p>{asset.text}</p>
    {/if}
  </div>
{:else if asset.type === 'image'}
  <div class="asset asset-image">
    {#if asset.src}
      <img src={asset.src as string} alt={(asset.alt as string) ?? ''} />
    {/if}
    {#if asset.caption}
      <p class="caption">{asset.caption}</p>
    {/if}
  </div>
{:else}
  <div class="asset asset-unknown">
    Unknown asset type: {asset.type}
    <pre>{JSON.stringify(asset, null, 2)}</pre>
  </div>
{/if}
