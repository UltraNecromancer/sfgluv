mod benchmark;
mod complex;
mod gates;
mod gui;
mod prng;
mod quantumstate;
mod tests;

fn main() {
    benchmark::run_benchmarks();
    gui::run();
}
