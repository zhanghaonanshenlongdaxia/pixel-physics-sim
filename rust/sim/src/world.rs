use crate::dispatch::DispatchTable;
use crate::pixel::Pixel;
use crate::reaction::Reaction;
use crate::registry::MaterialRegistry;
use std::collections::HashSet;

pub type ActiveKey = u32;

pub struct World {
    pub width: u32,
    pub height: u32,
    pub cells: Vec<Pixel>,
    pub active: HashSet<ActiveKey>,
    pub next_active: HashSet<ActiveKey>,
    pub registry: MaterialRegistry,
    pub reactions: Vec<Reaction>,
    pub tick: u64,
    rng_state: u64,
}

impl World {
    pub fn new(
        width: u32,
        height: u32,
        registry: MaterialRegistry,
        reactions: Vec<Reaction>,
        seed: u64,
    ) -> Self {
        let size = (width * height) as usize;
        Self {
            width,
            height,
            cells: vec![Pixel::EMPTY; size],
            active: HashSet::new(),
            next_active: HashSet::new(),
            registry,
            reactions,
            tick: 0,
            rng_state: seed,
        }
    }

    #[inline]
    fn idx(&self, x: i32, y: i32) -> usize {
        (y as u32 * self.width + x as u32) as usize
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32
    }

    pub fn get(&self, x: i32, y: i32) -> Pixel {
        if self.in_bounds(x, y) {
            self.cells[self.idx(x, y)]
        } else {
            Pixel::EMPTY
        }
    }

    fn set_internal(&mut self, x: i32, y: i32, pixel: Pixel) {
        if !self.in_bounds(x, y) {
            return;
        }
        let i = self.idx(x, y);
        self.cells[i] = pixel;
    }

    pub fn set(&mut self, x: i32, y: i32, pixel: Pixel) {
        if !self.in_bounds(x, y) {
            return;
        }
        self.set_internal(x, y, pixel);
        self.next_active.insert(pack(x, y));
    }

    pub fn paint_circle(&mut self, cx: i32, cy: i32, radius: i32, material_id: u16) {
        let r2 = radius * radius;
        for y in (cy - radius)..=(cy + radius) {
            for x in (cx - radius)..=(cx + radius) {
                let dx = x - cx;
                let dy = y - cy;
                if dx * dx + dy * dy <= r2 {
                    self.set(x, y, Pixel::EMPTY.with_material(material_id));
                }
            }
        }
    }

    pub fn to_rgba_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.cells.len() * 4);
        for pixel in &self.cells {
            out.extend_from_slice(&pixel.to_rgba(&self.registry));
        }
        out
    }

    /// Render the grid as a heat map: temperature → color gradient.
    /// Empty cells are transparent. Hot cells are red/yellow, cold cells are blue.
    pub fn to_heatmap_rgba_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.cells.len() * 4);
        for pixel in &self.cells {
            if pixel.is_empty() {
                out.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }
            let t = pixel.temperature() as f32 / 1023.0; // normalize to 0..1
            let (r, g, b) = temperature_to_color(t);
            out.extend_from_slice(&[r, g, b, 255]);
        }
        out
    }

    pub fn tick(&mut self, dispatch: &DispatchTable) {
        if self.active.is_empty() {
            self.active.extend(self.next_active.drain());
            self.tick += 1;
            return;
        }

        let keys: Vec<ActiveKey> = self.active.drain().collect();

        // Phase 1: run reactions BEFORE movement so adjacent materials react
        // before they move apart (e.g. fire + water → steam).
        for k in &keys {
            let x = unpack_x(*k);
            let y = unpack_y(*k);
            self.run_reactions_at(x, y);
        }

        // Phase 2: movement.
        let mut fallers: Vec<ActiveKey> = Vec::with_capacity(keys.len());
        let mut risers: Vec<ActiveKey> = Vec::with_capacity(keys.len());
        for &k in &keys {
            let p = self.cells[self.idx(unpack_x(k), unpack_y(k))];
            let mat = self.registry.get(p.material_id());
            if mat.density < 0 {
                risers.push(k);
            } else {
                fallers.push(k);
            }
        }

        risers.sort_by_key(|&k| unpack_y(k));
        fallers.sort_by_key(|&k| std::cmp::Reverse(unpack_y(k)));

        for k in risers.iter().chain(fallers.iter()) {
            let x = unpack_x(*k);
            let y = unpack_y(*k);
            let p = self.cells[self.idx(x, y)];
            if p.is_empty() {
                continue;
            }
            dispatch.run(self, x, y, p.material_id());
        }

        // Phase 3: heat propagation and lifetime decay.
        self.propagate_heat();
        self.decay_lifetime();

        // Anything touched this tick stays active next tick.
        self.active.extend(self.next_active.drain());
        self.tick += 1;
    }

    fn run_reactions_at(&mut self, x: i32, y: i32) {
        let p = self.get(x, y);
        if p.is_empty() {
            return;
        }
        let my_id = p.material_id();

        for r in &self.reactions.clone() {
            if self.registry.id_by_name(&r.trigger.self_material) != my_id {
                continue;
            }

            for (nx, ny) in neighbors_4(x, y) {
                let np = self.get(nx, ny);
                if np.is_empty() {
                    continue;
                }
                if self.registry.id_by_name(&r.trigger.neighbor_material) != np.material_id() {
                    continue;
                }
                if let Some(tmin) = r.trigger.self_temp_min {
                    if p.temperature() < tmin {
                        continue;
                    }
                }

                if self.rand_chance(r.outcome.chance) {
                    let self_to = self.registry.id_by_name(&r.outcome.self_to);
                    let cur = self.get(x, y);
                    self.set(x, y, cur.with_material(self_to));

                    if r.outcome.consume_neighbor {
                        self.set(nx, ny, Pixel::EMPTY);
                    } else {
                        let neighbor_to = self.registry.id_by_name(&r.outcome.neighbor_to);
                        let cur_n = self.get(nx, ny);
                        self.set(nx, ny, cur_n.with_material(neighbor_to));
                    }
                }
            }
        }
    }

    fn propagate_heat(&mut self) {
        let keys: Vec<ActiveKey> = self.next_active.iter().copied().collect();
        for k in &keys {
            let x = unpack_x(*k);
            let y = unpack_y(*k);
            let i = self.idx(x, y);
            let p = self.cells[i];
            let mat = self.registry.get(p.material_id());

            if mat.heat_emission > 0 {
                for (nx, ny) in neighbors_4(x, y) {
                    if !self.in_bounds(nx, ny) {
                        continue;
                    }
                    let ni = self.idx(nx, ny);
                    let np = self.cells[ni];
                    let t = np
                        .temperature()
                        .saturating_add(mat.heat_emission as u16);
                    self.cells[ni] = np.with_temperature(t);
                    self.next_active.insert(pack(nx, ny));
                }
            }

            if p.temperature() > 0 && mat.cooling_rate > 0 {
                let t = p.temperature().saturating_sub(mat.cooling_rate as u16);
                self.cells[i] = p.with_temperature(t);
            }
        }
    }

    fn decay_lifetime(&mut self) {
        let keys: Vec<ActiveKey> = self.next_active.iter().copied().collect();
        for k in &keys {
            let x = unpack_x(*k);
            let y = unpack_y(*k);
            let i = self.idx(x, y);
            let p = self.cells[i];
            if p.is_empty() {
                continue;
            }
            let mat = self.registry.get(p.material_id());
            if mat.lifetime == 0 {
                continue;
            }
            let lt = p.lifetime();
            if lt == 0 {
                // Material has exhausted its lifetime; turn to air.
                self.set(x, y, Pixel::EMPTY);
            } else {
                self.set(x, y, p.with_lifetime(lt - 1));
            }
        }
    }

    // ------------------------------------------------------------------
    // Movement helpers used by dispatch functions.
    // ------------------------------------------------------------------

    /// Try to move straight down. Returns true if moved.
    pub fn try_move_down(&mut self, x: i32, y: i32, density: i32) -> bool {
        self.try_swap_density(x, y, x, y + 1, density)
    }

    /// Swap (x,y) with (nx,ny) if the target is empty or contains a lighter material.
    /// Returns true if swapped. Marks both cells as active for next tick.
    pub fn try_swap_density(
        &mut self,
        x: i32,
        y: i32,
        nx: i32,
        ny: i32,
        density: i32,
    ) -> bool {
        if !self.in_bounds(nx, ny) {
            return false;
        }

        let target = self.cells[self.idx(nx, ny)];
        if !target.is_empty() {
            let target_mat = self.registry.get(target.material_id());
            // Only move into materials with lower density.
            if target_mat.density >= density {
                return false;
            }
        }

        let current = self.cells[self.idx(x, y)];
        self.set_internal(x, y, target);
        self.set_internal(nx, ny, current);
        self.next_active.insert(pack(x, y));
        self.next_active.insert(pack(nx, ny));
        true
    }

    /// Try to move the liquid horizontally up to `max_distance` cells.
    /// Scans in the chosen direction and swaps into the first valid cell.
    /// Returns true if moved.
    pub fn try_flow_horizontal(
        &mut self,
        x: i32,
        y: i32,
        density: i32,
        max_distance: i32,
        left_first: bool,
    ) -> bool {
        let dx = if left_first { -1 } else { 1 };
        for dist in 1..=max_distance {
            let nx = x + dx * dist;
            if !self.in_bounds(nx, y) {
                return false;
            }
            let target = self.cells[self.idx(nx, y)];
            if !target.is_empty() {
                let target_mat = self.registry.get(target.material_id());
                if target_mat.density >= density {
                    // Hit a wall or heavier material; stop scanning this direction.
                    return false;
                }
                // Lighter material (e.g. gas) — keep scanning past it.
                continue;
            }
            // Found empty cell. Move there.
            return self.try_swap_density(x, y, nx, y, density);
        }
        false
    }

    // ------------------------------------------------------------------
    // RNG helpers (deterministic xorshift64).
    // ------------------------------------------------------------------

    pub fn rand_bool(&mut self) -> bool {
        xorshift64(&mut self.rng_state) & 1 == 0
    }

    /// chance: 0..255, higher = more likely.
    pub fn rand_chance(&mut self, chance: u8) -> bool {
        if chance == 0 {
            return false;
        }
        if chance >= 255 {
            return true;
        }
        (xorshift64(&mut self.rng_state) & 0xFF) < chance as u64
    }
}

fn xorshift64(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

/// Map normalized temperature (0..1) to RGB color.
/// Cold (0) = black → blue → cyan → yellow → red → white (1).
fn temperature_to_color(t: f32) -> (u8, u8, u8) {
    let t = t.clamp(0.0, 1.0);
    if t < 0.25 {
        // black → blue
        let s = t / 0.25;
        (0, 0, (s * 255.0) as u8)
    } else if t < 0.5 {
        // blue → cyan
        let s = (t - 0.25) / 0.25;
        (0, (s * 255.0) as u8, 255)
    } else if t < 0.75 {
        // cyan → yellow
        let s = (t - 0.5) / 0.25;
        ((s * 255.0) as u8, 255, ((1.0 - s) * 255.0) as u8)
    } else {
        // yellow → red → white
        let s = (t - 0.75) / 0.25;
        (255, ((1.0 - s) * 255.0) as u8, (s * 255.0) as u8)
    }
}

fn neighbors_4(x: i32, y: i32) -> [(i32, i32); 4] {
    [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
}

#[inline]
pub fn pack(x: i32, y: i32) -> ActiveKey {
    ((y as u32) << 12) | (x as u32)
}

#[inline]
pub fn unpack_x(k: ActiveKey) -> i32 {
    (k & 0xFFF) as i32
}

#[inline]
pub fn unpack_y(k: ActiveKey) -> i32 {
    (k >> 12) as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::load_materials_ron;

    fn test_registry() -> MaterialRegistry {
        let ron = include_str!("../../../addons/pixelsim/data/materials.ron");
        let defs = load_materials_ron(ron).unwrap();
        MaterialRegistry::new(defs)
    }

    #[test]
    fn sand_falls_to_floor() {
        let reg = test_registry();
        let dispatch = DispatchTable::from_registry(&reg);
        let mut world = World::new(16, 16, reg, Vec::new(), 0xDEADBEEF);
        let sand = world.registry.id_by_name("sand");
        let wall = world.registry.id_by_name("wall");

        // Floor at y = 14.
        for x in 0..16 {
            world.set(x, 14, Pixel::EMPTY.with_material(wall));
        }

        // Single sand pixel at y = 4.
        world.set(8, 4, Pixel::EMPTY.with_material(sand));

        // Tick until it settles on the floor (y = 13).
        for _ in 0..20 {
            world.tick(&dispatch);
        }

        assert_eq!(world.get(8, 13).material_id(), sand);
        assert!(world.get(8, 4).is_empty());
    }

    #[test]
    fn water_spreads_horizontally() {
        let reg = test_registry();
        let dispatch = DispatchTable::from_registry(&reg);
        let mut world = World::new(16, 16, reg, Vec::new(), 0xDEADBEEF);
        let water = world.registry.id_by_name("water");
        let wall = world.registry.id_by_name("wall");

        // Build a U-shaped container: floor + two side walls.
        for x in 0..16 {
            world.set(x, 14, Pixel::EMPTY.with_material(wall));
        }
        for y in 10..15 {
            world.set(0, y, Pixel::EMPTY.with_material(wall));
            world.set(15, y, Pixel::EMPTY.with_material(wall));
        }

        // Drop water into the container.
        for _ in 0..50 {
            world.set(8, 8, Pixel::EMPTY.with_material(water));
            world.tick(&dispatch);
        }

        // After many ticks, water should have spread out.
        // Count how many cells on the floor row (y=13) contain water.
        let mut water_count = 0;
        for x in 1..15 {
            if world.get(x, 13).material_id() == water {
                water_count += 1;
            }
        }
        // Water should have spread across more than just 1 cell.
        assert!(
            water_count >= 2,
            "expected water to spread, but found {} water cells",
            water_count
        );
    }

    #[test]
    fn fire_extinguishes_water_to_steam() {
        use crate::data::load_reactions_ron;

        let reg = test_registry();
        let ron_reactions = include_str!("../../../addons/pixelsim/data/reactions.ron");
        let reactions = load_reactions_ron(ron_reactions).unwrap();
        let dispatch = DispatchTable::from_registry(&reg);

        let mut world = World::new(16, 16, reg, reactions, 0xDEADBEEF);
        let fire = world.registry.id_by_name("fire");
        let water = world.registry.id_by_name("water");
        let steam = world.registry.id_by_name("steam");

        // Place fire and water next to each other.
        let fire_p = Pixel::EMPTY.with_material(fire).with_lifetime(120);
        world.set(8, 8, fire_p);
        world.set(9, 8, Pixel::EMPTY.with_material(water));

        // First tick wakes up the newly placed pixels.
        world.tick(&dispatch);
        // Second tick processes them (reactions + movement).
        world.tick(&dispatch);

        // Fire and water should no longer be at their original positions.
        // Fire → steam (which rises), water → air (consumed).
        let a = world.get(8, 8).material_id();
        let b = world.get(9, 8).material_id();
        assert_ne!(a, fire, "fire should have reacted");
        assert_ne!(b, water, "water should have been consumed");

        // There should be at least one steam cell nearby (fire turned to steam
        // and may have risen).
        let mut found_steam = false;
        for dy in -2..=2 {
            for dx in -2..=2 {
                if world.get(8 + dx, 8 + dy).material_id() == steam {
                    found_steam = true;
                }
            }
        }
        assert!(found_steam, "expected at least one steam cell from the reaction");
    }
}
