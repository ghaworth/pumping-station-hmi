# Pumping Station HMI Simulation

A dual-pump pumping station simulation demonstrating industrial automation control logic implemented in Rust with the Nannou creative coding framework. This project bridges PLC programming patterns with embedded systems development, showcasing the transition from ladder logic to safe, compiled systems programming.

![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)
![License](https://img.shields.io/badge/license-MIT-blue.svg)

## Overview

This simulation implements a realistic pumping station control system with:

- **State machine control**: Type-safe `enum` states (Idle, Running, Fault) with exhaustive pattern matching for compile-time safety
- **Hysteresis control**: Level-based pump activation with configurable start/stop setpoints to prevent rapid cycling
- **Pump alternation**: Automatic duty swapping between pumps to balance wear and runtime
- **Real-time simulation**: Tank level dynamics with adjustable inflow/outflow rates
- **Visual HMI**: Interactive tank mimic with live level indication, setpoint visualization, and pump status

## Why This Project?

As a control systems engineer transitioning from PLC programming to embedded Rust development, this project demonstrates:

1. **Control logic patterns** familiar from industrial automation (hysteresis, state machines, duty cycling)
2. **Rust fundamentals** applied to real-time systems (ownership, borrowing, zero-cost abstractions)
3. **Safe concurrency patterns** similar to embedded frameworks like RTIC, but in a desktop environment for rapid development
4. **Creative visualization** inspired by generative art practices, making control systems tangible and interactive

The code structure mirrors firmware development: mutable borrows for state updates, zero-allocation runtime, and deterministic state transitions - all whilst maintaining the safety guarantees Rust provides.

## Features

### Control System
- **Three-state machine**: Idle → Running → Fault with manual override capability
- **Level control**: Programmable start (default 80%) and stop (default 20%) setpoints
- **Pump alternation**: Automatically alternates between pumps each cycle to equalize wear
- **Flow simulation**: Configurable inflow and outflow rates with real-time level calculation
- **Safety logic**: Fault state triggered by error input, requires reset to resume

### HMI Display
- Tank mimic with proportional blue fill representing current level
- Green line indicating start setpoint (pump activates when exceeded)
- Red line indicating stop setpoint (pump deactivates when level drops below)
- Visual pump status (green when running, grey when idle)
- Live parameter display box showing setpoints and flow rates

## Controls

| Key | Function |
|-----|----------|
| `Space` | Toggle sensor input (manual start) |
| `E` | Toggle error input (trigger fault state) |
| `↑` / `↓` | Adjust start setpoint (±5%) |
| `→` / `←` | Adjust stop setpoint (±5%) |
| `I` / `O` | Adjust inflow rate (±1 unit/s) |
| `P` / `L` | Adjust outflow rate (±1 unit/s) |

## Installation

### Prerequisites
- Rust 1.70 or later ([Install Rust](https://rustup.rs/))
- Nannou's system dependencies (varies by platform)

### Build and Run

```bash
# Clone the repository
git clone https://github.com/ghaworth/pumping-station-hmi.git
cd pumping-station-hmi

# Run the simulation
cargo run --release
```

### Nannou Dependencies

**Linux**:
```bash
sudo apt-get install pkg-config libssl-dev libasound2-dev cmake libfreetype6-dev libexpat1-dev libxcb-composite0-dev
```

**macOS**: Should work out of the box with Xcode command line tools

**Windows**: Requires [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/)

## Technical Implementation

### State Machine
The control logic uses a type-safe state machine with explicit transitions:

```rust
enum MachineState {
    Idle,      // Waiting for start condition
    Running,   // Pump active, controlling level
    Fault,     // Error condition, pump disabled
}
```

Transitions are handled through exhaustive pattern matching, ensuring all states are explicitly handled at compile time.

### Hysteresis Control
To prevent pump short-cycling (rapid on/off switching), the system implements hysteresis:

- Pump starts when level rises above **start setpoint** (default 80%)
- Pump stops when level falls below **stop setpoint** (default 20%)
- This deadband prevents oscillation around a single threshold

### Pump Alternation
The `pump_turn` boolean toggles each time a pump cycle completes, ensuring even wear distribution across both pumps - a critical practice in real installations.

### Rust Patterns Used
- **Ownership**: `Model` struct owns all state, allocated on the stack
- **Borrowing**: `update()` takes `&mut Model` for state changes, `view()` takes `&Model` for read-only rendering
- **Pattern matching**: Exhaustive matches on `enum` states and keyboard input
- **Expression-oriented code**: `if` expressions for `net_flow` calculation
- **Clamping**: Level constrained to 0-100% range, preventing overflow

## Development Roadmap

Potential enhancements:

- [ ] Add alarm logging with timestamped events
- [ ] Implement PID control option for variable speed pumps
- [ ] Add pump runtime hour meters
- [ ] Export telemetry data (CSV or JSON)
- [ ] Create no_std embedded version for microcontroller targets
- [ ] Add network interface (Modbus TCP or MQTT)
- [ ] Implement pump curve simulation (flow vs. head)

## Background

This project combines experience from:
- **Industrial automation**: PLC programming for water/wastewater systems
- **Creative coding**: Generative art with Processing/p5.js (Goldsmiths influence)
- **Embedded systems**: Transitioning to Rust for safety-critical applications

The visual approach makes control logic immediately comprehensible - valuable both for learning and for explaining systems to stakeholders.

## License

MIT License - see [LICENSE](LICENSE) file for details

## Author

George Haworth - [GitHub](https://github.com/ghaworth)

Control Systems Engineer transitioning to Embedded Rust development. Background in PLC programming for industrial automation, currently exploring the intersection of systems programming and creative coding.

---

**Built with**: [Rust](https://www.rust-lang.org/) | [Nannou](https://nannou.cc/)
