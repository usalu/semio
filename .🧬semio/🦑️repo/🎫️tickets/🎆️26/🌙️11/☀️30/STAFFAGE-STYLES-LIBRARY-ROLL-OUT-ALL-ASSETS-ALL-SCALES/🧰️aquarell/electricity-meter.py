"""🎨 A register and spinning silver disc sit behind one meter window"""
from garden import draw

PALETTE = {
    "case": ("abs-plastic", "paper", .88),
    "base": ("abs-plastic", "neutral-tint", .79),
    "glass": ("polycarbonate", "shadow-blue", .72),
    "disc": ("aluminium-disc", "ultramarine-pale", .81),
}


def scale50(p):
    p.cloud("rear-base", "body", "base", 2, (0, -0.106, 0.048, 0.066, 0.011, 16), (0, 0.106, 0.048, 0.066, 0.011, 16))
    p.cloud("rounded-cover", "body", "case", 3, (0, -0.077, -0.002, 0.063, 0.053, 9), (0, 0.088, -0.003, 0.065, 0.054, 10), (0, 0.104, 0, 0.059, 0.046, 8))
    p.cloud("terminal-panel", "body", "base", 4, (0, -0.105, -0.0485, 0.062, 0.0045, 16), (0, -0.061, -0.0485, 0.062, 0.0045, 16))
    p.cloud("window", "body", "glass", 5, (0, -0.026, -0.056, 0.047, 0.003, 16), (0, 0.073, -0.056, 0.047, 0.003, 16))
    p.cloud("register-face", "body", "base", 6, (0, 0.035, -0.0595, 0.029, 0.0005, 16), (0, 0.057, -0.0595, 0.029, 0.0005, 16))
    p.cloud("readout-0", "body", "case", 7, (-0.02083, 0.043, -0.05975, 0.002, 0.00025, 16), (-0.02083, 0.051, -0.05975, 0.002, 0.00025, 16))
    p.cloud("readout-1", "body", "case", 7, (-0.0125, 0.043, -0.05975, 0.002, 0.00025, 16), (-0.0125, 0.051, -0.05975, 0.002, 0.00025, 16))
    p.cloud("readout-2", "body", "case", 7, (-0.00417, 0.043, -0.05975, 0.002, 0.00025, 16), (-0.00417, 0.051, -0.05975, 0.002, 0.00025, 16))
    p.cloud("readout-3", "body", "case", 7, (0.00417, 0.043, -0.05975, 0.002, 0.00025, 16), (0.00417, 0.051, -0.05975, 0.002, 0.00025, 16))
    p.cloud("readout-4", "body", "case", 7, (0.0125, 0.043, -0.05975, 0.002, 0.00025, 16), (0.0125, 0.051, -0.05975, 0.002, 0.00025, 16))
    p.cloud("readout-5", "body", "case", 7, (0.02083, 0.043, -0.05975, 0.002, 0.00025, 16), (0.02083, 0.051, -0.05975, 0.002, 0.00025, 16))
    p.cloud("ferraris-disc", "disc", "disc", 7, (0, -0.013, -0.009, 0.041, 0.046), (0, -0.008, -0.009, 0.041, 0.046))


def scale100(p):
    p.cloud("rear-base", "body", "base", 2, (0, -0.106, 0.048, 0.066, 0.011, 16), (0, 0.106, 0.048, 0.066, 0.011, 16))
    p.cloud("rounded-cover", "body", "case", 3, (0, -0.077, -0.002, 0.063, 0.053, 9), (0, 0.088, -0.003, 0.065, 0.054, 10), (0, 0.104, 0, 0.059, 0.046, 8))
    p.cloud("terminal-panel", "body", "base", 4, (0, -0.105, -0.0485, 0.062, 0.0045, 16), (0, -0.061, -0.0485, 0.062, 0.0045, 16))
    p.cloud("window", "body", "glass", 5, (0, -0.026, -0.056, 0.047, 0.003, 16), (0, 0.073, -0.056, 0.047, 0.003, 16))
    p.cloud("register-face", "body", "base", 6, (0, 0.035, -0.0595, 0.029, 0.0005, 16), (0, 0.057, -0.0595, 0.029, 0.0005, 16))
    p.cloud("readout-0", "body", "case", 7, (-0.02, 0.043, -0.05975, 0.002, 0.00025, 16), (-0.02, 0.051, -0.05975, 0.002, 0.00025, 16))
    p.cloud("readout-1", "body", "case", 7, (-0.01, 0.043, -0.05975, 0.002, 0.00025, 16), (-0.01, 0.051, -0.05975, 0.002, 0.00025, 16))
    p.cloud("readout-2", "body", "case", 7, (0, 0.043, -0.05975, 0.002, 0.00025, 16), (0, 0.051, -0.05975, 0.002, 0.00025, 16))
    p.cloud("readout-3", "body", "case", 7, (0.01, 0.043, -0.05975, 0.002, 0.00025, 16), (0.01, 0.051, -0.05975, 0.002, 0.00025, 16))
    p.cloud("readout-4", "body", "case", 7, (0.02, 0.043, -0.05975, 0.002, 0.00025, 16), (0.02, 0.051, -0.05975, 0.002, 0.00025, 16))
    p.cloud("ferraris-disc", "disc", "disc", 7, (0, -0.013, -0.009, 0.041, 0.046), (0, -0.008, -0.009, 0.041, 0.046))


def scale200(p):
    p.cloud("rear-base", "body", "base", 2, (0, -0.106, 0.048, 0.066, 0.011, 16), (0, 0.106, 0.048, 0.066, 0.011, 16))
    p.cloud("rounded-cover", "body", "case", 3, (0, -0.077, -0.002, 0.063, 0.053, 9), (0, 0.088, -0.003, 0.065, 0.054, 10), (0, 0.104, 0, 0.059, 0.046, 8))
    p.cloud("terminal-panel", "body", "base", 4, (0, -0.105, -0.0485, 0.062, 0.0045, 16), (0, -0.061, -0.0485, 0.062, 0.0045, 16))
    p.cloud("window", "body", "glass", 5, (0, -0.026, -0.056, 0.047, 0.003, 16), (0, 0.073, -0.056, 0.047, 0.003, 16))
    p.cloud("register-face", "body", "base", 6, (0, 0.035, -0.0595, 0.029, 0.0005, 16), (0, 0.057, -0.0595, 0.029, 0.0005, 16))
    p.cloud("readout-0", "body", "case", 7, (-0.01875, 0.043, -0.05975, 0.002, 0.00025, 16), (-0.01875, 0.051, -0.05975, 0.002, 0.00025, 16))
    p.cloud("readout-1", "body", "case", 7, (-0.00625, 0.043, -0.05975, 0.002, 0.00025, 16), (-0.00625, 0.051, -0.05975, 0.002, 0.00025, 16))
    p.cloud("readout-2", "body", "case", 7, (0.00625, 0.043, -0.05975, 0.002, 0.00025, 16), (0.00625, 0.051, -0.05975, 0.002, 0.00025, 16))
    p.cloud("readout-3", "body", "case", 7, (0.01875, 0.043, -0.05975, 0.002, 0.00025, 16), (0.01875, 0.051, -0.05975, 0.002, 0.00025, 16))
    p.cloud("ferraris-disc", "disc", "disc", 7, (0, -0.013, -0.009, 0.041, 0.046), (0, -0.008, -0.009, 0.041, 0.046))


def scale500(p):
    p.cloud("rear-base", "body", "base", 2, (0, -0.106, 0.048, 0.066, 0.011, 16), (0, 0.106, 0.048, 0.066, 0.011, 16))
    p.cloud("rounded-cover", "body", "case", 3, (0, -0.077, -0.002, 0.063, 0.053, 9), (0, 0.088, -0.003, 0.065, 0.054, 10), (0, 0.104, 0, 0.059, 0.046, 8))
    p.cloud("terminal-panel", "body", "base", 4, (0, -0.105, -0.0485, 0.062, 0.0045, 16), (0, -0.061, -0.0485, 0.062, 0.0045, 16))
    p.cloud("window", "body", "glass", 5, (0, -0.026, -0.056, 0.047, 0.003, 16), (0, 0.073, -0.056, 0.047, 0.003, 16))
    p.cloud("register-face", "body", "base", 6, (0, 0.035, -0.0595, 0.029, 0.0005, 16), (0, 0.057, -0.0595, 0.029, 0.0005, 16))
    p.cloud("readout-0", "body", "case", 7, (-0.01667, 0.043, -0.05975, 0.002, 0.00025, 16), (-0.01667, 0.051, -0.05975, 0.002, 0.00025, 16))
    p.cloud("readout-1", "body", "case", 7, (0, 0.043, -0.05975, 0.002, 0.00025, 16), (0, 0.051, -0.05975, 0.002, 0.00025, 16))
    p.cloud("readout-2", "body", "case", 7, (0.01667, 0.043, -0.05975, 0.002, 0.00025, 16), (0.01667, 0.051, -0.05975, 0.002, 0.00025, 16))
    p.cloud("ferraris-disc", "disc", "disc", 7, (0, -0.013, -0.009, 0.041, 0.046), (0, -0.008, -0.009, 0.041, 0.046))


draw("🔌️appliances/electricity-meter", "body", PALETTE, [["A register and spinning silver disc sit behind one meter window","Zählwerk und silberne Drehscheibe liegen hinter einem Zählerfenster"],["A dark lower terminal panel anchors the pale housing","Eine dunkle Klemmenplatte schließt das helle Gehäuse unten ab"]], [
    (50, scale50, [0,0,0.061,0.055,0.001], ["Register cells line the window","Zählfelder reihen sich im Fenster"], ["Tiny printed numbers become pale dashes","Kleine Ziffern werden zu hellen Strichen"]),
    (100, scale100, [0,0,0.061,0.055,0.001], ["The disc edge runs under the register","Die Scheibenkante liegt unter dem Zählwerk"], ["Tiny printed numbers become pale dashes","Kleine Ziffern werden zu hellen Strichen"]),
    (200, scale200, [0,0,0.061,0.055,0.001], ["A dark lower terminal panel anchors the pale housing","Eine dunkle Klemmenplatte schließt das helle Gehäuse unten ab"], ["Tiny printed numbers become pale dashes","Kleine Ziffern werden zu hellen Strichen"]),
    (500, scale500, [0,0,0.061,0.055,0.001], ["A register and spinning silver disc sit behind one meter window","Zählwerk und silberne Drehscheibe liegen hinter einem Zählerfenster"], ["Tiny printed numbers become pale dashes","Kleine Ziffern werden zu hellen Strichen"]),
])
