<script lang="ts">
  import { playerStore } from '../stores/player.svelte';

  let expression = $state('');
  let result = $state('');
  let isError = $state(false);

  function evaluate() {
    if (!expression.trim()) {
      result = '';
      isError = false;
      return;
    }

    const res = playerStore.evaluateExpression(expression);
    result = res.result;
    isError = !res.ok;
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === 'Enter') {
      evaluate();
    }
  }
</script>

<div class="expr-tester">
  <div class="input-row">
    <input
      type="text"
      bind:value={expression}
      onkeydown={handleKeydown}
      placeholder={'@[1 + 2]@ or {{binding}}'}
    />
    <button onclick={evaluate}>Eval</button>
  </div>
  {#if result}
    <pre class:error={isError}>{result}</pre>
  {/if}
</div>

<style>
  .expr-tester {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .input-row {
    display: flex;
    gap: 0.5rem;
  }

  input {
    flex: 1;
    padding: 0.5rem;
    border-radius: 4px;
    border: 1px solid #0f3460;
    background: #1a1a2e;
    color: #eee;
    font-family: monospace;
    font-size: 0.8rem;
  }

  input:focus {
    outline: none;
    border-color: #e94560;
  }

  button {
    padding: 0.5rem 0.75rem;
    border-radius: 4px;
    border: none;
    background: #4a9eff;
    color: white;
    cursor: pointer;
    font-size: 0.8rem;
  }

  button:hover {
    background: #3a8eef;
  }

  pre {
    background: #0f3460;
    padding: 0.5rem;
    border-radius: 4px;
    font-size: 0.75rem;
    overflow-x: auto;
    white-space: pre-wrap;
    word-break: break-all;
  }

  pre.error {
    color: #e94560;
  }
</style>
