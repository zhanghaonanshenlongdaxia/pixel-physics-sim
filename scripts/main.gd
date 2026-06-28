extends Node2D

@onready var sim: PixelSimNode = $PixelSim
@onready var painter: Node = $Painter

var _material_names: Array[String] = ["sand", "water", "fire", "wall"]
var _current_index: int = 0

func _ready() -> void:
	print(sim.hello())

func _process(_delta: float) -> void:
	queue_redraw()

func _draw() -> void:
	# Draw HUD text.
	var mat_name = sim.get_material_name(sim.get_paint_material())
	var status = "PAUSED" if sim.is_paused() else ""
	var heat = "HEAT" if sim.is_showing_heat() else ""
	var info = "Material: %s  Brush: %d  %s  %s" % [mat_name, painter._brush_radius, status, heat]
	draw_string(ThemeDB.fallback_font, Vector2(10, 20), info, HORIZONTAL_ALIGNMENT_LEFT, -1, 14, Color.WHITE)

	var help = "[1-4] Material  [P] Pause  [C] Clear  [H] Heat  [ ] ] Brush size"
	draw_string(ThemeDB.fallback_font, Vector2(10, 40), help, HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color(0.7, 0.7, 0.7))
