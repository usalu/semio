"""🎨 A blue-black display tilts above a slim pedestal"""
from garden import draw

PALETTE = {
    "foot": ("stand-plastic", "neutral-tint", .77),
    "shell": ("housing-plastic", "sepia", .76),
    "bezel": ("bezel-plastic", "neutral-tint", .87),
    "screen": ("display-glass", "shadow-blue", .8),
}


def scale50(p):
    p.cloud("monitor-base", "base", "foot", 2, (0.009, 0.001, 0, 0.104, 0.142, 7), (0.009, 0.011, 0, 0.104, 0.143, 7), (0.004, 0.018, 0, 0.092, 0.127, 7))
    p.cloud("stand-neck", "neck", "foot", 3, (-0.043, 0.014, 0, 0.023, 0.039, 6), (-0.046, 0.172, 0, 0.018, 0.034, 6), (-0.058, 0.253, 0, 0.024, 0.044, 6))
    p.cloud("rear-bulge", "panel", "shell", 4, (-0.049, 0.139, 0, 0.025, 0.173, 6), (-0.061, 0.256, 0, 0.033, 0.185, 7), (-0.061, 0.356, 0, 0.025, 0.164, 7))
    p.cloud("tilted-bezel", "panel", "bezel", 5, (-0.021, 0.096, 0, 0.016, 0.27, 14), (-0.047, 0.41, 0, 0.016, 0.27, 14))
    p.cloud("panel-glass", "panel", "screen", 6, (-0.005, 0.112, 0, 0.002, 0.259, 16), (-0.03, 0.399, 0, 0.002, 0.259, 16))
    p.dab("power-key", "panel", "foot", 7, (-0.004, 0.104, 0.221), (0.002, 0.003, 0.006))


def scale100(p):
    p.cloud("monitor-base", "base", "foot", 2, (0.009, 0.001, 0, 0.104, 0.142, 7), (0.009, 0.011, 0, 0.104, 0.143, 7), (0.004, 0.018, 0, 0.092, 0.127, 7))
    p.cloud("stand-neck", "neck", "foot", 3, (-0.043, 0.014, 0, 0.023, 0.039, 6), (-0.046, 0.172, 0, 0.018, 0.034, 6), (-0.058, 0.253, 0, 0.024, 0.044, 6))
    p.cloud("rear-bulge", "panel", "shell", 4, (-0.049, 0.139, 0, 0.025, 0.173, 6), (-0.061, 0.256, 0, 0.033, 0.185, 7), (-0.061, 0.356, 0, 0.025, 0.164, 7))
    p.cloud("tilted-bezel", "panel", "bezel", 5, (-0.021, 0.096, 0, 0.016, 0.27, 14), (-0.047, 0.41, 0, 0.016, 0.27, 14))
    p.cloud("panel-glass", "panel", "screen", 6, (-0.005, 0.112, 0, 0.002, 0.259, 16), (-0.03, 0.399, 0, 0.002, 0.259, 16))


def scale200(p):
    p.cloud("monitor-base", "base", "foot", 2, (0.009, 0.001, 0, 0.104, 0.142, 7), (0.009, 0.011, 0, 0.104, 0.143, 7), (0.004, 0.018, 0, 0.092, 0.127, 7))
    p.cloud("stand-neck", "neck", "foot", 3, (-0.043, 0.014, 0, 0.023, 0.039, 6), (-0.046, 0.172, 0, 0.018, 0.034, 6), (-0.058, 0.253, 0, 0.024, 0.044, 6))
    p.cloud("rear-bulge", "panel", "shell", 4, (-0.049, 0.139, 0, 0.025, 0.173, 6), (-0.061, 0.256, 0, 0.033, 0.185, 7), (-0.061, 0.356, 0, 0.025, 0.164, 7))
    p.cloud("tilted-bezel", "panel", "bezel", 5, (-0.021, 0.096, 0, 0.016, 0.27, 14), (-0.047, 0.41, 0, 0.016, 0.27, 14))
    p.cloud("panel-glass", "panel", "screen", 6, (-0.005, 0.112, 0, 0.002, 0.259, 16), (-0.03, 0.399, 0, 0.002, 0.259, 16))


def scale500(p):
    p.cloud("monitor-base", "base", "foot", 2, (0.009, 0.001, 0, 0.104, 0.142, 7), (0.009, 0.011, 0, 0.104, 0.143, 7), (0.004, 0.018, 0, 0.092, 0.127, 7))
    p.cloud("stand-neck", "neck", "foot", 3, (-0.043, 0.014, 0, 0.023, 0.039, 6), (-0.046, 0.172, 0, 0.018, 0.034, 6), (-0.058, 0.253, 0, 0.024, 0.044, 6))
    p.cloud("rear-bulge", "panel", "shell", 4, (-0.049, 0.139, 0, 0.025, 0.173, 6), (-0.061, 0.256, 0, 0.033, 0.185, 7), (-0.061, 0.356, 0, 0.025, 0.164, 7))
    p.cloud("tilted-bezel", "panel", "bezel", 5, (-0.021, 0.096, 0, 0.016, 0.27, 14), (-0.047, 0.41, 0, 0.016, 0.27, 14))
    p.cloud("panel-glass", "panel", "screen", 6, (-0.005, 0.112, 0, 0.002, 0.259, 16), (-0.03, 0.399, 0, 0.002, 0.259, 16))


draw("🔌️appliances/desktop-monitor", "base", PALETTE, [["A blue-black display tilts above a slim pedestal","Ein blauschwarzer Bildschirm neigt sich über einem schmalen Fuß"],["A wide panel overhangs its shallow base","Ein breites Panel überragt die flache Basis"]], [
    (50, scale50, [0.009,0,0.095,0.16,0.002], ["A narrow bezel frames the glass","Ein schmaler Rahmen fasst das Glas"], ["Fine vents merge into the housing wash","Feine Schlitze gehen in der Gehäuselasur auf"]),
    (100, scale100, [0.009,0,0.095,0.16,0.002], ["The rear housing thickens at the pivot","Das rückwärtige Gehäuse verdickt sich am Gelenk"], ["Fine vents merge into the housing wash","Feine Schlitze gehen in der Gehäuselasur auf"]),
    (200, scale200, [0.009,0,0.095,0.16,0.002], ["A wide panel overhangs its shallow base","Ein breites Panel überragt die flache Basis"], ["Fine vents merge into the housing wash","Feine Schlitze gehen in der Gehäuselasur auf"]),
    (500, scale500, [0.009,0,0.095,0.16,0.002], ["A blue-black display tilts above a slim pedestal","Ein blauschwarzer Bildschirm neigt sich über einem schmalen Fuß"], ["Fine vents merge into the housing wash","Feine Schlitze gehen in der Gehäuselasur auf"]),
])
