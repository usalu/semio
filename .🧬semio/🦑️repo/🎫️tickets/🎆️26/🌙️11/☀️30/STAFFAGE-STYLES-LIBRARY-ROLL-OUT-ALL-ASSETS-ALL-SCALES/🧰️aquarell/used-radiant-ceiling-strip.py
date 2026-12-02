"""🎨 Long radiant ceiling strip stored on bearers."""
from garden import draw

PALETTE = {
    "wood": ("softwood", "yellow-ochre", .8),
    "coat": ("coated-steel", "paper", .8),
    "wool": ("mineral-wool", "yellow-ochre-pale", .8),
    "pipe": ("steel-tube", "shadow-blue", .8),
    "loop": ("galvanised-steel", "neutral-tint", .8),
}


def scale50(p):
    p.cloud("sleeper-0p6", "bearers", "wood", 1, (0.6, 0, 0, 0.05, 0.55, 16), (0.6, 0.1, 0, 0.05, 0.55, 16))
    p.cloud("sleeper-3", "bearers", "wood", 1, (3, 0, 0, 0.05, 0.55, 16), (3, 0.1, 0, 0.05, 0.55, 16))
    p.cloud("sleeper-5p4", "bearers", "wood", 1, (5.4, 0, 0, 0.05, 0.55, 16), (5.4, 0.1, 0, 0.05, 0.55, 16))
    p.cloud("plate", "panel", "coat", 2, (3, 0.1, 0, 3, 0.45, 16), (3, 0.108, 0, 3, 0.45, 16))
    p.cloud("wool", "panel", "wool", 3, (3, 0.108, 0, 2.9, 0.445, 16), (3, 0.14, 0, 2.9, 0.445, 16))
    p.cloud("flange-minus-0p45", "panel", "coat", 4, (3, 0.108, -0.445, 3, 0.005, 16), (3, 0.15, -0.445, 3, 0.005, 16))
    p.cloud("flange-0p44", "panel", "coat", 4, (3, 0.108, 0.445, 3, 0.005, 16), (3, 0.15, 0.445, 3, 0.005, 16))
    p.branch("tube-minus-0p337", "panel", "pipe", 4, (0.08, 0.14, -0.337, 0.014), (5.92, 0.14, -0.337, 0.014))
    p.branch("tube-minus-0p112", "panel", "pipe", 4, (0.08, 0.14, -0.112, 0.014), (5.92, 0.14, -0.112, 0.014))
    p.branch("tube-0p113", "panel", "pipe", 4, (0.08, 0.14, 0.113, 0.014), (5.92, 0.14, 0.113, 0.014))
    p.branch("tube-0p338", "panel", "pipe", 4, (0.08, 0.14, 0.338, 0.014), (5.92, 0.14, 0.338, 0.014))
    p.cloud("hanger-0", "panel", "loop", 6, (0.25, 0.15, 0, 0.024, 0.473, 16), (0.25, 0.225, 0, 0.024, 0.473, 16))
    p.cloud("hanger-1", "panel", "loop", 6, (1.625, 0.15, 0, 0.024, 0.473, 16), (1.625, 0.225, 0, 0.024, 0.473, 16))
    p.cloud("hanger-2", "panel", "loop", 6, (3, 0.15, 0, 0.024, 0.473, 16), (3, 0.225, 0, 0.024, 0.473, 16))
    p.cloud("hanger-3", "panel", "loop", 6, (4.375, 0.15, 0, 0.024, 0.473, 16), (4.375, 0.225, 0, 0.024, 0.473, 16))
    p.cloud("hanger-4", "panel", "loop", 6, (5.75, 0.15, 0, 0.024, 0.473, 16), (5.75, 0.225, 0, 0.024, 0.473, 16))


def scale100(p):
    p.cloud("sleeper-0p6", "bearers", "wood", 1, (0.6, 0, 0, 0.05, 0.55, 16), (0.6, 0.1, 0, 0.05, 0.55, 16))
    p.cloud("sleeper-3", "bearers", "wood", 1, (3, 0, 0, 0.05, 0.55, 16), (3, 0.1, 0, 0.05, 0.55, 16))
    p.cloud("sleeper-5p4", "bearers", "wood", 1, (5.4, 0, 0, 0.05, 0.55, 16), (5.4, 0.1, 0, 0.05, 0.55, 16))
    p.cloud("plate", "panel", "coat", 2, (3, 0.1, 0, 3, 0.45, 16), (3, 0.108, 0, 3, 0.45, 16))
    p.cloud("wool", "panel", "wool", 3, (3, 0.108, 0, 2.9, 0.445, 16), (3, 0.14, 0, 2.9, 0.445, 16))
    p.cloud("flange-minus-0p45", "panel", "coat", 4, (3, 0.108, -0.445, 3, 0.005, 16), (3, 0.15, -0.445, 3, 0.005, 16))
    p.cloud("flange-0p44", "panel", "coat", 4, (3, 0.108, 0.445, 3, 0.005, 16), (3, 0.15, 0.445, 3, 0.005, 16))
    p.branch("tube-minus-0p337", "panel", "pipe", 4, (0.08, 0.14, -0.337, 0.014), (5.92, 0.14, -0.337, 0.014))
    p.branch("tube-minus-0p112", "panel", "pipe", 4, (0.08, 0.14, -0.112, 0.014), (5.92, 0.14, -0.112, 0.014))
    p.branch("tube-0p113", "panel", "pipe", 4, (0.08, 0.14, 0.113, 0.014), (5.92, 0.14, 0.113, 0.014))
    p.branch("tube-0p338", "panel", "pipe", 4, (0.08, 0.14, 0.338, 0.014), (5.92, 0.14, 0.338, 0.014))
    p.cloud("hanger-0", "panel", "loop", 6, (0.25, 0.15, 0, 0.024, 0.473, 16), (0.25, 0.225, 0, 0.024, 0.473, 16))
    p.cloud("hanger-1", "panel", "loop", 6, (2.08333, 0.15, 0, 0.024, 0.473, 16), (2.08333, 0.225, 0, 0.024, 0.473, 16))
    p.cloud("hanger-2", "panel", "loop", 6, (3.91667, 0.15, 0, 0.024, 0.473, 16), (3.91667, 0.225, 0, 0.024, 0.473, 16))
    p.cloud("hanger-3", "panel", "loop", 6, (5.75, 0.15, 0, 0.024, 0.473, 16), (5.75, 0.225, 0, 0.024, 0.473, 16))


def scale200(p):
    p.cloud("sleeper-0p6", "bearers", "wood", 1, (0.6, 0, 0, 0.05, 0.55, 16), (0.6, 0.1, 0, 0.05, 0.55, 16))
    p.cloud("sleeper-3", "bearers", "wood", 1, (3, 0, 0, 0.05, 0.55, 16), (3, 0.1, 0, 0.05, 0.55, 16))
    p.cloud("sleeper-5p4", "bearers", "wood", 1, (5.4, 0, 0, 0.05, 0.55, 16), (5.4, 0.1, 0, 0.05, 0.55, 16))
    p.cloud("plate", "panel", "coat", 2, (3, 0.1, 0, 3, 0.45, 16), (3, 0.108, 0, 3, 0.45, 16))
    p.cloud("wool", "panel", "wool", 3, (3, 0.108, 0, 2.9, 0.445, 16), (3, 0.14, 0, 2.9, 0.445, 16))
    p.cloud("flange-minus-0p45", "panel", "coat", 4, (3, 0.108, -0.445, 3, 0.005, 16), (3, 0.15, -0.445, 3, 0.005, 16))
    p.cloud("flange-0p44", "panel", "coat", 4, (3, 0.108, 0.445, 3, 0.005, 16), (3, 0.15, 0.445, 3, 0.005, 16))
    p.branch("tube-minus-0p337", "panel", "pipe", 4, (0.08, 0.14, -0.337, 0.014), (5.92, 0.14, -0.337, 0.014))
    p.branch("tube-minus-0p112", "panel", "pipe", 4, (0.08, 0.14, -0.112, 0.014), (5.92, 0.14, -0.112, 0.014))
    p.branch("tube-0p113", "panel", "pipe", 4, (0.08, 0.14, 0.113, 0.014), (5.92, 0.14, 0.113, 0.014))
    p.branch("tube-0p338", "panel", "pipe", 4, (0.08, 0.14, 0.338, 0.014), (5.92, 0.14, 0.338, 0.014))
    p.cloud("hanger-0", "panel", "loop", 6, (0.25, 0.15, 0, 0.024, 0.473, 16), (0.25, 0.225, 0, 0.024, 0.473, 16))
    p.cloud("hanger-1", "panel", "loop", 6, (3, 0.15, 0, 0.024, 0.473, 16), (3, 0.225, 0, 0.024, 0.473, 16))
    p.cloud("hanger-2", "panel", "loop", 6, (5.75, 0.15, 0, 0.024, 0.473, 16), (5.75, 0.225, 0, 0.024, 0.473, 16))


def scale500(p):
    p.cloud("sleeper-0p6", "bearers", "wood", 1, (0.6, 0, 0, 0.05, 0.55, 16), (0.6, 0.1, 0, 0.05, 0.55, 16))
    p.cloud("sleeper-3", "bearers", "wood", 1, (3, 0, 0, 0.05, 0.55, 16), (3, 0.1, 0, 0.05, 0.55, 16))
    p.cloud("sleeper-5p4", "bearers", "wood", 1, (5.4, 0, 0, 0.05, 0.55, 16), (5.4, 0.1, 0, 0.05, 0.55, 16))
    p.cloud("plate", "panel", "coat", 2, (3, 0.1, 0, 3, 0.45, 16), (3, 0.108, 0, 3, 0.45, 16))
    p.cloud("wool", "panel", "wool", 3, (3, 0.108, 0, 2.9, 0.445, 16), (3, 0.14, 0, 2.9, 0.445, 16))
    p.cloud("flange-minus-0p45", "panel", "coat", 4, (3, 0.108, -0.445, 3, 0.005, 16), (3, 0.15, -0.445, 3, 0.005, 16))
    p.cloud("flange-0p44", "panel", "coat", 4, (3, 0.108, 0.445, 3, 0.005, 16), (3, 0.15, 0.445, 3, 0.005, 16))
    p.branch("tube-minus-0p337", "panel", "pipe", 4, (0.08, 0.14, -0.337, 0.014), (5.92, 0.14, -0.337, 0.014))
    p.branch("tube-minus-0p112", "panel", "pipe", 4, (0.08, 0.14, -0.112, 0.014), (5.92, 0.14, -0.112, 0.014))
    p.branch("tube-0p113", "panel", "pipe", 4, (0.08, 0.14, 0.113, 0.014), (5.92, 0.14, 0.113, 0.014))
    p.branch("tube-0p338", "panel", "pipe", 4, (0.08, 0.14, 0.338, 0.014), (5.92, 0.14, 0.338, 0.014))
    p.cloud("hanger-0", "panel", "loop", 6, (0.25, 0.15, 0, 0.024, 0.473, 16), (0.25, 0.225, 0, 0.024, 0.473, 16))
    p.cloud("hanger-1", "panel", "loop", 6, (5.75, 0.15, 0, 0.024, 0.473, 16), (5.75, 0.225, 0, 0.024, 0.473, 16))


draw("🧱️components/used-radiant-ceiling-strip", "panel", PALETTE, [["Long radiant ceiling strip stored on bearers","Langes Deckenstrahlpaneel auf Lagerhölzern"],["Shallow turned edges around the pipe register","Flache Aufkantungen um das Rohrregister"]], [
    (50, scale50, [3,0,3,0.55,0.009], ["Crossbars and pipe returns","Querleisten und Rohrbögen"], ["Fine weld marks","Feine Schweißstellen"]),
    (100, scale100, [3,0,3,0.55,0.009], ["Long pipes in warm wool","Lange Rohre in heller Dämmung"], ["Fine weld marks","Feine Schweißstellen"]),
    (200, scale200, [3,0,3,0.55,0.009], ["Shallow steel trough","Flache Stahlwanne"], ["Fine weld marks","Feine Schweißstellen"]),
    (500, scale500, [3,0,3,0.55,0.009], ["Six metre panel on blocks","Sechs Meter langes Paneel auf Klötzen"], ["Fine weld marks","Feine Schweißstellen"]),
])
