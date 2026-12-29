use super::Scene;
use crate::world::{World, DT};
use dankgine::core::solver::SUB_STEPS;
use dankgine::geometry::vector::Vec2;
use dankgine::geometry::verlet::VerletObject;

/// The table fits into the engine's round container, which is never touched.
const TABLE_MIN: Vec2 = Vec2 { x: 40.0, y: 170.0 };
const TABLE_MAX: Vec2 = Vec2 { x: 560.0, y: 430.0 };

const RADIUS: f32 = 11.0;
const ROWS: usize = 5;
const COLORS: [u32; 4] = [0xf26b3a, 0xf4b942, 0x4fa3a5, 0x7d8cc4];
const CUE_COLOR: u32 = 0xe8e4d9;
const CUE: usize = 0;

/// Shot speed per unit of distance between cue ball and pointer
const POWER: f32 = 9.0;
const MIN_SPEED: f32 = 300.0;
const MAX_SPEED: f32 = 2600.0;

/// Engine updates per frame. Short updates keep the bounces precise.
const UPDATES: usize = 4;
const UPDATE_DT: f32 = DT / UPDATES as f32;
const SUB_DT: f32 = UPDATE_DT / SUB_STEPS as f32;
/// 0 is the engine's own behavior, 1 loses no energy.
const BALL_BOUNCE: f32 = 0.95;
const CUSHION_BOUNCE: f32 = 0.85;
/// Speed lost per second through rolling
const FRICTION: f32 = 220.0;

/// A billiard table without gravity. A click shoots the cue ball
/// away from the pointer, as if the aim line was the cue.
///
/// The engine only pushes overlapping bodies apart. That stops their approach
/// but does not make them bounce, which feels sluggish here. So the scene looks
/// at how the engine changed each velocity and applies that change (almost)
/// twice, which turns the stop into a bounce.
pub struct Billiards;

impl Scene for Billiards {
    fn setup(&mut self, world: &mut World) {
        let still = Vec2::new(0.0, 0.0);
        world.solver.gravity = still;
        world.spawn(Vec2::new(150.0, 300.0), still, RADIUS, CUE_COLOR);

        let spacing = RADIUS * 2.0 + 0.2;
        for row in 0..ROWS {
            for i in 0..=row {
                let position = Vec2::new(
                    390.0 + row as f32 * spacing * 0.8661,
                    300.0 + (i as f32 - row as f32 / 2.0) * spacing,
                );
                world.spawn(position, still, RADIUS, COLORS[(row + i) % COLORS.len()]);
            }
        }
    }

    fn before_step(&mut self, world: &mut World) {
        let Some(pointer) = world.released_at.take() else {
            return;
        };
        let cue = &mut world.bodies[CUE];
        let direction = cue.current_position - pointer;
        let distance = direction.length();
        if distance > 0.0 {
            let speed = (distance * POWER).clamp(MIN_SPEED, MAX_SPEED);
            set_velocity(cue, direction * (speed / distance));
        }
    }

    fn step(&mut self, world: &mut World) {
        for _ in 0..UPDATES {
            let before: Vec<Vec2> = world.bodies.iter().map(velocity).collect();
            world.solver.update(UPDATE_DT, &mut world.bodies);
            for (body, before) in world.bodies.iter_mut().zip(before) {
                let change = velocity(body) - before;
                let bounced = before + change * (1.0 + BALL_BOUNCE);
                set_velocity(body, roll(bounced));
                bounce_off_cushions(body);
            }
        }
        world.frame += 1;
    }

    fn table(&self) -> Option<(Vec2, Vec2)> {
        Some((TABLE_MIN, TABLE_MAX))
    }

    fn aim_line(&self, world: &World) -> Option<(Vec2, Vec2)> {
        let pointer = world.hover?;
        Some((world.bodies[CUE].current_position, pointer))
    }
}

fn velocity(body: &VerletObject) -> Vec2 {
    (body.current_position - body.old_position) / SUB_DT
}

fn set_velocity(body: &mut VerletObject, velocity: Vec2) {
    body.old_position = body.current_position - velocity * SUB_DT;
}

fn roll(velocity: Vec2) -> Vec2 {
    let speed = velocity.length();
    let slower = speed - FRICTION * UPDATE_DT;
    if slower > 0.0 {
        velocity * (slower / speed)
    } else {
        Vec2::new(0.0, 0.0)
    }
}

fn bounce_off_cushions(body: &mut VerletObject) {
    let mut velocity = velocity(body);
    let position = &mut body.current_position;
    for (position, velocity, min, max) in [
        (&mut position.x, &mut velocity.x, TABLE_MIN.x, TABLE_MAX.x),
        (&mut position.y, &mut velocity.y, TABLE_MIN.y, TABLE_MAX.y),
    ] {
        let inside = position.clamp(min + RADIUS, max - RADIUS);
        // Only if it is still moving outwards
        if (*position - inside) * *velocity > 0.0 {
            *velocity *= -CUSHION_BOUNCE;
        }
        *position = inside;
    }
    set_velocity(body, velocity);
}
