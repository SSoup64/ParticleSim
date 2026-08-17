pub const SCREEN_WIDTH: u32 = 1080;
pub const SCREEN_HEIGHT: u32 = 720;

pub const G: f32 = 1.0; 

// How close two objects can get (in relation to their sizes) without colliding.
pub const COLLISION_THRESHOLD_MULTIPLIER: f32 = 0.05;
// What's the closest the engine can consider two objects to be.
// (To make sure that objects aren't shot at super speeds)
pub const MIN_DISTANCE_SQUARED: f32 = 0.01;
