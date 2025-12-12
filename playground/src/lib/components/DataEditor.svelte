<script lang="ts">
  import { playerStore } from '../stores/player.svelte';

  interface Props {
    data: Record<string, unknown>;
  }

  let { data }: Props = $props();

  let editValue = $state('');
  let isEditing = $state(false);
  let error = $state<string | null>(null);

  // Update editValue when data changes (but not while editing)
  $effect(() => {
    if (!isEditing) {
      editValue = JSON.stringify(data, null, 2);
    }
  });

  function startEditing() {
    isEditing = true;
    error = null;
  }

  function applyChanges() {
    try {
      const newData = JSON.parse(editValue);
      playerStore.setRootData(newData);
      isEditing = false;
      error = null;
    } catch (e) {
      error = e instanceof Error ? e.message : 'Invalid JSON';
    }
  }

  function cancelEditing() {
    isEditing = false;
    editValue = JSON.stringify(data, null, 2);
    error = null;
  }
</script>

<div class="data-editor">
  <textarea
    class:editing={isEditing}
    class:error={!!error}
    bind:value={editValue}
    onfocus={startEditing}
    rows="8"
  ></textarea>
  {#if error}
    <div class="error-text">{error}</div>
  {/if}
  {#if isEditing}
    <div class="buttons">
      <button class="apply" onclick={applyChanges}>Apply</button>
      <button class="cancel" onclick={cancelEditing}>Cancel</button>
    </div>
  {/if}
</div>

<style>
  .data-editor {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  textarea {
    width: 100%;
    font-family: monospace;
    font-size: 0.75rem;
    padding: 0.5rem;
    border-radius: 4px;
    border: 1px solid #0f3460;
    background: #1a1a2e;
    color: #eee;
    resize: vertical;
    min-height: 100px;
  }

  textarea:focus {
    outline: none;
    border-color: #e94560;
  }

  textarea.editing {
    border-color: #4a9eff;
  }

  textarea.error {
    border-color: #e94560;
  }

  .error-text {
    color: #e94560;
    font-size: 0.75rem;
  }

  .buttons {
    display: flex;
    gap: 0.5rem;
  }

  .buttons button {
    padding: 0.4rem 0.75rem;
    border-radius: 4px;
    border: none;
    cursor: pointer;
    font-size: 0.8rem;
  }

  .buttons .apply {
    background: #4a9eff;
    color: white;
  }

  .buttons .cancel {
    background: #444;
    color: #eee;
  }
</style>
