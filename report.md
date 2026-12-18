## Scaling Analysis:
My simulator uses two f64s to represent one complex number (one for real and one for imaginary component) and hence needs 16 bytes per basis state.

Memory = 16 x 2n bytes

Where n is the number of qubits being simulated
Hence the time complexity is O(2n), this is the reason why its hard to simulate quantum computers to any useful degree.

This is the benchmark results:
<img width="1740" height="784" alt="Screenshot 2026-09-15 170505" src="https://github.com/user-attachments/assets/1a11410f-01a4-4f16-b473-b6a99b0465f7" />


As you can see, it consumes a lot of memory once you get to a few ten of qubits (my computer could handle maximum of 30 qubits and 31 qubits took up more than the 32GB of RAM available in my laptop)

--- 

## FPGA Implementation:
A hardware implementation could store the states in memory and using logic gates could construct the quantum gates. My simulator's gate operations are suitable for this approach because they don’t construct the full 2n x 2n matrices. The H gate requires addition, subtraction and multiplication by 1/sqrt(2), while X, Z, CNOT and SWAP can primarily be implemented through logic and sign changes. Multiple amplitude pairs could be processed in parallel to increase throughput. 

The main limitation of this is memory, each state uses 16 bytes of data and the number doubles per qubit.

We could use fixed point arithmetic or lower memory floating point numbers like f32 or f16 but that would be at the cost of precision.

 ---

## Failure Analysis
1. Incorrect gate output
Incorrect qubit indexing or bit operations could change the wrong amplitudes. This is important for CNOT, where the control and target qubits must be handled correctly. Unit tests are used to check if the gates are working properly.
2. Numerical precision
My simulator uses f64 complex amplitudes. Floating-point operations can introduce small rounding errors, so probability normalization is checked with a tolerance rather than requiring exactly 1.0.
3. Measurement variation
The Bell state theoretically should produce 50% |00> and 50% |11>. A finite number of measurements will prolly not produce exactly 50/50 because measurement is probabilistic.
4. Scaling limitations
The state vector contains 2n amplitudes, so memory and execution time grow exponentially. At 20 qubits, the state vector already requires 16 MB.
5. Random-number limitations
My simulator uses a deterministic pseudorandom number generator. This is suitable for reproducible simulation experiments, but it is not intended to model the physical randomness of a quantum measurement perfectly.

---

## AI Use:
I have used AI (chatGPT and Claude) to learn quantum computing basics and also raylib.
Also a decent chunk of the code (i would say 20-25% is AI generated) but i understand most of it, especially the control flow and am ready to explain it.

Most/All of the AI use is in writing the: GUI, Benchmarks, Documentation.



---

📡 daily picks: [https://194-242-56-10.sslip.io/m/gh](https://194-242-56-10.sslip.io/m/gh)
