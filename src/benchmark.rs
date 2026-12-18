// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
use std::time::{Duration, Instant};

use crate::quantumstate::QuantumState;

const ITERATIONS: usize = 100;

pub fn run_benchmarks() {
    println!("Quantum Simulator Benchmarks");
    println!("============================");
    println!("Average of {} iterations", ITERATIONS);
    println!();

    println!(
        "{:<8} {:<12} {:<12} {:<14} {:<14} {:<14} {:<14}",
        "Qubits", "Amplitudes", "Memory", "H", "X", "Z", "CNOT"
    );

    for num_qubits in [2, 4, 8, 12, 16, 20] {
        let amplitudes = 1usize << num_qubits;

        let memory_bytes = amplitudes * std::mem::size_of::<crate::complex::Complex>();

        let h_time = benchmark_h(num_qubits);
        let x_time = benchmark_x(num_qubits);
        let z_time = benchmark_z(num_qubits);
        let cnot_time = benchmark_cnot(num_qubits);

        println!(
            "{:<8} {:<12} {:<12} {:<14} {:<14} {:<14} {:<14}",
            num_qubits,
            amplitudes,
            format_memory(memory_bytes),
            format_duration(h_time),
            format_duration(x_time),
            format_duration(z_time),
            format_duration(cnot_time),
        );
    }

    println!();
    println!("SWAP");
    println!("====");

    println!("{:<8} {:<12} {:<14}", "Qubits", "Amplitudes", "SWAP");

    for num_qubits in [2, 4, 8, 12, 16, 20] {
        let amplitudes = 1usize << num_qubits;

        let swap_time = benchmark_swap(num_qubits);

        println!(
            "{:<8} {:<12} {:<14}",
            num_qubits,
            amplitudes,
            format_duration(swap_time),
        );
    }
}

fn benchmark_h(num_qubits: usize) -> Duration {
    let mut state = QuantumState::new(num_qubits);

    let start = Instant::now();

    for _ in 0..ITERATIONS {
        state.apply_h(0);
    }

    start.elapsed() / ITERATIONS as u32
}

fn benchmark_x(num_qubits: usize) -> Duration {
    let mut state = QuantumState::new(num_qubits);

    let start = Instant::now();

    for _ in 0..ITERATIONS {
        state.apply_x(0);
    }

    start.elapsed() / ITERATIONS as u32
}

fn benchmark_z(num_qubits: usize) -> Duration {
    let mut state = QuantumState::new(num_qubits);

    let start = Instant::now();

    for _ in 0..ITERATIONS {
        state.apply_z(0);
    }

    start.elapsed() / ITERATIONS as u32
}

fn benchmark_cnot(num_qubits: usize) -> Duration {
    let mut state = QuantumState::new(num_qubits);

    let start = Instant::now();

    for _ in 0..ITERATIONS {
        state.apply_cnot(0, 1);
    }

    start.elapsed() / ITERATIONS as u32
}

fn benchmark_swap(num_qubits: usize) -> Duration {
    let mut state = QuantumState::new(num_qubits);

    let start = Instant::now();

    for _ in 0..ITERATIONS {
        state.apply_swap(0, 1);
    }

    start.elapsed() / ITERATIONS as u32
}

fn format_memory(bytes: usize) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.2} KB", bytes as f64 / 1024.0)
    } else {
        format!("{} B", bytes)
    }
}

fn format_duration(duration: Duration) -> String {
    let nanos = duration.as_nanos();

    if nanos >= 1_000_000 {
        format!("{:.3} ms", nanos as f64 / 1_000_000.0)
    } else if nanos >= 1_000 {
        format!("{:.3} µs", nanos as f64 / 1_000.0)
    } else {
        format!("{} ns", nanos)
    }
}
