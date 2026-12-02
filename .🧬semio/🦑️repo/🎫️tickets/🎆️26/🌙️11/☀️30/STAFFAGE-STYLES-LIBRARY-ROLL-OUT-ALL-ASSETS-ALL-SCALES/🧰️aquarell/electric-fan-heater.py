"""🎨 A cream fan heater has a dark front grille"""
from garden import draw

PALETTE = {
    "body": ("abs-cream", "yellow-ochre-pale", .73),
    "grille": ("steel-mesh", "neutral-tint", .77),
    "dial": ("pp-dial", "sepia", .83),
    "fan": ("steel-zinc", "shadow-blue", .78),
    "coil": ("nichrome-coil", "burnt-sienna-pale", .84),
}


def scale50(p):
    p.cloud("heater-shell", "body", "body", 3, (0, 0, 0, 0.085, 0.097, 8), (0, 0.027, 0, 0.096, 0.112, 9), (-0.003, 0.231, 0, 0.094, 0.113, 9), (-0.004, 0.269, 0, 0.077, 0.101, 8))
    p.cloud("inlet-shadow", "body", "grille", 4, (0.086, 0.057, 0, 0.006, 0.096, 16), (0.086, 0.232, 0, 0.006, 0.096, 16))
    p.dab("fan-motor", "fan", "fan", 5, (0.092, 0.147, 0), (0.003, 0.056, 0.056))
    p.branch("warm-element", "body", "coil", 6, (0.093, 0.101, -0.071, 0.003), (0.093, 0.107, -0.039, 0.003), (0.093, 0.099, -0.005, 0.003), (0.093, 0.108, 0.031, 0.003), (0.093, 0.1, 0.07, 0.003))
    p.cloud("grille-slat-0", "body", "grille", 7, (0.0935, 0.066, 0, 0.0015, 0.092, 16), (0.0935, 0.069, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-1", "body", "grille", 7, (0.0935, 0.08356, 0, 0.0015, 0.092, 16), (0.0935, 0.08656, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-2", "body", "grille", 7, (0.0935, 0.10111, 0, 0.0015, 0.092, 16), (0.0935, 0.10411, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-3", "body", "grille", 7, (0.0935, 0.11867, 0, 0.0015, 0.092, 16), (0.0935, 0.12167, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-4", "body", "grille", 7, (0.0935, 0.13622, 0, 0.0015, 0.092, 16), (0.0935, 0.13922, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-5", "body", "grille", 7, (0.0935, 0.15378, 0, 0.0015, 0.092, 16), (0.0935, 0.15678, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-6", "body", "grille", 7, (0.0935, 0.17133, 0, 0.0015, 0.092, 16), (0.0935, 0.17433, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-7", "body", "grille", 7, (0.0935, 0.18889, 0, 0.0015, 0.092, 16), (0.0935, 0.19189, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-8", "body", "grille", 7, (0.0935, 0.20644, 0, 0.0015, 0.092, 16), (0.0935, 0.20944, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-9", "body", "grille", 7, (0.0935, 0.224, 0, 0.0015, 0.092, 16), (0.0935, 0.227, 0, 0.0015, 0.092, 16))
    p.branch("carry-handle", "body", "dial", 5, (0, 0.265, -0.061, 0.009), (0, 0.297, -0.053, 0.009), (0, 0.301, 0.051, 0.009), (0, 0.265, 0.061, 0.009))
    p.dab("selector", "knob", "dial", 6, (0, 0.185, -0.118), (0.023, 0.022, 0.008))


def scale100(p):
    p.cloud("heater-shell", "body", "body", 3, (0, 0, 0, 0.085, 0.097, 8), (0, 0.027, 0, 0.096, 0.112, 9), (-0.003, 0.231, 0, 0.094, 0.113, 9), (-0.004, 0.269, 0, 0.077, 0.101, 8))
    p.cloud("inlet-shadow", "body", "grille", 4, (0.086, 0.057, 0, 0.006, 0.096, 16), (0.086, 0.232, 0, 0.006, 0.096, 16))
    p.dab("fan-motor", "fan", "fan", 5, (0.092, 0.147, 0), (0.003, 0.056, 0.056))
    p.branch("warm-element", "body", "coil", 6, (0.093, 0.101, -0.071, 0.003), (0.093, 0.107, -0.039, 0.003), (0.093, 0.099, -0.005, 0.003), (0.093, 0.108, 0.031, 0.003), (0.093, 0.1, 0.07, 0.003))
    p.cloud("grille-slat-0", "body", "grille", 7, (0.0935, 0.066, 0, 0.0015, 0.092, 16), (0.0935, 0.069, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-1", "body", "grille", 7, (0.0935, 0.08857, 0, 0.0015, 0.092, 16), (0.0935, 0.09157, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-2", "body", "grille", 7, (0.0935, 0.11114, 0, 0.0015, 0.092, 16), (0.0935, 0.11414, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-3", "body", "grille", 7, (0.0935, 0.13371, 0, 0.0015, 0.092, 16), (0.0935, 0.13671, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-4", "body", "grille", 7, (0.0935, 0.15629, 0, 0.0015, 0.092, 16), (0.0935, 0.15929, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-5", "body", "grille", 7, (0.0935, 0.17886, 0, 0.0015, 0.092, 16), (0.0935, 0.18186, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-6", "body", "grille", 7, (0.0935, 0.20143, 0, 0.0015, 0.092, 16), (0.0935, 0.20443, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-7", "body", "grille", 7, (0.0935, 0.224, 0, 0.0015, 0.092, 16), (0.0935, 0.227, 0, 0.0015, 0.092, 16))
    p.branch("carry-handle", "body", "dial", 5, (0, 0.265, -0.061, 0.009), (0, 0.297, -0.053, 0.009), (0, 0.301, 0.051, 0.009), (0, 0.265, 0.061, 0.009))
    p.dab("selector", "knob", "dial", 6, (0, 0.185, -0.118), (0.023, 0.022, 0.008))


def scale200(p):
    p.cloud("heater-shell", "body", "body", 3, (0, 0, 0, 0.085, 0.097, 8), (0, 0.027, 0, 0.096, 0.112, 9), (-0.003, 0.231, 0, 0.094, 0.113, 9), (-0.004, 0.269, 0, 0.077, 0.101, 8))
    p.cloud("inlet-shadow", "body", "grille", 4, (0.086, 0.057, 0, 0.006, 0.096, 16), (0.086, 0.232, 0, 0.006, 0.096, 16))
    p.dab("fan-motor", "fan", "fan", 5, (0.092, 0.147, 0), (0.003, 0.056, 0.056))
    p.branch("warm-element", "body", "coil", 6, (0.093, 0.101, -0.071, 0.003), (0.093, 0.107, -0.039, 0.003), (0.093, 0.099, -0.005, 0.003), (0.093, 0.108, 0.031, 0.003), (0.093, 0.1, 0.07, 0.003))
    p.cloud("grille-slat-0", "body", "grille", 7, (0.0935, 0.066, 0, 0.0015, 0.092, 16), (0.0935, 0.069, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-1", "body", "grille", 7, (0.0935, 0.0976, 0, 0.0015, 0.092, 16), (0.0935, 0.1006, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-2", "body", "grille", 7, (0.0935, 0.1292, 0, 0.0015, 0.092, 16), (0.0935, 0.1322, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-3", "body", "grille", 7, (0.0935, 0.1608, 0, 0.0015, 0.092, 16), (0.0935, 0.1638, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-4", "body", "grille", 7, (0.0935, 0.1924, 0, 0.0015, 0.092, 16), (0.0935, 0.1954, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-5", "body", "grille", 7, (0.0935, 0.224, 0, 0.0015, 0.092, 16), (0.0935, 0.227, 0, 0.0015, 0.092, 16))
    p.branch("carry-handle", "body", "dial", 5, (0, 0.265, -0.061, 0.009), (0, 0.297, -0.053, 0.009), (0, 0.301, 0.051, 0.009), (0, 0.265, 0.061, 0.009))
    p.dab("selector", "knob", "dial", 6, (0, 0.185, -0.118), (0.023, 0.022, 0.008))


def scale500(p):
    p.cloud("heater-shell", "body", "body", 3, (0, 0, 0, 0.085, 0.097, 8), (0, 0.027, 0, 0.096, 0.112, 9), (-0.003, 0.231, 0, 0.094, 0.113, 9), (-0.004, 0.269, 0, 0.077, 0.101, 8))
    p.cloud("inlet-shadow", "body", "grille", 4, (0.086, 0.057, 0, 0.006, 0.096, 16), (0.086, 0.232, 0, 0.006, 0.096, 16))
    p.dab("fan-motor", "fan", "fan", 5, (0.092, 0.147, 0), (0.003, 0.056, 0.056))
    p.branch("warm-element", "body", "coil", 6, (0.093, 0.101, -0.071, 0.003), (0.093, 0.107, -0.039, 0.003), (0.093, 0.099, -0.005, 0.003), (0.093, 0.108, 0.031, 0.003), (0.093, 0.1, 0.07, 0.003))
    p.cloud("grille-slat-0", "body", "grille", 7, (0.0935, 0.066, 0, 0.0015, 0.092, 16), (0.0935, 0.069, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-1", "body", "grille", 7, (0.0935, 0.11867, 0, 0.0015, 0.092, 16), (0.0935, 0.12167, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-2", "body", "grille", 7, (0.0935, 0.17133, 0, 0.0015, 0.092, 16), (0.0935, 0.17433, 0, 0.0015, 0.092, 16))
    p.cloud("grille-slat-3", "body", "grille", 7, (0.0935, 0.224, 0, 0.0015, 0.092, 16), (0.0935, 0.227, 0, 0.0015, 0.092, 16))
    p.branch("carry-handle", "body", "dial", 5, (0, 0.265, -0.061, 0.009), (0, 0.297, -0.053, 0.009), (0, 0.301, 0.051, 0.009), (0, 0.265, 0.061, 0.009))
    p.dab("selector", "knob", "dial", 6, (0, 0.185, -0.118), (0.023, 0.022, 0.008))


draw("🔌️appliances/electric-fan-heater", "body", PALETTE, [["A cream fan heater has a dark front grille","Ein cremefarbener Heizlüfter trägt ein dunkles Frontgitter"],["A low side dial sits beneath the loop handle","Ein seitlicher Drehknopf sitzt unter dem Bügelgriff"]], [
    (50, scale50, [0,0,0.09,0.11,0.002], ["A warm coil shows behind the grille","Eine warme Wendel liegt hinter dem Gitter"], ["Fine mesh merges into grille bands","Feine Maschen verschmelzen zu Gitterbändern"]),
    (100, scale100, [0,0,0.09,0.11,0.002], ["A loop handle clears the top cover","Ein Bügelgriff steht über der Abdeckung"], ["Fine mesh merges into grille bands","Feine Maschen verschmelzen zu Gitterbändern"]),
    (200, scale200, [0,0,0.09,0.11,0.002], ["A low side dial sits beneath the loop handle","Ein seitlicher Drehknopf sitzt unter dem Bügelgriff"], ["Fine mesh merges into grille bands","Feine Maschen verschmelzen zu Gitterbändern"]),
    (500, scale500, [0,0,0.09,0.11,0.002], ["A cream fan heater has a dark front grille","Ein cremefarbener Heizlüfter trägt ein dunkles Frontgitter"], ["Fine mesh merges into grille bands","Feine Maschen verschmelzen zu Gitterbändern"]),
])
