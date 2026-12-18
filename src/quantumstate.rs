// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
use super::complex::Complex;
use super::prng::Rng;

//Creating the quantum state struct.
#[derive(Debug)]
pub struct QuantumState {
    pub num_qubits: usize,
    pub amplitudes: Vec<Complex>,
}

//Implementation
impl QuantumState {
    pub fn new(num_qubits: usize) -> Self {
        let size = 1 << num_qubits;

        let mut amplitudes = vec![Complex::from(0.0); size];

        amplitudes[0] = Complex::from(1.0);

        Self {
            num_qubits,
            amplitudes,
        }
    }

    // sum of squares of amplitudes.
    pub fn probability_sum(&self) -> f64 {
        self.amplitudes.iter().map(|a| a.norm_sqr()).sum()
    }


    //creates a random number btwn 0 and 1 using a prng function and uses that to pick one of the possible states.
    pub fn measure(&mut self, rng: &mut Rng) -> usize {
        let r = rng.next_f64();
        let mut remaining = r;
        let mut selected = 0;

        for (index, amplitude) in self.amplitudes.iter().enumerate() {
            let probability = amplitude.norm_sqr();

            if remaining < probability {
                selected = index;
                break;
            }
            remaining -= probability;
        }

        for amplitude in &mut self.amplitudes {
            *amplitude = Complex::from(0.0);
        }

        self.amplitudes[selected] = Complex::from(1.0);

        selected
    }

    // Just printing the states (not used in the final bell state circuit but was using while debugging so I thought of keeping it)
    pub fn index_to_bitstring(&self, index: usize) -> String {
        format!("{:0width$b}", index, width = self.num_qubits)
    }

    pub fn print_state(&self) {
        for (index, amplitude) in self.amplitudes.iter().enumerate() {
            let probability = amplitude.norm_sqr();
            let basis = self.index_to_bitstring(index);

            println!(
                "|{}> : ({:.4} + {:.4}i), P = {:.4}",
                basis, amplitude.real, amplitude.imag, probability
            );
        }
    }
}
