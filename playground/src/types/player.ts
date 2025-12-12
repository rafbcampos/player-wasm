// TypeScript types matching the simplified WIT interface (using JSON strings)

export type ValidationSeverity = 'error' | 'warning';
export type DisplayTarget = 'page' | 'section' | 'field';

export interface ValidationResult {
  binding: string;
  validatorType: string;
  severity: ValidationSeverity;
  message: string;
  displayTarget?: DisplayTarget;
  blocking: boolean;
}

export type StateType = 'view' | 'action' | 'async-action' | 'external' | 'flow' | 'end';

export interface StateInfo {
  flowId: string;
  stateId: string;
  stateType: StateType;
  viewRef?: string;
}

export type PlayerState = 'not-started' | 'in-progress' | 'completed' | 'error';

export interface FlowResult {
  outcome?: string;
  dataJson: string;
}

export type ErrorCode =
  | 'parse-error'
  | 'binding-error'
  | 'expression-error'
  | 'navigation-error'
  | 'validation-error'
  | 'type-error'
  | 'external-error'
  | 'host-error'
  | 'internal-error';

export interface PlayerErrorInfo {
  code: ErrorCode;
  message: string;
  context?: string;
  binding?: string;
  expression?: string;
  position?: number;
}

// Host callbacks interface
export interface HostCallbacks {
  renderAsset(assetJson: string): { tag: 'ok'; val: string } | { tag: 'err'; val: string };
  callExpressionFunction(
    name: string,
    argsJson: string
  ): { tag: 'ok'; val: string } | { tag: 'err'; val: string };
  callValidator(
    name: string,
    valueJson: string,
    optionsJson: string
  ): { tag: 'ok'; val: ValidationResult[] } | { tag: 'err'; val: string };
  callFormatter(
    name: string,
    valueJson: string,
    optionsJson: string
  ): { tag: 'ok'; val: string } | { tag: 'err'; val: string };
  callDeformatter(
    name: string,
    valueJson: string,
    optionsJson: string
  ): { tag: 'ok'; val: string } | { tag: 'err'; val: string };
  handleExternalState(
    refId: string,
    stateJson: string
  ): { tag: 'ok'; val: string } | { tag: 'err'; val: string };
  onStateChange(info: StateInfo): void;
  onDataChange(binding: string, oldValueJson: string, newValueJson: string): void;
  onValidationChange(results: ValidationResult[]): void;
  onFlowStart(flowId: string): void;
  onFlowEnd(flowId: string, outcome?: string): void;
  onError(error: PlayerErrorInfo): void;
  logInfo(message: string): void;
  logDebug(message: string): void;
  logWarn(message: string): void;
  logError(message: string): void;
}

// Player interface using JSON strings
export interface Player {
  start(flowJson: string): { tag: 'ok' } | { tag: 'err'; val: PlayerErrorInfo };
  state(): PlayerState;
  currentView(): string | undefined;
  currentStateInfo(): StateInfo | undefined;
  getData(binding: string): { tag: 'ok'; val: string } | { tag: 'err'; val: PlayerErrorInfo };
  setData(binding: string, valueJson: string): { tag: 'ok' } | { tag: 'err'; val: PlayerErrorInfo };
  deleteData(binding: string): { tag: 'ok' } | { tag: 'err'; val: PlayerErrorInfo };
  transition(action: string): { tag: 'ok' } | { tag: 'err'; val: PlayerErrorInfo };
  getValidations(binding?: string): ValidationResult[];
  validate(): ValidationResult[];
  flowResult(): FlowResult | undefined;
  subscribe(binding: string): bigint;
  unsubscribe(subscriptionId: bigint): void;
  registerFunction(name: string): void;
  registerValidator(name: string): void;
  registerFormatter(name: string): void;
  evaluateExpression(
    expression: string
  ): { tag: 'ok'; val: string } | { tag: 'err'; val: PlayerErrorInfo };
}

// View/Asset types from flow JSON
export interface FlowView {
  id: string;
  type?: string;
  [key: string]: unknown;
}

export interface Flow {
  id: string;
  data?: Record<string, unknown>;
  navigation?: Record<string, unknown>;
  views?: FlowView[];
  schema?: Record<string, unknown>;
}
