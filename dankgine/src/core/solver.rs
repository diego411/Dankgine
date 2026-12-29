use crate::{
    collisions::solvers::solver::{brute_force_solve, quadtree_solve},
    geometry::vector::Vec2,
    geometry::verlet::VerletObject,
};

/// Every body is kept inside this circle.
pub const CONTAINER_CENTER: Vec2 = Vec2 { x: 300.0, y: 300.0 };
pub const CONTAINER_RADIUS: f32 = 300.0;

/// Number of integration steps performed per call to [`Solver::update`].
pub const SUB_STEPS: usize = 8;

/// How pairs of possibly colliding bodies are found.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub enum BroadPhase {
    #[default]
    QuadTree,
    BruteForce,
}

#[derive(Serialize, Deserialize, Clone, Copy, Default)]
pub struct Solver {
    pub gravity: Vec2,
    pub broad_phase: BroadPhase,
}

impl Solver {
    pub fn new() -> Solver {
        Solver {
            gravity: Vec2::new(0.0, 1000.0),
            broad_phase: BroadPhase::QuadTree,
        }
    }

    pub fn update(self, dt: f32, bodies: &mut Vec<VerletObject>) {
        let sub_dt = dt / SUB_STEPS as f32;
        for _ in 0..SUB_STEPS {
            self.apply_gravity(bodies);
            self.apply_constraint(bodies);
            self.solve_collisions(bodies);
            self.update_position(sub_dt, bodies);
        }
    }

    fn update_position(&self, dt: f32, bodies: &mut Vec<VerletObject>) {
        for body in bodies {
            body.update_position(dt);
        }
    }

    fn apply_gravity(self, bodies: &mut Vec<VerletObject>) {
        for body in bodies {
            body.accelerate(self.gravity);
        }
    }

    fn apply_constraint(self, bodies: &mut Vec<VerletObject>) {
        for body in bodies {
            let diff = body.current_position - CONTAINER_CENTER;
            let dist = diff.length();
            if dist > CONTAINER_RADIUS - body.radius {
                let n = diff / dist;
                body.current_position = CONTAINER_CENTER + n * (CONTAINER_RADIUS - body.radius);
            }
        }
    }

    fn solve_collisions(self, bodies: &mut Vec<VerletObject>) {
        match self.broad_phase {
            BroadPhase::QuadTree => quadtree_solve(bodies),
            BroadPhase::BruteForce => brute_force_solve(bodies),
        }
    }
}
