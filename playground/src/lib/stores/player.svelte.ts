import { setHostCallbacks, createPlayer } from '../../wasm/loader';
import type {
  Player,
  StateInfo,
  ValidationResult,
  FlowResult,
  PlayerErrorInfo,
} from '../../types/player';
import { fixtures } from '../../fixtures';

// App state using Svelte 5 runes-compatible structure
class PlayerStore {
  currentFlowName = $state<string | null>(null);
  player = $state<Player | null>(null);
  stateInfo = $state<StateInfo | null>(null);
  validations = $state<ValidationResult[]>([]);
  data = $state<Record<string, unknown>>({});
  view = $state<Record<string, unknown> | null>(null);
  flowResult = $state<FlowResult | null>(null);
  logs = $state<string[]>([]);

  constructor() {
    // Set up host callbacks that update the store state
    setHostCallbacks({
      onStateChange: (info: StateInfo) => {
        this.stateInfo = info;
      },
      onDataChange: (binding: string, oldValue: string, newValue: string) => {
        try {
          this.data = { ...this.data, [binding]: JSON.parse(newValue) };
        } catch {
          this.data = { ...this.data, [binding]: newValue };
        }
        this.logs = [...this.logs, `[Data] ${binding}: ${oldValue} -> ${newValue}`];
      },
      onValidationChange: (results: ValidationResult[]) => {
        this.validations = results;
      },
      onFlowStart: (flowId: string) => {
        this.logs = [...this.logs, `[Flow Start] ${flowId}`];
      },
      onFlowEnd: (flowId: string, outcome?: string) => {
        this.logs = [...this.logs, `[Flow End] ${flowId} with outcome: ${outcome || 'none'}`];
        // Update flow result after the borrow is released
        queueMicrotask(() => {
          if (this.player) {
            this.flowResult = this.player.flowResult() ?? null;
          }
        });
      },
      onError: (error: PlayerErrorInfo) => {
        this.logs = [...this.logs, `[Error] ${error.code}: ${error.message}`];
      },
      renderAsset: (assetJson: string) => {
        return { tag: 'ok' as const, val: assetJson };
      },
      callExpressionFunction: (name: string, argsJson: string) => {
        try {
          const args = JSON.parse(argsJson) as unknown[];
          switch (name) {
            case 'date': {
              const formatArg = args[0];
              const format = typeof formatArg === 'string' ? formatArg : 'YYYY-MM-DD';
              const dateArg = args[1];
              const dateInput =
                typeof dateArg === 'string' || typeof dateArg === 'number' ? dateArg : undefined;
              const date = dateInput !== undefined ? new Date(dateInput) : new Date();
              const result = format
                .replace('YYYY', String(date.getFullYear()))
                .replace('MM', String(date.getMonth() + 1).padStart(2, '0'))
                .replace('DD', String(date.getDate()).padStart(2, '0'));
              return { tag: 'ok' as const, val: JSON.stringify(result) };
            }
            default:
              return { tag: 'err' as const, val: `Unknown function: ${name}` };
          }
        } catch (e) {
          return { tag: 'err' as const, val: e instanceof Error ? e.message : 'Function error' };
        }
      },
      callValidator: (_name: string, _valueJson: string, _optionsJson: string) => {
        return { tag: 'ok' as const, val: [] as ValidationResult[] };
      },
      callFormatter: (_name: string, valueJson: string, _optionsJson: string) => {
        return { tag: 'ok' as const, val: JSON.parse(valueJson) as string };
      },
      callDeformatter: (_name: string, valueJson: string, _optionsJson: string) => {
        return { tag: 'ok' as const, val: valueJson };
      },
      handleExternalState: (refId: string, stateJson: string) => {
        console.log(`[External State] ${refId}:`, JSON.parse(stateJson));
        return { tag: 'ok' as const, val: 'done' };
      },
      logInfo: (message: string) => console.info('[Player]', message),
      logDebug: (message: string) => console.debug('[Player Debug]', message),
      logWarn: (message: string) => console.warn('[Player Warning]', message),
      logError: (message: string) => console.error('[Player Error]', message),
    });
  }

  selectFlow(flowName: string): void {
    const flow = fixtures.find((f) => f.name === flowName);
    if (!flow) return;

    // Reset state
    this.currentFlowName = flowName;
    this.player = createPlayer();
    this.stateInfo = null;
    this.validations = [];
    this.data = {};
    this.view = null;
    this.flowResult = null;
    this.logs = [];

    // Start the flow
    const result = this.player.start(JSON.stringify(flow.content));
    if (result.tag === 'err') {
      this.logs = [...this.logs, `[Error] Failed to start flow: ${result.val.message}`];
    } else {
      // Get initial data from the player
      const dataResult = this.player.getData('');
      if (dataResult.tag === 'ok') {
        try {
          this.data = JSON.parse(dataResult.val) as Record<string, unknown>;
        } catch {
          this.data = {};
        }
      }

      // Get initial view
      const viewJson = this.player.currentView();
      if (viewJson) {
        this.view = JSON.parse(viewJson);
      }
    }
  }

  setData(binding: string, value: unknown): void {
    if (!this.player) return;

    const result = this.player.setData(binding, JSON.stringify(value));
    if (result.tag === 'err') {
      this.logs = [...this.logs, `[Error] Failed to set data: ${result.val.message}`];
    }

    // Refresh view
    const viewJson = this.player.currentView();
    if (viewJson) {
      this.view = JSON.parse(viewJson);
    }
  }

  transition(action: string): void {
    if (!this.player) return;

    const result = this.player.transition(action);
    if (result.tag === 'err') {
      this.logs = [...this.logs, `[Error] Transition failed: ${result.val.message}`];
    }

    // Refresh view
    const viewJson = this.player.currentView();
    if (viewJson) {
      this.view = JSON.parse(viewJson);
    }
  }

  restart(): void {
    if (!this.currentFlowName) return;
    this.selectFlow(this.currentFlowName);
  }

  evaluateExpression(expression: string): { ok: boolean; result: string } {
    if (!this.player) return { ok: false, result: 'No player' };

    const trimmed = expression.trim();

    // Handle pure binding reference like {{name}}
    if (
      trimmed.startsWith('{{') &&
      trimmed.endsWith('}}') &&
      trimmed.match(/\{\{/g)?.length === 1
    ) {
      const binding = trimmed.slice(2, -2);
      const res = this.player.getData(binding);
      if (res.tag === 'ok') {
        return { ok: true, result: res.val };
      } else {
        return { ok: false, result: `Error: ${res.val.message}` };
      }
    }

    // Handle expression like @[1 + 1]@
    const res = this.player.evaluateExpression(expression);
    if (res.tag === 'ok') {
      return { ok: true, result: res.val };
    } else {
      return { ok: false, result: `Error: ${res.val.message}` };
    }
  }

  setRootData(newData: Record<string, unknown>): void {
    if (!this.player) return;

    for (const [key, value] of Object.entries(newData)) {
      const result = this.player.setData(key, JSON.stringify(value));
      if (result.tag === 'err') {
        this.logs = [...this.logs, `[Error] Failed to set ${key}: ${result.val.message}`];
      }
    }

    // Refresh view
    const viewJson = this.player.currentView();
    if (viewJson) {
      this.view = JSON.parse(viewJson);
    }
  }
}

// Export a singleton instance
export const playerStore = new PlayerStore();
