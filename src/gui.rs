// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
use raylib::consts::TraceLogLevel;
use raylib::prelude::*;

use super::prng::Rng;
use super::quantumstate::QuantumState;

const NUM_QUBITS: usize = 2;
const SHOTS: u32 = 1000;

pub fn run() {
    let (mut rl, thread) = raylib::init()
        .size(800, 500)
        .title("Bell State Visualizer")
        .log_level(TraceLogLevel::LOG_ERROR)
        .build();

    rl.set_target_fps(60);

    let mut rng = Rng::new(42);

    // counts[0] = |00>, counts[1] = |01>, counts[2] = |10>, counts[3] = |11>
    let mut counts = [0u32; 4];
    let mut shots_done = 0u32;

    let run_btn = Rectangle::new(30.0, 300.0, 160.0, 40.0);
    let reset_btn = Rectangle::new(210.0, 300.0, 160.0, 40.0);

    while !rl.window_should_close() {
        let mouse = rl.get_mouse_position();
        let clicked = rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT);

        if clicked && run_btn.check_collision_point_rec(mouse) {
            counts = [0; 4];
            for _ in 0..SHOTS {
                // Fresh state each shot: build the Bell circuit from the task.
                let mut state = QuantumState::new(NUM_QUBITS);
                state.apply_h(0);
                state.apply_cnot(0, 1);

                let outcome = state.measure(&mut rng);
                counts[outcome] += 1;
            }
            shots_done = SHOTS;
        }

        if clicked && reset_btn.check_collision_point_rec(mouse) {
            counts = [0; 4];
            shots_done = 0;
        }

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::WHITE);

        d.draw_text(
            "Bell State Circuit:  |00> -> H(q0) -> CNOT(0,1)",
            30,
            20,
            20,
            Color::BLACK,
        );

        draw_circuit(&mut d);

        d.draw_rectangle_rec(run_btn, Color::SKYBLUE);
        d.draw_text(
            "Run 1000 shots",
            run_btn.x as i32 + 10,
            run_btn.y as i32 + 12,
            14,
            Color::BLACK,
        );

        d.draw_rectangle_rec(reset_btn, Color::PINK);
        d.draw_text(
            "Reset",
            reset_btn.x as i32 + 10,
            reset_btn.y as i32 + 12,
            14,
            Color::BLACK,
        );

        draw_histogram(&mut d, &counts, shots_done);

        d.draw_fps(10, 470);
    }
}

// Simple two-wire circuit diagram: H on q0, then a CNOT (dot on q0, X on q1).
fn draw_circuit(d: &mut RaylibDrawHandle) {
    let x0 = 30;
    let x1 = 700;
    let q0_y = 100;
    let q1_y = 160;

    d.draw_line(x0, q0_y, x1, q0_y, Color::BLACK);
    d.draw_line(x0, q1_y, x1, q1_y, Color::BLACK);
    d.draw_text("q0", x0 - 25, q0_y - 8, 16, Color::BLACK);
    d.draw_text("q1", x0 - 25, q1_y - 8, 16, Color::BLACK);

    // H gate box on q0.
    let h_x = 150;
    d.draw_rectangle(h_x - 20, q0_y - 20, 40, 40, Color::LIGHTGRAY);
    d.draw_rectangle_lines(h_x - 20, q0_y - 20, 40, 40, Color::BLACK);
    d.draw_text("H", h_x - 6, q0_y - 10, 20, Color::BLACK);

    // CNOT: control dot on q0, connecting line, target circle with cross on q1.
    let cnot_x = 300;
    d.draw_line(cnot_x, q0_y, cnot_x, q1_y, Color::BLACK);
    d.draw_circle(cnot_x, q0_y, 8.0, Color::BLACK);
    d.draw_circle_lines(cnot_x, q1_y, 16.0, Color::BLACK);
    d.draw_line(cnot_x - 16, q1_y, cnot_x + 16, q1_y, Color::BLACK);
    d.draw_line(cnot_x, q1_y - 16, cnot_x, q1_y + 16, Color::BLACK);
}

fn draw_histogram(d: &mut RaylibDrawHandle, counts: &[u32; 4], shots_done: u32) {
    let labels = ["|00>", "|01>", "|10>", "|11>"];
    let base_x = 460;
    let base_y = 440;
    let bar_w = 60;
    let gap = 20;
    let max_h = 250.0;

    d.draw_text(
        "Measured outcomes:",
        base_x,
        base_y - max_h as i32 - 30,
        18,
        Color::BLACK,
    );

    for (i, count) in counts.iter().enumerate() {
        let probability = if shots_done > 0 {
            *count as f32 / shots_done as f32
        } else {
            0.0
        };

        let bar_h = probability * max_h;
        let x = base_x + i as i32 * (bar_w + gap);
        let y = base_y - bar_h as i32;

        let color = if labels[i] == "|00>" || labels[i] == "|11>" {
            Color::GREEN
        } else {
            Color::RED
        };

        d.draw_rectangle(x, y, bar_w, bar_h as i32, color);
        d.draw_rectangle_lines(x, y, bar_w, bar_h as i32, Color::BLACK);
        d.draw_text(labels[i], x + 10, base_y + 5, 16, Color::BLACK);
        d.draw_text(
            &format!("{:.1}%", probability * 100.0),
            x,
            y - 20,
            14,
            Color::BLACK,
        );
    }

    // Expected 50% reference line for |00> and |11>.
    let ref_y = base_y - (0.5 * max_h) as i32;
    d.draw_line(
        base_x - 10,
        ref_y,
        base_x + 4 * (bar_w + gap),
        ref_y,
        Color::GRAY,
    );
    d.draw_text(
        "expected 50%",
        base_x + 4 * (bar_w + gap) + 5,
        ref_y - 8,
        12,
        Color::GRAY,
    );
}
