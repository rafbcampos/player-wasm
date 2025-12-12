<script lang="ts">
  import { playerStore } from './lib/stores/player.svelte';
  import { fixtures } from './fixtures';
  import AssetRenderer from './lib/components/AssetRenderer.svelte';
  import StateInfo from './lib/components/StateInfo.svelte';
  import Validations from './lib/components/Validations.svelte';
  import DataEditor from './lib/components/DataEditor.svelte';
  import ExpressionTester from './lib/components/ExpressionTester.svelte';
  import Logs from './lib/components/Logs.svelte';

  function handleFlowSelect(event: Event) {
    const select = event.target as HTMLSelectElement;
    if (select.value) {
      playerStore.selectFlow(select.value);
    }
  }

  function handleRestart() {
    playerStore.restart();
  }
</script>

<div id="app">
  <header class="header">
    <h1>Player WASM Playground</h1>
    <div class="header-controls">
      <select onchange={handleFlowSelect}>
        <option value="">Select a flow...</option>
        {#each fixtures as fixture}
          <option value={fixture.name} selected={playerStore.currentFlowName === fixture.name}>
            {fixture.name}
          </option>
        {/each}
      </select>
      <button class="primary" onclick={handleRestart} disabled={!playerStore.currentFlowName}>
        Restart
      </button>
    </div>
  </header>

  <main class="main-content">
    <section class="view-area">
      <div class="view-container">
        {#if !playerStore.player}
          <div class="loading">Select a flow to begin</div>
        {:else if playerStore.flowResult}
          <div class="asset asset-info">
            <h2>Flow Completed</h2>
            <p>Outcome: <strong>{playerStore.flowResult.outcome || 'none'}</strong></p>
            <pre>{playerStore.flowResult.dataJson}</pre>
          </div>
        {:else if !playerStore.view}
          <div class="loading">No view available</div>
        {:else}
          <AssetRenderer asset={playerStore.view} validations={playerStore.validations} />
        {/if}
      </div>
    </section>

    <aside class="sidebar">
      <div class="panel">
        <div class="panel-header">State Info</div>
        <div class="panel-content">
          <StateInfo stateInfo={playerStore.stateInfo} />
        </div>
      </div>

      <div class="panel">
        <div class="panel-header">Validations</div>
        <div class="panel-content">
          <Validations validations={playerStore.validations} />
        </div>
      </div>

      <div class="panel">
        <div class="panel-header">Data Model</div>
        <div class="panel-content">
          <DataEditor data={playerStore.data} />
        </div>
      </div>

      <div class="panel">
        <div class="panel-header">Expression Tester</div>
        <div class="panel-content">
          <ExpressionTester />
        </div>
      </div>

      <div class="panel">
        <div class="panel-header">Logs</div>
        <div class="panel-content logs-panel">
          <Logs logs={playerStore.logs} />
        </div>
      </div>
    </aside>
  </main>

  <footer class="footer">
    <span>Player State: {playerStore.player?.state() || 'not-started'}</span>
    <span>WASM: Real Player</span>
  </footer>
</div>

<style>
  :global(*) {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
  }

  :global(body) {
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, sans-serif;
    background: #1a1a2e;
    color: #eee;
    min-height: 100vh;
  }

  #app {
    display: flex;
    flex-direction: column;
    min-height: 100vh;
  }

  .header {
    background: #16213e;
    padding: 1rem 2rem;
    display: flex;
    justify-content: space-between;
    align-items: center;
    border-bottom: 1px solid #0f3460;
  }

  .header h1 {
    font-size: 1.5rem;
    color: #e94560;
  }

  .header-controls {
    display: flex;
    gap: 1rem;
    align-items: center;
  }

  .header-controls select {
    padding: 0.5rem 1rem;
    border-radius: 4px;
    border: 1px solid #0f3460;
    background: #1a1a2e;
    color: #eee;
    font-size: 0.9rem;
    min-width: 200px;
  }

  .header-controls button {
    padding: 0.5rem 1rem;
    border-radius: 4px;
    border: none;
    cursor: pointer;
    font-size: 0.9rem;
  }

  .header-controls button.primary {
    background: #e94560;
    color: white;
  }

  .header-controls button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .main-content {
    display: flex;
    flex: 1;
    gap: 1rem;
    padding: 1rem;
  }

  .view-area {
    flex: 2;
    background: #16213e;
    border-radius: 8px;
    padding: 1.5rem;
    min-height: 400px;
  }

  .view-container {
    max-width: 600px;
    margin: 0 auto;
  }

  .sidebar {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 1rem;
    max-width: 400px;
  }

  .panel {
    background: #16213e;
    border-radius: 8px;
    overflow: hidden;
  }

  .panel-header {
    background: #0f3460;
    padding: 0.75rem 1rem;
    font-weight: 600;
    font-size: 0.85rem;
    color: #e94560;
  }

  .panel-content {
    padding: 1rem;
  }

  .logs-panel {
    max-height: 150px;
    overflow-y: auto;
    font-family: monospace;
    font-size: 0.7rem;
  }

  .loading {
    color: #888;
    text-align: center;
    padding: 2rem;
  }

  .footer {
    background: #16213e;
    padding: 0.75rem 2rem;
    display: flex;
    justify-content: space-between;
    font-size: 0.8rem;
    color: #888;
    border-top: 1px solid #0f3460;
  }

  :global(.asset) {
    margin-bottom: 1rem;
  }

  :global(.asset-info) {
    background: #0f3460;
    padding: 1rem;
    border-radius: 8px;
  }

  :global(.asset-info h2) {
    color: #e94560;
    margin-bottom: 0.5rem;
    font-size: 1.2rem;
  }

  :global(.asset-info p) {
    color: #ccc;
    margin-bottom: 0.5rem;
  }

  :global(.asset-input) {
    margin-bottom: 1rem;
  }

  :global(.asset-input label) {
    display: block;
    margin-bottom: 0.5rem;
    color: #ccc;
    font-size: 0.9rem;
  }

  :global(.asset-input input),
  :global(.asset-input textarea) {
    width: 100%;
    padding: 0.75rem;
    border-radius: 4px;
    border: 1px solid #0f3460;
    background: #1a1a2e;
    color: #eee;
    font-size: 1rem;
  }

  :global(.asset-input input:focus),
  :global(.asset-input textarea:focus) {
    outline: none;
    border-color: #e94560;
  }

  :global(.asset-input.has-error input),
  :global(.asset-input.has-error textarea) {
    border-color: #e94560;
  }

  :global(.error-message) {
    color: #e94560;
    font-size: 0.8rem;
    margin-top: 0.5rem;
  }

  :global(.asset-button) {
    display: inline-block;
    margin-right: 0.5rem;
    margin-bottom: 0.5rem;
  }

  :global(.asset-button button) {
    padding: 0.75rem 1.5rem;
    border-radius: 4px;
    border: none;
    cursor: pointer;
    font-size: 1rem;
    background: #e94560;
    color: white;
  }

  :global(.asset-button button:hover) {
    background: #d63850;
  }

  :global(.asset-text) {
    color: #ccc;
    margin-bottom: 1rem;
  }

  :global(.asset-collection) {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  :global(.asset-image img) {
    max-width: 100%;
    border-radius: 4px;
  }
</style>
