use godot::classes::image::Format;
use godot::classes::{FileAccess, Image, ImageTexture, Node2D};
use godot::prelude::*;
use sim::data::{load_materials_ron, load_reactions_ron};
use sim::dispatch::DispatchTable;
use sim::registry::MaterialRegistry;
use sim::world::World;
use sim::Pixel;

const WIDTH: u32 = 64;
const HEIGHT: u32 = 64;
const PIXEL_SCALE: i32 = 8;

#[derive(GodotClass)]
#[class(base=Node2D)]
struct PixelSimNode {
    world: Option<World>,
    dispatch: Option<DispatchTable>,
    image: Option<Gd<Image>>,
    texture: Option<Gd<ImageTexture>>,
    paint_material: u16,
    paused: bool,
    show_heat: bool,
    initialized: bool,
    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for PixelSimNode {
    fn init(base: Base<Node2D>) -> Self {
        Self {
            world: None,
            dispatch: None,
            image: None,
            texture: None,
            paint_material: 1,
            paused: false,
            show_heat: false,
            initialized: false,
            base,
        }
    }

    fn ready(&mut self) {
        let mat_text = load_file_text("res://addons/pixelsim/data/materials.ron");
        let rea_text = load_file_text("res://addons/pixelsim/data/reactions.ron");

        let defs = load_materials_ron(&mat_text).expect("failed to parse materials.ron");
        let registry = MaterialRegistry::new(defs);
        let reactions = load_reactions_ron(&rea_text).expect("failed to parse reactions.ron");
        let dispatch = DispatchTable::from_registry(&registry);

        let mut world = World::new(WIDTH, HEIGHT, registry, reactions, 0xDEADBEEF);

        let sand = world.registry.id_by_name("sand");
        let water = world.registry.id_by_name("water");
        let fire = world.registry.id_by_name("fire");
        let wall = world.registry.id_by_name("wall");

        // Build a small room with walls.
        for x in 0..WIDTH as i32 {
            world.set(x, 0, Pixel::EMPTY.with_material(wall));
            world.set(x, HEIGHT as i32 - 1, Pixel::EMPTY.with_material(wall));
        }
        for y in 0..HEIGHT as i32 {
            world.set(0, y, Pixel::EMPTY.with_material(wall));
            world.set(WIDTH as i32 - 1, y, Pixel::EMPTY.with_material(wall));
        }
        for y in 0..HEIGHT as i32 - 4 {
            world.set(WIDTH as i32 / 2, y, Pixel::EMPTY.with_material(wall));
        }

        world.paint_circle(16, 20, 6, sand);
        world.paint_circle(48, 20, 6, water);

        for x in (WIDTH as i32 / 2 - 3)..=(WIDTH as i32 / 2 + 3) {
            let p = Pixel::EMPTY
                .with_material(fire)
                .with_lifetime(world.registry.get(fire).lifetime);
            world.set(x, HEIGHT as i32 / 2, p);
        }

        self.paint_material = sand;
        self.dispatch = Some(dispatch);

        let mut image = Image::create(WIDTH as i32, HEIGHT as i32, false, Format::RGBA8)
            .expect("failed to create Image");
        upload_pixels(&world, &mut image, false);
        let texture = ImageTexture::create_from_image(&image)
            .expect("failed to create ImageTexture");

        self.image = Some(image);
        self.texture = Some(texture);
        self.world = Some(world);
        self.initialized = true;
        self.base_mut().queue_redraw();
    }

    fn draw(&mut self) {
        let texture = self.texture.clone();
        if let Some(texture) = texture {
            let size = Vector2::new(
                (WIDTH * PIXEL_SCALE as u32) as f32,
                (HEIGHT * PIXEL_SCALE as u32) as f32,
            );
            let rect = Rect2::new(Vector2::ZERO, size);
            self.base_mut().draw_texture_rect(&texture, rect, false);
        }
    }

    fn physics_process(&mut self, _delta: f64) {
        if !self.initialized {
            return;
        }
        let world = self.world.as_mut().unwrap();
        let dispatch = self.dispatch.as_ref().unwrap();
        if !self.paused {
            world.tick(dispatch);
        }
        if let Some(image) = self.image.as_mut() {
            upload_pixels(world, image, self.show_heat);
            if let Some(texture) = self.texture.as_mut() {
                texture.update(&*image);
            }
        }
        self.base_mut().queue_redraw();
    }
}

#[godot_api]
impl PixelSimNode {
    #[func]
    fn hello(&self) -> GString {
        "hi from rust".into()
    }

    #[func]
    fn paint_circle(&mut self, cx: i32, cy: i32, radius: i32, material_id: i32) {
        if let Some(world) = self.world.as_mut() {
            world.paint_circle(cx, cy, radius, material_id as u16);
        }
    }

    #[func]
    fn clear(&mut self) {
        if let Some(world) = self.world.as_mut() {
            for cell in world.cells.iter_mut() {
                *cell = Pixel::EMPTY;
            }
            world.active.clear();
            world.next_active.clear();
        }
    }

    #[func]
    fn set_paint_material(&mut self, material_id: i32) {
        self.paint_material = material_id as u16;
    }

    #[func]
    fn get_paint_material(&self) -> i32 {
        self.paint_material as i32
    }

    #[func]
    fn get_width(&self) -> i32 {
        WIDTH as i32
    }

    #[func]
    fn get_height(&self) -> i32 {
        HEIGHT as i32
    }

    #[func]
    fn get_pixel_scale(&self) -> i32 {
        PIXEL_SCALE
    }

    #[func]
    fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    #[func]
    fn is_paused(&self) -> bool {
        self.paused
    }

    #[func]
    fn get_material_name(&self, id: i32) -> GString {
        if let Some(world) = self.world.as_ref() {
            GString::from(world.registry.get(id as u16).id.as_str())
        } else {
            GString::from("?")
        }
    }

    #[func]
    fn get_material_id(&self, name: GString) -> i32 {
        if let Some(world) = self.world.as_ref() {
            world.registry.id_by_name(&name.to_string()) as i32
        } else {
            0
        }
    }

    #[func]
    fn toggle_heat(&mut self) {
        self.show_heat = !self.show_heat;
    }

    #[func]
    fn is_showing_heat(&self) -> bool {
        self.show_heat
    }
}

fn load_file_text(path: &str) -> String {
    use godot::classes::file_access::ModeFlags;
    let path = GString::from(path);
    let file = FileAccess::open(&path, ModeFlags::READ);
    let file = file.unwrap_or_else(|| panic!("failed to open: {}", path));
    file.get_as_text().to_string()
}

fn upload_pixels(world: &World, image: &mut Gd<Image>, show_heat: bool) {
    let bytes = if show_heat {
        world.to_heatmap_rgba_bytes()
    } else {
        world.to_rgba_bytes()
    };
    let packed = PackedByteArray::from(bytes.as_slice());
    image.set_data(WIDTH as i32, HEIGHT as i32, false, Format::RGBA8, &packed);
}

struct PixelSimExtension;

#[gdextension]
unsafe impl ExtensionLibrary for PixelSimExtension {}
