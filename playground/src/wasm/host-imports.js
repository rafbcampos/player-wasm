// Host callback implementations for the WASM module
// This file is mapped by jco transpilation to provide host:callbacks imports

// Global handlers that the app can set
let handlers = {
  onStateChange: null,
  onDataChange: null,
  onValidationChange: null,
  onFlowStart: null,
  onFlowEnd: null,
  onError: null,
  renderAsset: null,
  callExpressionFunction: null,
  callValidator: null,
  callFormatter: null,
  callDeformatter: null,
  handleExternalState: null,
};

export function setHandlers(newHandlers) {
  handlers = { ...handlers, ...newHandlers };
}

// Host callback implementations
export function renderAsset(assetJson) {
  if (handlers.renderAsset) {
    return handlers.renderAsset(assetJson);
  }
  // Default: return the JSON as-is
  return { tag: 'ok', val: assetJson };
}

export function callExpressionFunction(name, argsJson) {
  if (handlers.callExpressionFunction) {
    return handlers.callExpressionFunction(name, argsJson);
  }

  try {
    const args = JSON.parse(argsJson);

    switch (name) {
      case 'date': {
        const format = String(args[0] || 'YYYY-MM-DD');
        const date = args[1] ? new Date(String(args[1])) : new Date();
        const result = format
          .replace('YYYY', String(date.getFullYear()))
          .replace('MM', String(date.getMonth() + 1).padStart(2, '0'))
          .replace('DD', String(date.getDate()).padStart(2, '0'));
        return { tag: 'ok', val: JSON.stringify(result) };
      }
      case 'currency': {
        const amount = Number(args[0]) || 0;
        const currency = String(args[1] || 'USD');
        const formatted = new Intl.NumberFormat('en-US', {
          style: 'currency',
          currency,
        }).format(amount);
        return { tag: 'ok', val: JSON.stringify(formatted) };
      }
      default:
        return { tag: 'err', val: `Unknown function: ${name}` };
    }
  } catch (e) {
    return { tag: 'err', val: e.message || 'Function error' };
  }
}

export function callValidator(name, valueJson, optionsJson) {
  if (handlers.callValidator) {
    return handlers.callValidator(name, valueJson, optionsJson);
  }

  try {
    const value = JSON.parse(valueJson);
    const options = JSON.parse(optionsJson);

    switch (name) {
      case 'phone': {
        const phoneRegex = /^\+?[1-9]\d{1,14}$/;
        if (value && !phoneRegex.test(String(value))) {
          return {
            tag: 'ok',
            val: [
              {
                binding: options.binding || '',
                validatorType: 'phone',
                severity: 'error',
                message: options.message || 'Invalid phone number format',
                blocking: true,
              },
            ],
          };
        }
        return { tag: 'ok', val: [] };
      }
      default:
        return { tag: 'err', val: `Unknown validator: ${name}` };
    }
  } catch (e) {
    return { tag: 'err', val: e.message || 'Validator error' };
  }
}

export function callFormatter(name, valueJson, optionsJson) {
  if (handlers.callFormatter) {
    return handlers.callFormatter(name, valueJson, optionsJson);
  }

  try {
    const value = JSON.parse(valueJson);
    const options = JSON.parse(optionsJson);

    switch (name) {
      case 'phone': {
        const digits = String(value || '').replace(/\D/g, '');
        if (digits.length === 10) {
          return {
            tag: 'ok',
            val: `(${digits.slice(0, 3)}) ${digits.slice(3, 6)}-${digits.slice(6)}`,
          };
        }
        return { tag: 'ok', val: String(value) };
      }
      case 'date': {
        const date = new Date(value);
        const format = options.format || 'MM/DD/YYYY';
        const result = format
          .replace('YYYY', String(date.getFullYear()))
          .replace('MM', String(date.getMonth() + 1).padStart(2, '0'))
          .replace('DD', String(date.getDate()).padStart(2, '0'));
        return { tag: 'ok', val: result };
      }
      default:
        return { tag: 'err', val: `Unknown formatter: ${name}` };
    }
  } catch (e) {
    return { tag: 'err', val: e.message || 'Formatter error' };
  }
}

export function callDeformatter(name, valueJson, _optionsJson) {
  if (handlers.callDeformatter) {
    return handlers.callDeformatter(name, valueJson, _optionsJson);
  }

  try {
    const value = JSON.parse(valueJson);

    switch (name) {
      case 'phone': {
        const digits = String(value || '').replace(/\D/g, '');
        return { tag: 'ok', val: JSON.stringify(digits) };
      }
      default:
        return { tag: 'err', val: `Unknown deformatter: ${name}` };
    }
  } catch (e) {
    return { tag: 'err', val: e.message || 'Deformatter error' };
  }
}

export function handleExternalState(refId, stateJson) {
  if (handlers.handleExternalState) {
    return handlers.handleExternalState(refId, stateJson);
  }
  console.log(`[External State] ${refId}:`, JSON.parse(stateJson));
  return { tag: 'ok', val: 'done' };
}

export function onStateChange(info) {
  console.log('[State Change]', info);
  if (handlers.onStateChange) {
    handlers.onStateChange(info);
  }
}

export function onDataChange(binding, oldValueJson, newValueJson) {
  console.log('[Data Change]', binding, oldValueJson, '->', newValueJson);
  if (handlers.onDataChange) {
    handlers.onDataChange(binding, oldValueJson, newValueJson);
  }
}

export function onValidationChange(results) {
  console.log('[Validation]', results);
  if (handlers.onValidationChange) {
    handlers.onValidationChange(results);
  }
}

export function onFlowStart(flowId) {
  console.log('[Flow Start]', flowId);
  if (handlers.onFlowStart) {
    handlers.onFlowStart(flowId);
  }
}

export function onFlowEnd(flowId, outcome) {
  console.log('[Flow End]', flowId, outcome);
  if (handlers.onFlowEnd) {
    handlers.onFlowEnd(flowId, outcome);
  }
}

export function onError(error) {
  console.error('[Player Error]', error);
  if (handlers.onError) {
    handlers.onError(error);
  }
}

export function logInfo(message) {
  console.info('[Player]', message);
}

export function logDebug(message) {
  console.debug('[Player Debug]', message);
}

export function logWarn(message) {
  console.warn('[Player Warning]', message);
}

export function logError(message) {
  console.error('[Player Error]', message);
}
