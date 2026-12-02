"""🎨 A compact microwave has a dark window and two dials"""
from garden import draw

PALETTE = {
    "pad": ("corrugated-board", "yellow-ochre-pale", .8),
    "coat": ("painted-steel", "paper", .8),
    "door": ("abs-aged", "yellow-ochre-pale", .8),
    "glass": ("door-glass", "shadow-blue", .8),
    "plate": ("borosilicate", "shadow-blue", .8),
    "dial": ("abs-black", "neutral-tint", .8),
    "cord": ("pvc-cord", "sepia", .8),
}


def scale50(p):
    p.cloud("card", "pad", "pad", 1, (0.22, 0, 0.0075, 0.24, 0.1975, 16), (0.22, 0.008, 0.0075, 0.24, 0.1975, 16))
    p.cloud("feet", "housing", "dial", 2, (0.221, 0.008, 0.0145, 0.202, 0.1295, 16), (0.221, 0.019, 0.0145, 0.202, 0.1295, 16))
    p.cloud("floor", "base", "coat", 3, (0.22, 0.018, 0.015, 0.22, 0.15, 16), (0.22, 0.022, 0.015, 0.22, 0.15, 16))
    p.cloud("side-l", "side-l", "coat", 4, (0.002, 0.019, 0.015, 0.002, 0.15, 16), (0.002, 0.266, 0.015, 0.002, 0.15, 16))
    p.cloud("side-r", "side-r", "coat", 4, (0.438, 0.019, 0.015, 0.002, 0.15, 16), (0.438, 0.266, 0.015, 0.002, 0.15, 16))
    p.cloud("roof", "top", "coat", 6, (0.22, 0.263, 0.015, 0.22, 0.15, 16), (0.22, 0.266, 0.015, 0.22, 0.15, 16))
    p.cloud("back", "housing", "coat", 3, (0.22, 0.019, 0.163, 0.218, 0.002, 16), (0.22, 0.265, 0.163, 0.218, 0.002, 16))
    p.cloud("turntable", "turntable", "plate", 5, (0.168, 0.041, 0.013, 0.117, 0.12), (0.168, 0.062, 0.013, 0.12, 0.122))
    p.cloud("door-frame", "door", "door", 6, (0.1595, 0.019, -0.15, 0.1595, 0.018, 16), (0.1595, 0.265, -0.15, 0.1595, 0.018, 16))
    p.cloud("screen", "door", "glass", 7, (0.1585, 0.052, -0.1695, 0.1315, 0.0015, 16), (0.1585, 0.232, -0.1695, 0.1315, 0.0015, 16))
    p.cloud("fascia", "panel", "door", 6, (0.38, 0.019, -0.153, 0.06, 0.018, 16), (0.38, 0.266, -0.153, 0.06, 0.018, 16))
    p.dab("knob-power", "knob-power", "dial", 8, (0.38, 0.203, -0.177), (0.016, 0.016, 0.01))
    p.dab("knob-timer", "knob-timer", "dial", 8, (0.38, 0.128, -0.177), (0.019, 0.019, 0.01))
    p.branch("power-lead", "cord", "cord", 2, (0.395, 0.029, 0.165, 0.004), (0.36, 0.009, 0.189, 0.004))
    p.branch("rear-flex", "cord", "cord", 2, (0.36, 0.009, 0.189, 0.004), (0.069, 0.009, 0.193, 0.004))
    p.cloud("release", "panel", "door", 7, (0.3775, 0.037, -0.174, 0.0345, 0.004, 16), (0.3775, 0.062, -0.174, 0.0345, 0.004, 16))
    p.cloud("timer-index", "knob-timer", "coat", 9, (0.3785, 0.13, -0.185, 0.0025, 0.001, 16), (0.3785, 0.141, -0.185, 0.0025, 0.001, 16))
    p.cloud("price-label", "top", "pad", 7, (0.33, 0.266, 0.0375, 0.029, 0.0165, 16), (0.33, 0.267, 0.0375, 0.029, 0.0165, 16))


def scale100(p):
    p.cloud("card", "pad", "pad", 1, (0.22, 0, 0.0075, 0.24, 0.1975, 16), (0.22, 0.008, 0.0075, 0.24, 0.1975, 16))
    p.cloud("feet", "housing", "dial", 2, (0.221, 0.008, 0.0145, 0.202, 0.1295, 16), (0.221, 0.019, 0.0145, 0.202, 0.1295, 16))
    p.cloud("floor", "base", "coat", 3, (0.22, 0.018, 0.015, 0.22, 0.15, 16), (0.22, 0.022, 0.015, 0.22, 0.15, 16))
    p.cloud("side-l", "side-l", "coat", 4, (0.002, 0.019, 0.015, 0.002, 0.15, 16), (0.002, 0.266, 0.015, 0.002, 0.15, 16))
    p.cloud("side-r", "side-r", "coat", 4, (0.438, 0.019, 0.015, 0.002, 0.15, 16), (0.438, 0.266, 0.015, 0.002, 0.15, 16))
    p.cloud("roof", "top", "coat", 6, (0.22, 0.263, 0.015, 0.22, 0.15, 16), (0.22, 0.266, 0.015, 0.22, 0.15, 16))
    p.cloud("back", "housing", "coat", 3, (0.22, 0.019, 0.163, 0.218, 0.002, 16), (0.22, 0.265, 0.163, 0.218, 0.002, 16))
    p.cloud("turntable", "turntable", "plate", 5, (0.168, 0.041, 0.013, 0.117, 0.12), (0.168, 0.062, 0.013, 0.12, 0.122))
    p.cloud("door-frame", "door", "door", 6, (0.1595, 0.019, -0.15, 0.1595, 0.018, 16), (0.1595, 0.265, -0.15, 0.1595, 0.018, 16))
    p.cloud("screen", "door", "glass", 7, (0.1585, 0.052, -0.1695, 0.1315, 0.0015, 16), (0.1585, 0.232, -0.1695, 0.1315, 0.0015, 16))
    p.cloud("fascia", "panel", "door", 6, (0.38, 0.019, -0.153, 0.06, 0.018, 16), (0.38, 0.266, -0.153, 0.06, 0.018, 16))
    p.dab("knob-power", "knob-power", "dial", 8, (0.38, 0.203, -0.177), (0.016, 0.016, 0.01))
    p.dab("knob-timer", "knob-timer", "dial", 8, (0.38, 0.128, -0.177), (0.019, 0.019, 0.01))
    p.branch("power-lead", "cord", "cord", 2, (0.395, 0.029, 0.165, 0.004), (0.36, 0.009, 0.189, 0.004))
    p.branch("rear-flex", "cord", "cord", 2, (0.36, 0.009, 0.189, 0.004), (0.069, 0.009, 0.193, 0.004))
    p.cloud("release", "panel", "door", 7, (0.3775, 0.037, -0.174, 0.0345, 0.004, 16), (0.3775, 0.062, -0.174, 0.0345, 0.004, 16))
    p.cloud("timer-index", "knob-timer", "coat", 9, (0.3785, 0.13, -0.185, 0.0025, 0.001, 16), (0.3785, 0.141, -0.185, 0.0025, 0.001, 16))


def scale200(p):
    p.cloud("card", "pad", "pad", 1, (0.22, 0, 0.0075, 0.24, 0.1975, 16), (0.22, 0.008, 0.0075, 0.24, 0.1975, 16))
    p.cloud("feet", "housing", "dial", 2, (0.221, 0.008, 0.0145, 0.202, 0.1295, 16), (0.221, 0.019, 0.0145, 0.202, 0.1295, 16))
    p.cloud("floor", "base", "coat", 3, (0.22, 0.018, 0.015, 0.22, 0.15, 16), (0.22, 0.022, 0.015, 0.22, 0.15, 16))
    p.cloud("side-l", "side-l", "coat", 4, (0.002, 0.019, 0.015, 0.002, 0.15, 16), (0.002, 0.266, 0.015, 0.002, 0.15, 16))
    p.cloud("side-r", "side-r", "coat", 4, (0.438, 0.019, 0.015, 0.002, 0.15, 16), (0.438, 0.266, 0.015, 0.002, 0.15, 16))
    p.cloud("roof", "top", "coat", 6, (0.22, 0.263, 0.015, 0.22, 0.15, 16), (0.22, 0.266, 0.015, 0.22, 0.15, 16))
    p.cloud("back", "housing", "coat", 3, (0.22, 0.019, 0.163, 0.218, 0.002, 16), (0.22, 0.265, 0.163, 0.218, 0.002, 16))
    p.cloud("turntable", "turntable", "plate", 5, (0.168, 0.041, 0.013, 0.117, 0.12), (0.168, 0.062, 0.013, 0.12, 0.122))
    p.cloud("door-frame", "door", "door", 6, (0.1595, 0.019, -0.15, 0.1595, 0.018, 16), (0.1595, 0.265, -0.15, 0.1595, 0.018, 16))
    p.cloud("screen", "door", "glass", 7, (0.1585, 0.052, -0.1695, 0.1315, 0.0015, 16), (0.1585, 0.232, -0.1695, 0.1315, 0.0015, 16))
    p.cloud("fascia", "panel", "door", 6, (0.38, 0.019, -0.153, 0.06, 0.018, 16), (0.38, 0.266, -0.153, 0.06, 0.018, 16))
    p.dab("knob-power", "knob-power", "dial", 8, (0.38, 0.203, -0.177), (0.016, 0.016, 0.01))
    p.dab("knob-timer", "knob-timer", "dial", 8, (0.38, 0.128, -0.177), (0.019, 0.019, 0.01))
    p.branch("power-lead", "cord", "cord", 2, (0.395, 0.029, 0.165, 0.004), (0.36, 0.009, 0.189, 0.004))
    p.branch("rear-flex", "cord", "cord", 2, (0.36, 0.009, 0.189, 0.004), (0.069, 0.009, 0.193, 0.004))
    p.cloud("release", "panel", "door", 7, (0.3775, 0.037, -0.174, 0.0345, 0.004, 16), (0.3775, 0.062, -0.174, 0.0345, 0.004, 16))


def scale500(p):
    p.cloud("card", "pad", "pad", 1, (0.22, 0, 0.0075, 0.24, 0.1975, 16), (0.22, 0.008, 0.0075, 0.24, 0.1975, 16))
    p.cloud("feet", "housing", "dial", 2, (0.221, 0.008, 0.0145, 0.202, 0.1295, 16), (0.221, 0.019, 0.0145, 0.202, 0.1295, 16))
    p.cloud("floor", "base", "coat", 3, (0.22, 0.018, 0.015, 0.22, 0.15, 16), (0.22, 0.022, 0.015, 0.22, 0.15, 16))
    p.cloud("side-l", "side-l", "coat", 4, (0.002, 0.019, 0.015, 0.002, 0.15, 16), (0.002, 0.266, 0.015, 0.002, 0.15, 16))
    p.cloud("side-r", "side-r", "coat", 4, (0.438, 0.019, 0.015, 0.002, 0.15, 16), (0.438, 0.266, 0.015, 0.002, 0.15, 16))
    p.cloud("roof", "top", "coat", 6, (0.22, 0.263, 0.015, 0.22, 0.15, 16), (0.22, 0.266, 0.015, 0.22, 0.15, 16))
    p.cloud("back", "housing", "coat", 3, (0.22, 0.019, 0.163, 0.218, 0.002, 16), (0.22, 0.265, 0.163, 0.218, 0.002, 16))
    p.cloud("turntable", "turntable", "plate", 5, (0.168, 0.041, 0.013, 0.117, 0.12), (0.168, 0.062, 0.013, 0.12, 0.122))
    p.cloud("door-frame", "door", "door", 6, (0.1595, 0.019, -0.15, 0.1595, 0.018, 16), (0.1595, 0.265, -0.15, 0.1595, 0.018, 16))
    p.cloud("screen", "door", "glass", 7, (0.1585, 0.052, -0.1695, 0.1315, 0.0015, 16), (0.1585, 0.232, -0.1695, 0.1315, 0.0015, 16))
    p.cloud("fascia", "panel", "door", 6, (0.38, 0.019, -0.153, 0.06, 0.018, 16), (0.38, 0.266, -0.153, 0.06, 0.018, 16))
    p.dab("knob-power", "knob-power", "dial", 8, (0.38, 0.203, -0.177), (0.016, 0.016, 0.01))
    p.dab("knob-timer", "knob-timer", "dial", 8, (0.38, 0.128, -0.177), (0.019, 0.019, 0.01))
    p.branch("power-lead", "cord", "cord", 2, (0.395, 0.029, 0.165, 0.004), (0.36, 0.009, 0.189, 0.004))
    p.branch("rear-flex", "cord", "cord", 2, (0.36, 0.009, 0.189, 0.004), (0.069, 0.009, 0.193, 0.004))


draw("🔌️appliances/used-microwave-oven", "ground", PALETTE, [["A compact microwave has a dark window and two dials","Eine kompakte Mikrowelle hat ein dunkles Fenster und zwei Regler"],["The hinged door opens beside the fixed controls","Die angeschlagene Tür öffnet neben den festen Reglern"]], [
    (50, scale50, [0.22,0.006,0.242,0.2,0.002], ["Separate turntable and dials","Eigener Drehteller und Regler"], ["The window mesh merges into one glass wash","Das Fenstergitter geht in einer Glaslasur auf"]),
    (100, scale100, [0.22,0.006,0.242,0.2,0.002], ["Rear cord on the board","Hinteres Kabel auf der Pappe"], ["The window mesh merges into one glass wash","Das Fenstergitter geht in einer Glaslasur auf"]),
    (200, scale200, [0.22,0.006,0.242,0.2,0.002], ["Two stacked controls","Zwei übereinanderliegende Regler"], ["The window mesh merges into one glass wash","Das Fenstergitter geht in einer Glaslasur auf"]),
    (500, scale500, [0.22,0.006,0.242,0.2,0.002], ["Broad dark window","Breites dunkles Fenster"], ["The window mesh merges into one glass wash","Das Fenstergitter geht in einer Glaslasur auf"]),
])
