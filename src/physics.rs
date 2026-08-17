use crate::particle::Particle;
use crate::consts::{ G, COLLISION_THRESHOLD_MULTIPLIER, MIN_DISTANCE_SQUARED };

use raylib::RaylibHandle;

pub fn calculate_collisions(parts: &mut Vec<Particle>) {
    let mut i = 0;

    while i < parts.len() {
         let mut j = i + 1;

         while j < parts.len() {
            let part1 = &parts[i];
            let part2 = &parts[j];
            
            // Get screen pos
            let part1_screen_pos = part1.get_screen_pos();
            let part2_screen_pos = part2.get_screen_pos();

            // Get screen pos delta
            let delta_scr_x = part1_screen_pos.0 - part2_screen_pos.0;
            let delta_scr_y = part1_screen_pos.1 - part2_screen_pos.1;

            // Distance squared because sqrt is slow
            let scr_distance_squared = delta_scr_x * delta_scr_x + delta_scr_y * delta_scr_y;
            
            let combined_radius = part1.get_radius() + part2.get_radius();
            
            // If the distance between the centers is less than the combined radius length, then the
            // particles must be colliding
            if scr_distance_squared < COLLISION_THRESHOLD_MULTIPLIER * combined_radius * combined_radius {
                // Colliding, create new particle
                let mass_sum = part1.mass + part2.mass;

                let x_vel = (part1.mass * part1.x_vel + part2.mass + part2.x_vel) / mass_sum;
                let y_vel = (part1.mass * part1.y_vel + part2.mass + part2.y_vel) / mass_sum;

                let new_part = Particle::new(
                    // Average new position
                    (part1.x + part2.x) / 2.0,
                    (part1.y + part2.y) / 2.0,

                    x_vel,
                    y_vel,

                    mass_sum
                );
                
                // Remove particle j and replace particle i with the new particle.
                // Note that because we only swap_remove elements that occur after i, we only
                // swap_remove elements that we have yet to check collisions for, and therefore, we do
                // not skip any elements nor do we recalculate any collisions.
                parts.swap_remove(j);
                parts[i] = new_part;
            }

            j += 1;
        }

        i += 1;
    }

}

pub fn calculate_interactions(parts: &mut [Particle], rl: &RaylibHandle) {

    // Calculate the accelerationsot cleanly with a normal .iter() because you're removing elements from the same Vec you're iterating over. Rust's borrow checker is specifically going to stop you from doing that.

    // This is a terrible, horrible, slow way of doing this but idc really
    // Just wanna get this thing working first so I can then lookup some opts later
    let mut accelerations_x = Vec::<f32>::new();
    let mut accelerations_y = Vec::<f32>::new();

    accelerations_x.reserve_exact(parts.len());
    accelerations_y.reserve_exact(parts.len());

    for target in &*parts {
        let mut acc_x_sum = 0.0;
        let mut acc_y_sum = 0.0;

        for affector in &*parts {
            // TODO: Find a better rust lib for math
            // Original calculations in the notebook.
            // TODO: Upload original calculations online for easier access
            let delta_x = affector.x - target.x;
            let delta_y = affector.y - target.y;
            
            // We can't get NaN here because dx^2 and dy^2 are positives and the sum of
            // two positives is positive as well
            let distance_squared = (delta_x * delta_x + delta_y * delta_y).max(MIN_DISTANCE_SQUARED);
            let distance = distance_squared.sqrt();
            
            // if distance is 0, it means the target is the same as the affector, which makes no
            // sense so we abort this iter 
            if distance == 0.0 {
                continue
            }
            
            // We aborted if distance was 0, so we can safely use the divide operation.
            // Note that the normalized x and y values lie on the unit circle and are equivilant to
            // the sin/cos of the angle the target and affector make with the y axis
            let x_norm = delta_x / distance;
            let y_norm = delta_y / distance;

            // We now have all the values needed to calculate the new acceleration
            // Note that it's safe to divide by distance because it is always positive.
            // It was already explained why earlier.
            acc_x_sum += affector.mass / distance_squared * x_norm;
            acc_y_sum += affector.mass / distance_squared * y_norm;
        }

        // Multiply by gravitational constant
        acc_x_sum *= G;
        acc_y_sum *= G;

        // Add to the 
        accelerations_x.push(acc_x_sum);
        accelerations_y.push(acc_y_sum);
    }

    // Add accelerations to vels and vels to pos
    let delta_time = rl.get_frame_time();

    for (i, part) in parts.iter_mut().enumerate() {
        part.update(accelerations_x[i], accelerations_y[i], delta_time);
    }
}
