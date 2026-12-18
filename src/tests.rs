// Unit tests :P
#[cfg(test)]
use crate::{complex::Complex, quantumstate::QuantumState};

#[test]
fn test_x_gate() {
    let mut state = QuantumState::new(2);

    state.apply_x(0);

    assert_eq!(state.amplitudes[1], Complex::from(1.0));
    assert_eq!(state.amplitudes[0], Complex::from(0.0));
}

#[test]
fn test_h_gate() {
    let mut state = QuantumState::new(1);

    state.apply_h(0);

    let expected = 1.0 / 2.0_f64.sqrt();

    assert!((state.amplitudes[0].real - expected).abs() < 1e-10);
    assert!((state.amplitudes[1].real - expected).abs() < 1e-10);
}

#[test]
fn test_cnot() {
    let mut state = QuantumState::new(2);

    // |00> -> |10>
    state.apply_x(1);

    // q1 = control, q0 = target
    state.apply_cnot(1, 0);

    // |10> -> |11>
    assert_eq!(state.amplitudes[3], Complex::from(1.0));
}

#[test]
fn test_z_gate() {
    let mut state = QuantumState::new(1);

    // |0> -> |1>
    state.apply_x(0);

    // |1> -> -|1>
    state.apply_z(0);

    assert_eq!(state.amplitudes[1], Complex::from(-1.0));
}

#[test]
fn test_normalization() {
    let mut state = QuantumState::new(4);

    state.apply_h(0);
    state.apply_h(2);
    state.apply_cnot(2, 1);
    state.apply_z(1);

    let probability = state.probability_sum();

    assert!((probability - 1.0).abs() < 1e-10);
}
