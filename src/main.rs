mod consts;
mod particle;
mod physics;

use consts::{ SCREEN_WIDTH, SCREEN_HEIGHT };
use particle::Particle;
use physics::{ calculate_collisions, calculate_interactions };

use raylib::prelude::*;
use rand::RngExt;

fn handle_drawing(mut draw: RaylibDrawHandle<'_>, parts: &[Particle]) {
    draw.clear_background(Color::BLACK);
    draw.draw_fps(12, 12);

    for part in parts {
        let screen_pos = part.get_screen_pos();

        draw.draw_circle(
            screen_pos.0 as i32,
            screen_pos.1 as i32,
            part.get_radius(),
            Color::YELLOW
        );
    }
}

fn generate_particles(count: usize) -> Vec<Particle> {
    let mut rng = rand::rng();

    (0..count)
        .map(|_| Particle::new(
            rng.random_range(-50.0..=50.0),
            rng.random_range(-50.0..=50.0),

            rng.random_range(-10.0..=10.0),
            rng.random_range(-10.0..=10.0),

            rng.random_range(10.0..=1000.0),
        ))
        .collect()
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(SCREEN_WIDTH as i32, SCREEN_HEIGHT as i32)
        .title("Particle Simulator")
        .build();
    
    let mut parts = generate_particles(25);

    while !rl.window_should_close() {
        handle_drawing(rl.begin_drawing(&thread), &parts);

        calculate_interactions(&mut parts, &rl);
        calculate_collisions(&mut parts);
    }
}










