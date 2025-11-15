use nannou::prelude::*;

#[derive(PartialEq, Copy, Clone)]
enum MachineState {
    Idle,
    Running,
    Fault,
}
struct Model {
    state: MachineState,
    time: f32,
    sensor_input: bool,
    error_input: bool,
    start_setpoint: f32,  // Start level (e.g., 80%)
    stop_setpoint: f32,   // Stop level (e.g., 20%)
    tank_level: f32,
    inflow: f32,
    outflow: f32,
    pump_active: bool,
    pump_turn: bool,
}

fn main() {
    nannou::app(model).update(update).run();
}

fn model(app: &App) -> Model {
    app.new_window().size(800, 600).view(view).key_pressed(key_pressed).build().unwrap();
    Model {
        state: MachineState::Idle,
        time: 0.0,
        sensor_input: false,
        error_input: false,
        start_setpoint: 80.0,
        stop_setpoint: 20.0,
        tank_level: 50.0,
        inflow: 0.0,
        outflow: 5.0,
        pump_active: false,
        pump_turn: true,
    }
}

fn update(app: &App, model: &mut Model, update: Update) {
    model.time += update.since_last.as_secs_f32();

    // 1. Update pump_active based on level and current state
    if model.state == MachineState::Idle && model.tank_level > model.start_setpoint {
        model.pump_active = true;
    } else if model.state == MachineState::Running && model.tank_level < model.stop_setpoint {
        model.pump_active = false;
        model.pump_turn = !model.pump_turn;
    }

    // 2. Update state based on pump_active
    model.state = if model.pump_active {
        MachineState::Running
    } else {
        MachineState::Idle
    };

    // 3. Override with sensor/error (manual control)
    model.state = transition(model.state, model.sensor_input, model.error_input);

    // 4. Flow calculation
    let delta = update.since_last.as_secs_f32();
    let net_flow = model.inflow - if model.pump_active { model.outflow } else { 0.0 };
    model.tank_level = (model.tank_level + net_flow * delta).clamp(0.0, 100.0);
}

fn transition(current: MachineState, sensor: bool, error: bool) -> MachineState {
    match current {
        MachineState::Idle if sensor => MachineState::Running,
        MachineState::Running if error => MachineState::Fault,
        MachineState::Fault if !error => MachineState::Idle,
        state => state,
    }
}

fn key_pressed(app: &App, model: &mut Model, key: Key) {
    match key {
        Key::Space => model.sensor_input = !model.sensor_input,
        Key::E => model.error_input = !model.error_input,
        Key::Up => model.start_setpoint = (model.start_setpoint + 5.0) % 100.0,  // Increase start setpoint
        Key::Down => model.start_setpoint = (model.start_setpoint - 5.0).max(0.0),  // Decrease
        Key::Right => model.stop_setpoint = (model.stop_setpoint + 5.0) % 100.0,  // Increase stop setpoint
        Key::Left => model.stop_setpoint = (model.stop_setpoint - 5.0).max(0.0),  // Decrease
        Key::I => model.inflow = (model.inflow + 1.0).min(10.0),  // Increase inflow
        Key::O => model.inflow = (model.inflow - 1.0).max(0.0),  // Decrease inflow
        Key::P => model.outflow = (model.outflow + 1.0).min(10.0),  // Increase outflow
        Key::L => model.outflow = (model.outflow - 1.0).max(0.0),  // Decrease outflow
        _ => {},
    }
}

fn view(app: &App, model: &Model, frame: Frame) {
    let draw = app.draw();
    draw.background().color(WHITE);

    // Widened tank mimic
    draw.rect().x(0.0).y(0.0).w(400.0).h(400.0).color(LIGHTGRAY);

    // Blue water level
    let water_height = model.tank_level / 100.0 * 400.0;
    draw.rect().x(0.0).y(-200.0 + water_height / 2.0).w(400.0).h(water_height).color(BLUE);

    // Setpoints lines on tank
    let start_y = model.start_setpoint / 100.0 * 400.0 - 200.0;
    draw.line().start(vec2(-200.0, start_y)).end(vec2(200.0, start_y)).color(GREEN);
    draw.text(&format!("Start: {:.0}%", model.start_setpoint)).x(250.0).y(start_y).color(BLACK);

    let stop_y = model.stop_setpoint / 100.0 * 400.0 - 200.0;
    draw.line().start(vec2(-200.0, stop_y)).end(vec2(200.0, stop_y)).color(RED);
    draw.text(&format!("Stop: {:.0}%", model.stop_setpoint)).x(250.0).y(stop_y).color(BLACK);

    // Submerged pumps (color based on active and turn)
    let pump1_color = if model.pump_active && model.pump_turn && model.state == MachineState::Running { GREEN } else { GRAY };
    draw.ellipse().x(-100.0).y(-150.0).radius(50.0).color(pump1_color);  // Pump 1
    draw.text("Pump 1").x(-100.0).y(-210.0).color(BLACK);

    let pump2_color = if model.pump_active && !model.pump_turn && model.state == MachineState::Running { GREEN } else { GRAY };
    draw.ellipse().x(100.0).y(-150.0).radius(50.0).color(pump2_color);  // Pump 2
    draw.text("Pump 2").x(100.0).y(-210.0).color(BLACK);

    // Setpoints box (top left, now with inflow/outflow)
    draw.rect().x(-350.0).y(250.0).w(200.0).h(150.0).color(PLUM);
    draw.text(&format!("Start Setpoint: {:.0}%", model.start_setpoint)).x(-350.0).y(270.0).color(BLACK);
    draw.text(&format!("Stop Setpoint: {:.0}%", model.stop_setpoint)).x(-350.0).y(240.0).color(BLACK);
    draw.text(&format!("Inflow: {:.0}", model.inflow)).x(-350.0).y(210.0).color(BLACK);
    draw.text(&format!("Outflow: {:.0}", model.outflow)).x(-350.0).y(180.0).color(BLACK);

    draw.to_frame(app, &frame).unwrap();
}