use crate::consts::{ SCREEN_WIDTH, SCREEN_HEIGHT };

#[derive(Clone)]
pub struct Particle {
    pub x: f32, // m
    pub y: f32, // m

    pub x_vel: f32, // m/sec
    pub y_vel: f32, // m/sec

    pub mass: f32 // kg
}

impl Particle {
    #[allow(unused)]
    pub fn new_stationary(x: f32, y: f32, mass: f32) -> Self {
        Self {
            x, y,

            x_vel: 0.0,
            y_vel: 0.0,

            mass
        }
    }

    #[allow(unused)]
    pub fn new(x: f32, y: f32, x_vel: f32, y_vel: f32, mass: f32) -> Self {
        Self {
            x, y,
            x_vel, y_vel,

            mass
        }
    }

    pub fn get_radius(&self) -> f32 {
        (self.mass * 100.0).powf(0.25)
    }

    pub fn get_screen_pos(&self) -> (f32, f32) {
        (
            SCREEN_WIDTH as f32 / 2.0 + (self.x * 5.0),
            SCREEN_HEIGHT as f32 / 2.0 + (self.y * 5.0),
        )
    }

    pub fn update(&mut self, x_acc: f32, y_acc: f32, dt: f32) {
        // Add acceleration to particle's velocity
        self.x_vel += x_acc * dt;
        self.y_vel += y_acc * dt;

        // Add particle's velocity to particle's position
        self.x += self.x_vel * dt;
        self.y += self.y_vel * dt;

        // Bounce off edge of screen
        let (scr_x_pos, scr_y_pos) = self.get_screen_pos();
        
        if scr_x_pos < 0.0 || scr_x_pos > SCREEN_WIDTH as f32 {
            self.x_vel *= -1.0;
        }

        if scr_y_pos < 0.0 || scr_y_pos > SCREEN_HEIGHT as f32 {
            self.y_vel *= -1.0;
        }
    }
}

