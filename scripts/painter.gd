extends Node

## Handles mouse painting and keyboard shortcuts for the pixel sim.
## Attach as a sibling of PixelSimNode in the scene tree.

@export var sim_path: NodePath = "../PixelSim"

@onready var sim: PixelSimNode = get_node(sim_path)

var _brush_radius: int = 3
var _is_painting: bool = false
var _current_material: int = 1  # Default: sand

func _ready() -> void:
	_current_material = sim.get_material_id("sand")

func _unhandled_input(event: InputEvent) -> void:
	# Keyboard shortcuts for material selection.
	if event is InputEventKey and event.pressed:
		match event.keycode:
			KEY_1:
				_current_material = sim.get_material_id("sand")
			KEY_2:
				_current_material = sim.get_material_id("water")
			KEY_3:
				_current_material = sim.get_material_id("fire")
			KEY_4:
				_current_material = sim.get_material_id("wall")
			KEY_C:
				sim.clear()
			KEY_P:
				sim.set_paused(!sim.is_paused())
			KEY_H:
				sim.toggle_heat()
			KEY_BRACKETLEFT:
				_brush_radius = maxi(1, _brush_radius - 1)
			KEY_BRACKETRIGHT:
				_brush_radius = mini(10, _brush_radius + 1)

	# Mouse button to start/stop painting.
	if event is InputEventMouseButton:
		if event.button_index == MOUSE_BUTTON_LEFT:
			_is_painting = event.pressed
			if _is_painting:
				_paint_at(event.position)
		elif event.button_index == MOUSE_BUTTON_RIGHT:
			_is_painting = event.pressed
			if _is_painting:
				_erase_at(event.position)

	# Mouse motion while painting.
	if event is InputEventMouseMotion:
		if Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT):
			_paint_at(event.position)
		elif Input.is_mouse_button_pressed(MOUSE_BUTTON_RIGHT):
			_erase_at(event.position)

func _paint_at(screen_pos: Vector2) -> void:
	var sim_pos = _screen_to_sim(screen_pos)
	sim.paint_circle(int(sim_pos.x), int(sim_pos.y), _brush_radius, _current_material)

func _erase_at(screen_pos: Vector2) -> void:
	var sim_pos = _screen_to_sim(screen_pos)
	sim.paint_circle(int(sim_pos.x), int(sim_pos.y), _brush_radius, 0)

func _screen_to_sim(screen_pos: Vector2) -> Vector2:
	var scale = sim.get_pixel_scale()
	return Vector2(screen_pos.x / scale, screen_pos.y / scale)
