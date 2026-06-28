use crate::material::{MaterialDef, MaterialState};
use crate::registry::MaterialRegistry;
use crate::world::World;

pub type BehaviorFn = fn(&mut World, x: i32, y: i32, mat: &MaterialDef);

pub struct DispatchTable {
    pub behaviors: Vec<BehaviorFn>,
}

impl DispatchTable {
    pub fn from_registry(reg: &MaterialRegistry) -> Self {
        let max_id = reg.len();
        let mut behaviors: Vec<BehaviorFn> = Vec::with_capacity(max_id as usize + 1);
        behaviors.push(beh_static as BehaviorFn); // id 0 = empty, unused

        for id in 1..=max_id {
            let mat = reg.get(id);
            let behavior = choose_behavior(mat);
            behaviors.push(behavior);
        }

        Self { behaviors }
    }

    pub fn run(&self, world: &mut World, x: i32, y: i32, mat_id: u16) {
        // Clone material def so `world` can be borrowed mutably during behavior.
        let behavior = self.behaviors[mat_id as usize];
        let mat = world.registry.get(mat_id).clone();
        behavior(world, x, y, &mat);
    }
}

fn choose_behavior(mat: &MaterialDef) -> BehaviorFn {
    if !mat.gravity {
        return beh_static;
    }

    match mat.state {
        MaterialState::Solid => beh_solid_falls,
        MaterialState::Liquid => beh_liquid_flows,
        MaterialState::Gas => beh_gas_rises,
    }
}

fn beh_static(_world: &mut World, _x: i32, _y: i32, _mat: &MaterialDef) {}

fn beh_solid_falls(world: &mut World, x: i32, y: i32, mat: &MaterialDef) {
    if world.try_move_down(x, y, mat.density) {
        return;
    }

    let left_first = world.rand_bool();
    let dirs: [(i32, i32); 2] = if left_first {
        [(-1, 1), (1, 1)]
    } else {
        [(1, 1), (-1, 1)]
    };

    for (dx, dy) in dirs {
        if world.rand_chance(mat.dispersion)
            && world.try_swap_density(x, y, x + dx, y + dy, mat.density)
        {
            return;
        }
    }
}

fn beh_liquid_flows(world: &mut World, x: i32, y: i32, mat: &MaterialDef) {
    // 1. Fall straight down.
    if world.try_move_down(x, y, mat.density) {
        return;
    }

    // 2. Slide down diagonals.
    let left_first = world.rand_bool();
    let diagonals: [(i32, i32); 2] = if left_first {
        [(-1, 1), (1, 1)]
    } else {
        [(1, 1), (-1, 1)]
    };
    for (dx, dy) in diagonals {
        if world.rand_chance(mat.dispersion)
            && world.try_swap_density(x, y, x + dx, y + dy, mat.density)
        {
            return;
        }
    }

    // 3. Spread horizontally up to flow_speed cells.
    let max_dist = mat.flow_speed.max(1) as i32;
    let left_first = world.rand_bool();
    if world.try_flow_horizontal(x, y, mat.density, max_dist, left_first) {
        return;
    }
    world.try_flow_horizontal(x, y, mat.density, max_dist, !left_first);
}

fn beh_gas_rises(world: &mut World, x: i32, y: i32, mat: &MaterialDef) {
    if world.try_swap_density(x, y, x, y - 1, mat.density) {
        return;
    }

    let left_first = world.rand_bool();
    let dirs: [(i32, i32); 2] = if left_first {
        [(-1, -1), (1, -1)]
    } else {
        [(1, -1), (-1, -1)]
    };

    for (dx, dy) in dirs {
        if world.rand_chance(mat.dispersion)
            && world.try_swap_density(x, y, x + dx, y + dy, mat.density)
        {
            return;
        }
    }
}
