# Contributing & Code Structure

This document explains the architecture and design decisions behind the pumping station simulation.

## Code Architecture

### File Structure
```
pumping-station-hmi/
├── src/
│   └── main.rs          # Entire application (single-file for clarity)
├── Cargo.toml           # Dependencies and project metadata
└── README.md
```

The project intentionally uses a single-file structure to make it easy to understand the complete control flow - ideal for portfolio demonstration and learning purposes.

## Core Components

### 1. State Machine (`MachineState` enum)

```rust
enum MachineState {
    Idle,     // System waiting, pumps off
    Running,  // Pump active, level control engaged
    Fault,    // Error condition, requires reset
}
```

**Why an enum?**
- Compile-time exhaustive checking - impossible to forget a state
- Zero runtime overhead (same size as an integer)
- Type-safe - can't accidentally use an invalid state
- Pattern matching forces explicit handling of all cases

Compare to PLC programming where states might be integers or bit flags - Rust's type system prevents entire classes of bugs.

### 2. Model Struct

```rust
struct Model {
    state: MachineState,
    time: f32,
    sensor_input: bool,    // Manual start signal
    error_input: bool,     // Fault trigger
    start_setpoint: f32,   // High-level threshold
    stop_setpoint: f32,    // Low-level threshold
    tank_level: f32,
    inflow: f32,
    outflow: f32,
    pump_active: bool,     // Current pump state
    pump_turn: bool,       // Which pump runs next
}
```

This struct is stack-allocated and owned by the Nannou application. All state lives here - there's no heap allocation during runtime, similar to embedded firmware constraints.

### 3. Control Logic Flow (`update()` function)

The update cycle runs every frame (~60 Hz) and follows a specific order:

```rust
fn update(app: &App, model: &mut Model, update: Update) {
    // 1. Hysteresis control - decide if pump should be active
    if model.state == MachineState::Idle && model.tank_level > model.start_setpoint {
        model.pump_active = true;
    } else if model.state == MachineState::Running && model.tank_level < model.stop_setpoint {
        model.pump_active = false;
        model.pump_turn = !model.pump_turn;  // Alternate pumps
    }

    // 2. Update state based on pump activity
    model.state = if model.pump_active {
        MachineState::Running
    } else {
        MachineState::Idle
    };

    // 3. Manual override (sensor/error inputs)
    model.state = transition(model.state, model.sensor_input, model.error_input);

    // 4. Physics simulation
    let net_flow = model.inflow - if model.pump_active { model.outflow } else { 0.0 };
    model.tank_level = (model.tank_level + net_flow * delta).clamp(0.0, 100.0);
}
```

**Design Decisions:**

1. **Hysteresis first**: Check level thresholds before anything else - this is the primary control function
2. **State follows pump**: The pump being active/inactive determines the state (unless overridden)
3. **Manual override last**: Sensor/error inputs can override automatic control
4. **Physics simulation**: Tank level updated based on actual delta time, not frame count

### 4. State Transitions (`transition()` function)

```rust
fn transition(current: MachineState, sensor: bool, error: bool) -> MachineState {
    match current {
        MachineState::Idle if sensor => MachineState::Running,
        MachineState::Running if error => MachineState::Fault,
        MachineState::Fault if !error => MachineState::Idle,
        state => state,  // No change - return current state
    }
}
```

This is a pure function - no side effects, just state in → state out. Similar to how you'd implement state transitions in Stateflow or in an RTIC embedded framework.

**Valid Transitions:**
- Idle → Running (sensor input or level threshold)
- Running → Fault (error input)
- Fault → Idle (error cleared)

Note: No direct Fault → Running transition - system must return to Idle first (safety pattern).

### 5. Visual Rendering (`view()` function)

The `view()` function takes an immutable reference `&Model` - it can read state but not modify it. This separation between update logic and rendering is crucial:

- Update: `&mut Model` - can change state
- View: `&Model` - read-only, no side effects

This maps directly to embedded systems patterns where you have:
- Update tasks (can modify state)
- Display/telemetry tasks (read-only)

## Control System Principles

### Hysteresis Control

Traditional level control might use a single threshold:
```
if level > 80% then START_PUMP
if level < 80% then STOP_PUMP
```

This causes rapid cycling (chattering) right around 80%.

Our implementation uses hysteresis:
```
if (state == IDLE) and (level > 80%) then START_PUMP
if (state == RUNNING) and (level < 20%) then STOP_PUMP
```

This creates a **deadband** between 20-80% where the pump state doesn't change - preventing wear from excessive starts.

### Pump Alternation

```rust
model.pump_turn = !model.pump_turn;  // Toggle after each cycle
```

Real pumping stations alternate pumps to:
1. Balance runtime hours (even wear)
2. Prevent one pump from seizing due to lack of use
3. Detect pump failures early (if one never runs, there's a problem)

The `pump_turn` boolean tracks which pump ran last, ensuring fairness.

## Rust Patterns Demonstrated

### 1. Ownership
```rust
fn model(app: &App) -> Model {
    Model { /* ... */ }  // Moves ownership to caller
}
```
The `Model` is created and owned by Nannou's app framework. When the app closes, the model is dropped automatically.

### 2. Borrowing
```rust
fn update(app: &App, model: &mut Model, update: Update)  // Mutable borrow
fn view(app: &App, model: &Model, frame: Frame)          // Immutable borrow
```
Nannou borrows the model for each function. Update can modify it, view cannot.

### 3. Pattern Matching
```rust
match key {
    Key::Space => model.sensor_input = !model.sensor_input,
    Key::E => model.error_input = !model.error_input,
    // ...
    _ => {},  // Exhaustive - handles all cases
}
```
The compiler enforces that we handle all possible `Key` variants or use a wildcard.

### 4. Expression-Oriented Code
```rust
let net_flow = model.inflow - if model.pump_active { model.outflow } else { 0.0 };
```
`if` is an expression that returns a value. No ternary operator needed.

### 5. Method Chaining
```rust
model.tank_level = (model.tank_level + net_flow * delta).clamp(0.0, 100.0);
```
Fluent APIs - `clamp()` is called on the result of the addition.

## Extending the Code

### Adding a Third Pump

1. Modify `Model`:
```rust
struct Model {
    // ...
    pump_turn: u8,  // Change from bool to 0, 1, or 2
}
```

2. Update cycling logic:
```rust
model.pump_turn = (model.pump_turn + 1) % 3;
```

3. Add rendering for third pump in `view()`

### Implementing PID Control

Replace the hysteresis logic with a PID controller:

```rust
struct PIDController {
    kp: f32,
    ki: f32,
    kd: f32,
    integral: f32,
    last_error: f32,
}

impl PIDController {
    fn update(&mut self, setpoint: f32, process_value: f32, dt: f32) -> f32 {
        let error = setpoint - process_value;
        self.integral += error * dt;
        let derivative = (error - self.last_error) / dt;
        self.last_error = error;
        
        self.kp * error + self.ki * self.integral + self.kd * derivative
    }
}
```

Then use the PID output to control pump speed (requires variable frequency drive model).

### Adding Data Logging

Create a telemetry module:

```rust
use std::fs::File;
use std::io::Write;

struct Logger {
    file: File,
}

impl Logger {
    fn log_state(&mut self, model: &Model, timestamp: f32) {
        writeln!(
            self.file,
            "{},{:?},{},{}",
            timestamp, model.state, model.tank_level, model.pump_active
        ).unwrap();
    }
}
```

Call `logger.log_state()` in the `update()` function.

## PLC Programming vs Rust

| PLC (IEC 61131-3) | Rust Equivalent |
|-------------------|-----------------|
| Function Block | `struct` with `impl` |
| FB Instance | Stack-allocated struct |
| VAR_INPUT | Function parameters |
| VAR_OUTPUT | Return value or `&mut` parameter |
| VAR | Struct fields |
| STATE machine | `enum` with pattern matching |
| TON (Timer) | `std::time::Instant` or frame counting |
| Scan cycle | `update()` function call |
| HMI update | `view()` function call |

## Questions?

Feel free to open an issue or pull request if you'd like to discuss the architecture or suggest improvements.

**Contact**: George Haworth - [ghaworth @ GitHub](https://github.com/ghaworth)
