use dankgine::core::solver::{BroadPhase, Solver, SUB_STEPS};
use dankgine::geometry::vector::Vec2;
use dankgine::geometry::verlet::VerletObject;

/// Duration of one frame in seconds.
pub const DT: f32 = 0.016;
const SUB_DT: f32 = DT / SUB_STEPS as f32;

/// The engine's bodies and solver plus what the demos need on top of them.
pub struct World {
    pub solver: Solver,
    pub bodies: Vec<VerletObject>,
    /// `0xRRGGBB` for the body with the same index.
    pub colors: Vec<u32>,
    pub frame: u32,
    /// Where the pointer went down. Scenes take this to grab a body once.
    pub pressed_at: Option<Vec2>,
    /// Pointer position while it is pressed.
    pub pointer: Option<Vec2>,
    /// Where the pointer was let go. Scenes take this to react once.
    pub released_at: Option<Vec2>,
    /// Pointer position over the stage, pressed or not.
    pub hover: Option<Vec2>,
}

impl World {
    pub fn new(broad_phase: BroadPhase) -> World {
        World {
            solver: Solver {
                broad_phase,
                ..Solver::new()
            },
            bodies: Vec::new(),
            colors: Vec::new(),
            frame: 0,
            pressed_at: None,
            pointer: None,
            released_at: None,
            hover: None,
        }
    }

    pub fn step(&mut self) {
        self.solver.update(DT, &mut self.bodies);
        self.frame += 1;
    }

    /// Adds a body with a velocity in units per second.
    pub fn spawn(&mut self, position: Vec2, velocity: Vec2, radius: f32, color: u32) {
        self.bodies.push(VerletObject::new(position, radius));
        self.colors.push(color);
        self.set_velocity(self.bodies.len() - 1, velocity);
    }

    pub fn velocity(&self, index: usize) -> Vec2 {
        let body = &self.bodies[index];
        (body.current_position - body.old_position) / SUB_DT
    }

    /// Verlet bodies store no velocity, it is implied by the previous position.
    pub fn set_velocity(&mut self, index: usize, velocity: Vec2) {
        let body = &mut self.bodies[index];
        body.old_position = body.current_position - velocity * SUB_DT;
    }

    /// Scales the velocity of all bodies.
    pub fn damp(&mut self, factor: f32) {
        for body in &mut self.bodies {
            let step = body.current_position - body.old_position;
            body.old_position = body.current_position - step * factor;
        }
    }

    /// Accelerates a body for the coming frame.
    pub fn accelerate(&mut self, index: usize, acceleration: Vec2) {
        // The engine clears accelerations after the first sub step, so that one
        // has to carry the whole frame.
        self.bodies[index].accelerate(acceleration * SUB_STEPS as f32);
    }

    /// The body closest to `point` whose edge is at most `reach` away from it.
    pub fn body_near(&self, point: Vec2, reach: f32) -> Option<usize> {
        self.bodies
            .iter()
            .map(|body| (body.current_position - point).length() - body.radius)
            .enumerate()
            .filter(|(_, distance)| *distance <= reach)
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(index, _)| index)
    }

    /// Pushes bodies away from the pressed pointer.
    pub fn stir(&mut self) {
        const REACH: f32 = 60.0;
        const SPEED: f32 = 500.0;

        let Some(pointer) = self.pointer else { return };
        for index in 0..self.bodies.len() {
            let offset = self.bodies[index].current_position - pointer;
            let distance = offset.length();
            if distance > 0.0 && distance < REACH {
                self.set_velocity(index, offset * (SPEED / distance));
            }
        }
    }
}

/// Shortens `vector` to at most `max` while keeping its direction.
pub fn clamp_length(vector: Vec2, max: f32) -> Vec2 {
    let length = vector.length();
    if length > max {
        vector * (max / length)
    } else {
        vector
    }
}
