# Player WASM

A high-performance WebAssembly Player UI engine written in Rust, implementing a state machine-driven navigation system with reactive data binding, expression evaluation, and validation.

## Overview

Player WASM is a portable, embeddable UI orchestration engine that can run in any WebAssembly-compatible environment. It provides:

- **State Machine Navigation**: Flow-based navigation with VIEW, ACTION, EXTERNAL, ASYNC_ACTION, FLOW, and END states
- **Reactive Data Model**: JSON-based data store with subscriptions and change tracking
- **Expression Engine**: Full expression parsing and evaluation with binding resolution
- **Validation System**: Schema-based validation with built-in and custom validators
- **View Resolution**: Dynamic view rendering with binding interpolation and template expansion

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
player-wasm = { path = "path/to/player-wasm" }
```

## Quick Start

```rust
use player_wasm::player::{Player, NoOpPlayerCallbacks, PlayerState};
use serde_json::json;

fn main() {
    // Create a player instance
    let mut player = Player::new(NoOpPlayerCallbacks);

    // Define a simple flow
    let flow_json = r#"{
        "id": "hello-world",
        "data": { "name": "" },
        "navigation": {
            "BEGIN": "FLOW_1",
            "FLOW_1": {
                "startState": "VIEW_Input",
                "VIEW_Input": {
                    "state_type": "VIEW",
                    "ref": "input-view",
                    "transitions": { "submit": "END_Done" }
                },
                "END_Done": {
                    "state_type": "END",
                    "outcome": "completed"
                }
            }
        },
        "views": [{ "id": "input-view", "type": "input" }]
    }"#;

    // Start the player
    player.start(flow_json).expect("Failed to start");
    assert_eq!(player.state(), PlayerState::InProgress);

    // Set data and transition
    player.set_data("name", json!("World")).unwrap();
    player.transition("submit").unwrap();

    assert_eq!(player.state(), PlayerState::Completed);
    assert_eq!(player.outcome(), Some("completed"));
}
```

## Core Concepts

### Navigation States

| State Type | Description |
|------------|-------------|
| `VIEW` | Interactive state that renders a view and waits for user action |
| `ACTION` | Evaluates an expression and auto-transitions based on result |
| `ASYNC_ACTION` | Like ACTION but waits for async completion |
| `EXTERNAL` | Delegates handling to the host environment |
| `FLOW` | Enters a nested flow |
| `END` | Terminal state with an outcome |

### Expressions

Expressions are wrapped in `@[...]@` delimiters:

```
@[{{count}} + 1]@
@[{{isValid}} ? 'Yes' : 'No']@
@[sum(1, 2, 3)]@
```

### Bindings

Data bindings use `{{...}}` syntax:

```
{{user.name}}           // Simple path
{{items[0].value}}      // Array index
{{users[id="123"].name}} // Query syntax
```

### Built-in Functions

| Function | Description |
|----------|-------------|
| `sum(...)` | Sum of numeric values |
| `concat(...)` | Concatenate strings |
| `size(value)` | Length of string/array/object |
| `isEmpty(value)` | Check if null, empty string, or empty collection |
| `trim(string)` | Remove whitespace |
| `upperCase(string)` | Convert to uppercase |
| `lowerCase(string)` | Convert to lowercase |
| `round(number)` | Round to nearest integer |
| `floor(number)` | Round down |
| `ceil(number)` | Round up |
| `conditional(cond, then, else)` | Ternary function |
| `contains(haystack, needle)` | Check containment |

### Built-in Validators

| Validator | Options | Description |
|-----------|---------|-------------|
| `required` | - | Value must be non-null and non-empty |
| `length` | `min`, `max` | String/array length range |
| `minLength` | `value` | Minimum length |
| `maxLength` | `value` | Maximum length |
| `pattern` | `pattern`/`regex` | Regex pattern match |
| `range` | `min`, `max` | Numeric range |
| `min` | `value` | Minimum numeric value |
| `max` | `value` | Maximum numeric value |
| `email` | - | Valid email format |

## API Reference

### Player

```rust
// Create a new player
let mut player = Player::new(callbacks);

// Lifecycle
player.start(flow_json)?;           // Start with flow JSON
player.state();                      // Get current state
player.transition("action")?;        // Perform transition
player.outcome();                    // Get final outcome

// Data operations
player.get_data("path")?;            // Get data at binding path
player.set_data("path", value)?;     // Set data at binding path
player.delete_data("path")?;         // Delete data at binding path

// View
player.current_view()?;              // Get resolved current view
player.current_state_info()?;        // Get navigation state info

// Validation
player.validate("binding")?;         // Validate specific binding
player.get_validations(None)?;       // Get all validation results

// Registration
player.register_function("name");    // Register custom function
player.register_validator("name");   // Register custom validator
player.register_formatter("name");   // Register custom formatter

// Subscriptions
let id = player.subscribe("path");   // Subscribe to data changes
player.unsubscribe(id);              // Unsubscribe
```

### PlayerCallbacks Trait

Implement this trait to integrate with your host environment:

```rust
pub trait PlayerCallbacks: EvaluatorCallbacks + ValidationCallbacks {
    fn on_state_change(&self, old_state: &StateInfo, new_state: &StateInfo);
    fn on_data_change(&self, binding: &str, old_value: &JsonValue, new_value: &JsonValue);
    fn on_validation_change(&self, binding: &str, results: &[ValidationResult]);
    fn on_flow_start(&self, flow_id: &str);
    fn on_flow_end(&self, flow_id: &str, outcome: &str);
    fn on_error(&self, error: &PlayerError);
    fn render_asset(&self, asset_id: &str, asset_json: &JsonValue) -> PlayerResult<String>;
}
```

## Architecture

```
Player (Orchestrator)
├── Data Model (reactive store with subscriptions)
├── Navigation FSM (state machine with flow stack)
├── Validation Engine (schema-based with custom validators)
├── Expression Engine (lexer/parser/evaluator)
└── View Resolver (bindings/expressions/templates)
```

For detailed architecture documentation, see [ARCHITECTURE.md](ARCHITECTURE.md).

## Building

### Native Build

```bash
cargo build --release
```

### WASM Build

```bash
# Install WASM target
rustup target add wasm32-wasip2

# Build for WASM
cargo build --target wasm32-wasip2 --release
```

## Testing

```bash
# Run all tests
cargo test

# Run with verbose output
cargo test -- --nocapture

# Run specific test
cargo test test_player_full_flow_simple

# Run property-based tests only
cargo test --test property_tests
```

## Project Structure

```
player-wasm/
├── src/
│   ├── lib.rs              # Library entry point
│   ├── player.rs           # Main Player orchestrator
│   ├── error.rs            # Error types
│   ├── data/               # Data model and store
│   │   ├── model.rs        # DataModel wrapper
│   │   ├── store.rs        # Reactive DataStore
│   │   └── resolver.rs     # Binding path resolver
│   ├── expression/         # Expression engine
│   │   ├── lexer.rs        # Token lexer
│   │   ├── parser.rs       # AST parser
│   │   ├── evaluator.rs    # Expression evaluator
│   │   ├── functions.rs    # Built-in functions
│   │   └── manifest.rs     # Function type manifest
│   ├── navigation/         # Navigation FSM
│   │   ├── fsm.rs          # State machine
│   │   └── states.rs       # State types
│   ├── validation/         # Validation engine
│   │   ├── engine.rs       # Validation orchestrator
│   │   └── validators.rs   # Built-in validators
│   ├── view/               # View resolution
│   │   ├── resolver.rs     # View resolver
│   │   ├── template.rs     # Template expansion
│   │   └── switch.rs       # Switch evaluation
│   └── types/              # Type definitions
│       ├── flow.rs         # Flow and asset types
│       ├── binding.rs      # Binding path types
│       ├── navigation.rs   # Navigation types
│       ├── schema.rs       # Schema types
│       └── template.rs     # Template types
├── tests/
│   ├── integration_tests.rs # Integration tests
│   └── property_tests.rs    # Property-based tests
├── wit/                     # WIT interface definitions
│   ├── world.wit           # Component world
│   ├── types.wit           # Type definitions
│   ├── player.wit          # Player interface
│   └── host.wit            # Host callbacks
├── ARCHITECTURE.md         # Detailed architecture docs
├── REQUIREMENTS.md         # Functional requirements
└── Cargo.toml              # Package manifest
```

## Performance

- Target WASM binary size: < 500KB
- Expression parsing: < 1ms per expression
- Data operations: < 100μs for simple paths
- View resolution: < 10ms for complex views

## License

[Add your license here]
