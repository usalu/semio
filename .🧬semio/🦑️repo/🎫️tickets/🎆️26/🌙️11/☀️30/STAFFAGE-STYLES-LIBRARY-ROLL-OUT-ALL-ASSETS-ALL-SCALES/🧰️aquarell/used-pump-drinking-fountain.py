"""🎨 A long pump lever reaches behind a granite trough"""
from garden import draw

PALETTE = {
    "iron": ("cast-iron-painted", "sap-green", .79),
    "rust": ("cast-iron-rusted", "burnt-sienna-pale", .83),
    "stone": ("granite-weathered", "neutral-tint", .69),
    "water": ("water", "ultramarine-pale", .62),
    "slab": ("concrete-weathered", "shadow-blue", .63),
}


def scale50(p):
    p.cloud("bedding-slab", "footing", "slab", 1, (0.435, -0.25, 0, 0.665, 0.36, 16), (0.435, 0.004, 0, 0.665, 0.36, 16))
    p.cloud("fluted-cast-column", "column", "iron", 3, (0, 0.002, 0, 0.142, 0.144), (0, 0.068, 0, 0.147, 0.147), (0, 0.123, 0, 0.091, 0.092), (0, 0.594, 0, 0.075, 0.075), (0, 0.668, 0, 0.11, 0.11))
    p.cloud("pump-head", "head", "iron", 5, (0, 0.65, 0, 0.101, 0.102), (0, 1.032, 0, 0.091, 0.094), (0, 1.15, 0, 0.119, 0.114), (0, 1.208, 0, 0.076, 0.076))
    p.branch("hooked-spout", "head", "iron", 6, (0.068, 0.975, 0, 0.055), (0.245, 0.967, 0, 0.047), (0.302, 0.918, 0, 0.041), (0.3, 0.848, 0, 0.039))
    p.branch("arched-lever", "lever", "iron", 6, (-0.083, 1.095, 0, 0.027), (-0.194, 1.207, 0, 0.026), (-0.292, 1.252, 0, 0.024), (-0.503, 1.155, 0, 0.022), (-0.683, 0.965, 0, 0.023))
    p.dab("lever-handle", "lever", "rust", 7, (-0.677, 0.958, 0), (0.041, 0.051, 0.035))
    p.cloud("granite-trough", "trough", "stone", 4, (0.642, 0.003, 0, 0.431, 0.234, 8), (0.632, 0.15, 0, 0.452, 0.264, 8), (0.633, 0.203, 0, 0.452, 0.264, 8))
    p.cloud("clear-basin", "water", "water", 5, (0.637, 0.202, 0, 0.379, 0.198, 7), (0.637, 0.205, 0, 0.378, 0.199, 7))
    p.cloud("corroded-foot", "column", "rust", 5, (0, 0.057, 0, 0.146, 0.146), (0, 0.083, 0, 0.127, 0.126))
    p.branch("flute-1", "column", "rust", 4, (0.061, 0.144, -0.045, 0.005), (0.056, 0.58, -0.045, 0.005))
    p.branch("flute-2", "column", "rust", 4, (0.061, 0.144, 0.045, 0.005), (0.056, 0.58, 0.045, 0.005))


def scale100(p):
    p.cloud("bedding-slab", "footing", "slab", 1, (0.435, -0.25, 0, 0.665, 0.36, 16), (0.435, 0.004, 0, 0.665, 0.36, 16))
    p.cloud("fluted-cast-column", "column", "iron", 3, (0, 0.002, 0, 0.142, 0.144), (0, 0.068, 0, 0.147, 0.147), (0, 0.123, 0, 0.091, 0.092), (0, 0.594, 0, 0.075, 0.075), (0, 0.668, 0, 0.11, 0.11))
    p.cloud("pump-head", "head", "iron", 5, (0, 0.65, 0, 0.101, 0.102), (0, 1.032, 0, 0.091, 0.094), (0, 1.15, 0, 0.119, 0.114), (0, 1.208, 0, 0.076, 0.076))
    p.branch("hooked-spout", "head", "iron", 6, (0.068, 0.975, 0, 0.055), (0.245, 0.967, 0, 0.047), (0.302, 0.918, 0, 0.041), (0.3, 0.848, 0, 0.039))
    p.branch("arched-lever", "lever", "iron", 6, (-0.083, 1.095, 0, 0.027), (-0.194, 1.207, 0, 0.026), (-0.292, 1.252, 0, 0.024), (-0.503, 1.155, 0, 0.022), (-0.683, 0.965, 0, 0.023))
    p.dab("lever-handle", "lever", "rust", 7, (-0.677, 0.958, 0), (0.041, 0.051, 0.035))
    p.cloud("granite-trough", "trough", "stone", 4, (0.642, 0.003, 0, 0.431, 0.234, 8), (0.632, 0.15, 0, 0.452, 0.264, 8), (0.633, 0.203, 0, 0.452, 0.264, 8))
    p.cloud("clear-basin", "water", "water", 5, (0.637, 0.202, 0, 0.379, 0.198, 7), (0.637, 0.205, 0, 0.378, 0.199, 7))
    p.cloud("corroded-foot", "column", "rust", 5, (0, 0.057, 0, 0.146, 0.146), (0, 0.083, 0, 0.127, 0.126))


def scale200(p):
    p.cloud("bedding-slab", "footing", "slab", 1, (0.435, -0.25, 0, 0.665, 0.36, 16), (0.435, 0.004, 0, 0.665, 0.36, 16))
    p.cloud("fluted-cast-column", "column", "iron", 3, (0, 0.002, 0, 0.142, 0.144), (0, 0.068, 0, 0.147, 0.147), (0, 0.123, 0, 0.091, 0.092), (0, 0.594, 0, 0.075, 0.075), (0, 0.668, 0, 0.11, 0.11))
    p.cloud("pump-head", "head", "iron", 5, (0, 0.65, 0, 0.101, 0.102), (0, 1.032, 0, 0.091, 0.094), (0, 1.15, 0, 0.119, 0.114), (0, 1.208, 0, 0.076, 0.076))
    p.branch("hooked-spout", "head", "iron", 6, (0.068, 0.975, 0, 0.055), (0.245, 0.967, 0, 0.047), (0.302, 0.918, 0, 0.041), (0.3, 0.848, 0, 0.039))
    p.branch("arched-lever", "lever", "iron", 6, (-0.083, 1.095, 0, 0.027), (-0.194, 1.207, 0, 0.026), (-0.292, 1.252, 0, 0.024), (-0.503, 1.155, 0, 0.022), (-0.683, 0.965, 0, 0.023))
    p.dab("lever-handle", "lever", "rust", 7, (-0.677, 0.958, 0), (0.041, 0.051, 0.035))
    p.cloud("granite-trough", "trough", "stone", 4, (0.642, 0.003, 0, 0.431, 0.234, 8), (0.632, 0.15, 0, 0.452, 0.264, 8), (0.633, 0.203, 0, 0.452, 0.264, 8))
    p.cloud("clear-basin", "water", "water", 5, (0.637, 0.202, 0, 0.379, 0.198, 7), (0.637, 0.205, 0, 0.378, 0.199, 7))


def scale500(p):
    p.cloud("bedding-slab", "footing", "slab", 1, (0.435, -0.25, 0, 0.665, 0.36, 16), (0.435, 0.004, 0, 0.665, 0.36, 16))
    p.cloud("fluted-cast-column", "column", "iron", 3, (0, 0.002, 0, 0.142, 0.144), (0, 0.068, 0, 0.147, 0.147), (0, 0.123, 0, 0.091, 0.092), (0, 0.594, 0, 0.075, 0.075), (0, 0.668, 0, 0.11, 0.11))
    p.cloud("pump-head", "head", "iron", 5, (0, 0.65, 0, 0.101, 0.102), (0, 1.032, 0, 0.091, 0.094), (0, 1.15, 0, 0.119, 0.114), (0, 1.208, 0, 0.076, 0.076))
    p.branch("hooked-spout", "head", "iron", 6, (0.068, 0.975, 0, 0.055), (0.245, 0.967, 0, 0.047), (0.302, 0.918, 0, 0.041), (0.3, 0.848, 0, 0.039))
    p.branch("arched-lever", "lever", "iron", 6, (-0.083, 1.095, 0, 0.027), (-0.194, 1.207, 0, 0.026), (-0.292, 1.252, 0, 0.024), (-0.503, 1.155, 0, 0.022), (-0.683, 0.965, 0, 0.023))
    p.dab("lever-handle", "lever", "rust", 7, (-0.677, 0.958, 0), (0.041, 0.051, 0.035))
    p.cloud("granite-trough", "trough", "stone", 4, (0.642, 0.003, 0, 0.431, 0.234, 8), (0.632, 0.15, 0, 0.452, 0.264, 8), (0.633, 0.203, 0, 0.452, 0.264, 8))
    p.cloud("clear-basin", "water", "water", 5, (0.637, 0.202, 0, 0.379, 0.198, 7), (0.637, 0.205, 0, 0.378, 0.199, 7))


draw("🪑️objects/used-pump-drinking-fountain", "footing", PALETTE, [["A long pump lever reaches behind a granite trough","Ein langer Pumpenschwengel ragt hinter einen Granittrog"],["The spout points into a shallow stone basin","Der Auslauf weist in ein flaches Steinbecken"]], [
    (50, scale50, [0.35,0,0.7,0.32,0.007], ["A rust collar rings the pump foot","Ein Rostkragen ringt um den Pumpenfuß"], ["Small pits dissolve in the granite wash","Kleine Poren verschwinden in der Granitlasur"]),
    (100, scale100, [0.35,0,0.7,0.32,0.007], ["Pale water fills the stone trough","Helles Wasser füllt den Steintrog"], ["Small pits dissolve in the granite wash","Kleine Poren verschwinden in der Granitlasur"]),
    (200, scale200, [0.35,0,0.7,0.32,0.007], ["The spout points into a shallow stone basin","Der Auslauf weist in ein flaches Steinbecken"], ["Small pits dissolve in the granite wash","Kleine Poren verschwinden in der Granitlasur"]),
    (500, scale500, [0.35,0,0.7,0.32,0.007], ["A long pump lever reaches behind a granite trough","Ein langer Pumpenschwengel ragt hinter einen Granittrog"], ["Small pits dissolve in the granite wash","Kleine Poren verschwinden in der Granitlasur"]),
])
