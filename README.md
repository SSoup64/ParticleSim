# About the project
A simple particle simulation made in a single afternoon that demonstrates Newtonian gravity + inelastic collisions.

# How to use
1. Clone the repository
2. [Change the initial condition](#how-to-change-the-initial-condition)
3. Build using `cargo build` and run using `cargo run`

## How to change the initial condition
Because of the small scale of the project, I haven't implemented a graphical user interface for changing the initial state of the simulation.<br>
Instead, in order to change it, you'll have to go to the `main` function in `main.rs` and modify the `parts` vector by hand.<br>
By default, `parts` is defined as:
```rust
let mut parts = generate_particles(25);
```
Meaning "generate 25 particles with random positions, velocities and masses".<br>
However, you can change `parts` to be something like:
```rust
let mut parts = vec![
	Particle::new(-5.0, 0.0, 0.0, 7.5, 1000.0),
	Particle::new(5.0, 0.0, 0.0, -7.5, 1000.0)
];
```
which should produce a stable orbit.

# Dependencies:
The particle simulator is made in the Rust programming language and uses the cargo project layout.<br>
Moreover, I used the `rand` and `raylib` crates in order to generate random numbers and display the simulation on screen.
