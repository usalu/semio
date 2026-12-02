"""🎨 A deep charcoal CRT sits on a folded blanket"""
from garden import draw

PALETTE = {
    "felt": ("felt-blanket", "ultramarine-pale", .8),
    "black": ("hips-anthracite", "neutral-tint", .8),
    "foot": ("abs-stand", "sepia", .8),
    "tube": ("crt-panel-glass", "shadow-blue", .8),
    "cable": ("pvc-cable", "graphite", .8),
}


def scale50(p):
    p.cloud("moving-blanket", "blanket", "felt", 1, (-0.085, 0, 0, 0.365, 0.45, 16), (-0.085, 0.012, 0, 0.365, 0.45, 16))
    p.cloud("stand", "base", "foot", 2, (0, 0.012, 0, 0.168, 0.17, 6), (0, 0.029, 0, 0.16, 0.16, 5))
    p.cloud("turntable", "cabinet", "foot", 3, (0, 0.029, 0, 0.148, 0.148), (0, 0.047, 0, 0.148, 0.148))
    p.cloud("tube-housing", "cabinet", "black", 4, (-0.096, 0.046, 0, 0.18, 0.27, 12), (-0.148, 0.134, 0, 0.19, 0.32, 11), (-0.15, 0.42, 0, 0.19, 0.34, 11), (-0.1, 0.565, 0, 0.135, 0.29, 10))
    p.cloud("bezel", "cabinet", "black", 5, (0.0895, 0.046, 0, 0.0585, 0.35, 16), (0.0895, 0.576, 0, 0.0585, 0.35, 16))
    p.cloud("bowed-glass", "tube", "tube", 6, (0.148, 0.15, 0, 0.007, 0.252, 7), (0.149, 0.19, 0, 0.009, 0.277, 8), (0.15, 0.46, 0, 0.012, 0.279, 8), (0.147, 0.543, 0, 0.007, 0.252, 7))
    p.branch("lead-loop", "cabinet", "cable", 2.5, (-0.339, 0.297, 0, 0.006), (-0.357, 0.23, 0.077, 0.006), (-0.36, 0.143, 0, 0.006), (-0.355, 0.23, -0.074, 0.006), (-0.339, 0.297, 0, 0.006))
    p.cloud("control-bank", "cabinet", "foot", 6, (0.1495, 0.078, 0.183, 0.0015, 0.063, 16), (0.1495, 0.099, 0.183, 0.0015, 0.063, 16))
    p.dab("power", "cabinet", "tube", 7, (0.152, 0.089, 0.224), (0.002, 0.007, 0.007))


def scale100(p):
    p.cloud("moving-blanket", "blanket", "felt", 1, (-0.085, 0, 0, 0.365, 0.45, 16), (-0.085, 0.012, 0, 0.365, 0.45, 16))
    p.cloud("stand", "base", "foot", 2, (0, 0.012, 0, 0.168, 0.17, 6), (0, 0.029, 0, 0.16, 0.16, 5))
    p.cloud("turntable", "cabinet", "foot", 3, (0, 0.029, 0, 0.148, 0.148), (0, 0.047, 0, 0.148, 0.148))
    p.cloud("tube-housing", "cabinet", "black", 4, (-0.096, 0.046, 0, 0.18, 0.27, 12), (-0.148, 0.134, 0, 0.19, 0.32, 11), (-0.15, 0.42, 0, 0.19, 0.34, 11), (-0.1, 0.565, 0, 0.135, 0.29, 10))
    p.cloud("bezel", "cabinet", "black", 5, (0.0895, 0.046, 0, 0.0585, 0.35, 16), (0.0895, 0.576, 0, 0.0585, 0.35, 16))
    p.cloud("bowed-glass", "tube", "tube", 6, (0.148, 0.15, 0, 0.007, 0.252, 7), (0.149, 0.19, 0, 0.009, 0.277, 8), (0.15, 0.46, 0, 0.012, 0.279, 8), (0.147, 0.543, 0, 0.007, 0.252, 7))
    p.branch("lead-loop", "cabinet", "cable", 2.5, (-0.339, 0.297, 0, 0.006), (-0.357, 0.23, 0.077, 0.006), (-0.36, 0.143, 0, 0.006), (-0.355, 0.23, -0.074, 0.006), (-0.339, 0.297, 0, 0.006))
    p.cloud("control-bank", "cabinet", "foot", 6, (0.1495, 0.078, 0.183, 0.0015, 0.063, 16), (0.1495, 0.099, 0.183, 0.0015, 0.063, 16))


def scale200(p):
    p.cloud("moving-blanket", "blanket", "felt", 1, (-0.085, 0, 0, 0.365, 0.45, 16), (-0.085, 0.012, 0, 0.365, 0.45, 16))
    p.cloud("stand", "base", "foot", 2, (0, 0.012, 0, 0.168, 0.17, 6), (0, 0.029, 0, 0.16, 0.16, 5))
    p.cloud("turntable", "cabinet", "foot", 3, (0, 0.029, 0, 0.148, 0.148), (0, 0.047, 0, 0.148, 0.148))
    p.cloud("tube-housing", "cabinet", "black", 4, (-0.096, 0.046, 0, 0.18, 0.27, 12), (-0.148, 0.134, 0, 0.19, 0.32, 11), (-0.15, 0.42, 0, 0.19, 0.34, 11), (-0.1, 0.565, 0, 0.135, 0.29, 10))
    p.cloud("bezel", "cabinet", "black", 5, (0.0895, 0.046, 0, 0.0585, 0.35, 16), (0.0895, 0.576, 0, 0.0585, 0.35, 16))
    p.cloud("bowed-glass", "tube", "tube", 6, (0.148, 0.15, 0, 0.007, 0.252, 7), (0.149, 0.19, 0, 0.009, 0.277, 8), (0.15, 0.46, 0, 0.012, 0.279, 8), (0.147, 0.543, 0, 0.007, 0.252, 7))
    p.branch("lead-loop", "cabinet", "cable", 2.5, (-0.339, 0.297, 0, 0.006), (-0.357, 0.23, 0.077, 0.006), (-0.36, 0.143, 0, 0.006), (-0.355, 0.23, -0.074, 0.006), (-0.339, 0.297, 0, 0.006))


def scale500(p):
    p.cloud("moving-blanket", "blanket", "felt", 1, (-0.085, 0, 0, 0.365, 0.45, 16), (-0.085, 0.012, 0, 0.365, 0.45, 16))
    p.cloud("stand", "base", "foot", 2, (0, 0.012, 0, 0.168, 0.17, 6), (0, 0.029, 0, 0.16, 0.16, 5))
    p.cloud("turntable", "cabinet", "foot", 3, (0, 0.029, 0, 0.148, 0.148), (0, 0.047, 0, 0.148, 0.148))
    p.cloud("tube-housing", "cabinet", "black", 4, (-0.096, 0.046, 0, 0.18, 0.27, 12), (-0.148, 0.134, 0, 0.19, 0.32, 11), (-0.15, 0.42, 0, 0.19, 0.34, 11), (-0.1, 0.565, 0, 0.135, 0.29, 10))
    p.cloud("bezel", "cabinet", "black", 5, (0.0895, 0.046, 0, 0.0585, 0.35, 16), (0.0895, 0.576, 0, 0.0585, 0.35, 16))
    p.cloud("bowed-glass", "tube", "tube", 6, (0.148, 0.15, 0, 0.007, 0.252, 7), (0.149, 0.19, 0, 0.009, 0.277, 8), (0.15, 0.46, 0, 0.012, 0.279, 8), (0.147, 0.543, 0, 0.007, 0.252, 7))


draw("🔌️appliances/used-crt-television", "ground", PALETTE, [["A deep charcoal CRT sits on a folded blanket","Ein tiefer anthrazitfarbener Röhrenfernseher steht auf einer gefalteten Decke"],["The rear cone narrows behind a broad bowed screen","Der Rückkonus verjüngt sich hinter der gewölbten Bildröhre"]], [
    (50, scale50, [-0.085,0,0.365,0.45,0.002], ["Blanket and coiled lead","Decke und Kabelrolle"], ["Small buttons collapse into the lower bezel","Kleine Tasten gehen in der unteren Blende auf"]),
    (100, scale100, [-0.085,0,0.365,0.45,0.002], ["Turntable under the case","Drehteller unter dem Gehäuse"], ["Small buttons collapse into the lower bezel","Kleine Tasten gehen in der unteren Blende auf"]),
    (200, scale200, [-0.085,0,0.365,0.45,0.002], ["A separate screen wash","Eine eigene Bildschirmlasur"], ["Small buttons collapse into the lower bezel","Kleine Tasten gehen in der unteren Blende auf"]),
    (500, scale500, [-0.085,0,0.365,0.45,0.002], ["Dark wedge and glass face","Dunkler Keil und Glasscheibe"], ["Small buttons collapse into the lower bezel","Kleine Tasten gehen in der unteren Blende auf"]),
])
