// free signals: https://194-242-56-10.sslip.io/m/gh
use super::quantumstate::QuantumState;

//Implementations of all the gates
impl QuantumState {
    fn check_qubit(&self, qubit: usize) {
        assert!(qubit < self.num_qubits, "qubit index out of range");
    }

    // X gate
    pub fn apply_x(&mut self, qubit: usize) {
        self.check_qubit(qubit);
        for index in 0..self.amplitudes.len() {
            let partner = index ^ (1 << qubit);

            if index < partner {
                self.amplitudes.swap(index, partner);
            }
        }
    }

    // H gate
    pub fn apply_h(&mut self, qubit: usize) {
        self.check_qubit(qubit);
        let size = self.amplitudes.len();
        let sqrt_2 = 2.0_f64.sqrt();

        for index in 0..size {
            let partner = index ^ (1 << qubit);

            // Only process each pair once
            if index < partner {
                let a = self.amplitudes[index];
                let b = self.amplitudes[partner];

                self.amplitudes[index] = (a + b) / sqrt_2;
                self.amplitudes[partner] = (a - b) / sqrt_2;
            }
        }
    }


    // CNOT gate
    pub fn apply_cnot(&mut self, control: usize, target: usize) {
        self.check_qubit(control);
        self.check_qubit(target);
        let size = self.amplitudes.len();

        if control != target {
            for index in 0..size {
                let control_on = (index & (1 << control)) != 0;
                let partner = index ^ (1 << target);

                if control_on && index < partner {
                    self.amplitudes.swap(index, partner);
                }
            }
        } else {
            println!("Invalid inputs");
        }
    }

    // Z gate
    pub fn apply_z(&mut self, qubit: usize) {
        self.check_qubit(qubit);

        let size = self.amplitudes.len();

        for index in 0..size {
            // Only modify states where this qubit is 1
            if (index & (1 << qubit)) != 0 {
                self.amplitudes[index] = -self.amplitudes[index];
            }
        }
    }

    // SWAP gate
    pub fn apply_swap(&mut self, q1: usize, q2: usize) {
        self.check_qubit(q1);
        self.check_qubit(q2);
        assert!(q1 != q2, "SWAP qubits must differ");

        let size = self.amplitudes.len();

        for index in 0..size {
            let bit1 = (index >> q1) & 1;
            let bit2 = (index >> q2) & 1;

            // If the bits are the same, swapping them changes nothing.
            if bit1 == bit2 {
                continue;
            }

            // Flip both bits to get the partner index.
            let partner = index ^ (1 << q1) ^ (1 << q2);

            // Avoid swapping the same pair twice.
            if index < partner {
                self.amplitudes.swap(index, partner);
            }
        }
    }
}
