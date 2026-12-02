"""🎨 A white boiler hangs above five brass connections"""
from garden import draw

PALETTE = {
    "case": ("painted-steel", "paper", .9),
    "panel": ("polycarbonate", "neutral-tint", .77),
    "glass": ("sight-glass", "shadow-blue", .78),
    "burn": ("burner-mesh", "ultramarine", .8),
    "pipe": ("brass", "yellow-ochre", .81),
    "flue": ("flue-pipe", "shadow-blue", .74),
}


def scale50(p):
    p.cloud("wall-case", "casing", "case", 4, (0, 0.05, 0, 0.209, 0.148, 12), (0, 0.079, 0, 0.22, 0.155, 14), (0, 0.748, 0, 0.22, 0.155, 14), (0, 0.77, 0, 0.211, 0.148, 12))
    p.cloud("connection-0", "connections", "pipe", 3, (-0.139, 0, 0, 0.013, 0.013), (-0.139, 0.026, 0, 0.015, 0.015), (-0.139, 0.054, 0, 0.012, 0.012))
    p.cloud("connection-1", "connections", "pipe", 3, (-0.07, 0, 0, 0.013, 0.013), (-0.07, 0.026, 0, 0.015, 0.015), (-0.07, 0.054, 0, 0.012, 0.012))
    p.cloud("connection-2", "connections", "pipe", 3, (-0.001, 0, 0, 0.013, 0.013), (-0.001, 0.026, 0, 0.015, 0.015), (-0.001, 0.054, 0, 0.012, 0.012))
    p.cloud("connection-3", "connections", "pipe", 3, (0.068, 0, 0, 0.013, 0.013), (0.068, 0.026, 0, 0.015, 0.015), (0.068, 0.054, 0, 0.012, 0.012))
    p.cloud("connection-4", "connections", "pipe", 3, (0.137, 0, 0, 0.013, 0.013), (0.137, 0.026, 0, 0.015, 0.015), (0.137, 0.054, 0, 0.012, 0.012))
    p.cloud("flue-collar", "collar", "flue", 4, (0, 0.763, 0, 0.08, 0.08), (0, 0.82, 0, 0.061, 0.061))
    p.cloud("panel", "casing", "panel", 5, (0, 0.071, -0.1585, 0.203, 0.0075, 16), (0, 0.202, -0.1585, 0.203, 0.0075, 16))
    p.cloud("display", "casing", "glass", 6, (-0.0815, 0.112, -0.167, 0.0475, 0.003, 16), (-0.0815, 0.166, -0.167, 0.0475, 0.003, 16))
    p.dab("mode-knob", "mode-knob", "case", 6, (0.047, 0.138, -0.165), (0.029, 0.029, 0.011))
    p.dab("sight-glass", "casing", "glass", 5, (0, 0.543, -0.155), (0.032, 0.034, 0.007))
    p.dab("flame-core", "flame", "burn", 6, (0, 0.541, -0.161), (0.013, 0.018, 0.003))
    p.branch("dial-index", "mode-knob", "panel", 7, (0.047, 0.14, -0.177, 0.002), (0.062, 0.153, -0.176, 0.002))


def scale100(p):
    p.cloud("wall-case", "casing", "case", 4, (0, 0.05, 0, 0.209, 0.148, 12), (0, 0.079, 0, 0.22, 0.155, 14), (0, 0.748, 0, 0.22, 0.155, 14), (0, 0.77, 0, 0.211, 0.148, 12))
    p.cloud("connection-0", "connections", "pipe", 3, (-0.139, 0, 0, 0.013, 0.013), (-0.139, 0.026, 0, 0.015, 0.015), (-0.139, 0.054, 0, 0.012, 0.012))
    p.cloud("connection-1", "connections", "pipe", 3, (-0.07, 0, 0, 0.013, 0.013), (-0.07, 0.026, 0, 0.015, 0.015), (-0.07, 0.054, 0, 0.012, 0.012))
    p.cloud("connection-2", "connections", "pipe", 3, (-0.001, 0, 0, 0.013, 0.013), (-0.001, 0.026, 0, 0.015, 0.015), (-0.001, 0.054, 0, 0.012, 0.012))
    p.cloud("connection-3", "connections", "pipe", 3, (0.068, 0, 0, 0.013, 0.013), (0.068, 0.026, 0, 0.015, 0.015), (0.068, 0.054, 0, 0.012, 0.012))
    p.cloud("connection-4", "connections", "pipe", 3, (0.137, 0, 0, 0.013, 0.013), (0.137, 0.026, 0, 0.015, 0.015), (0.137, 0.054, 0, 0.012, 0.012))
    p.cloud("flue-collar", "collar", "flue", 4, (0, 0.763, 0, 0.08, 0.08), (0, 0.82, 0, 0.061, 0.061))
    p.cloud("panel", "casing", "panel", 5, (0, 0.071, -0.1585, 0.203, 0.0075, 16), (0, 0.202, -0.1585, 0.203, 0.0075, 16))
    p.cloud("display", "casing", "glass", 6, (-0.0815, 0.112, -0.167, 0.0475, 0.003, 16), (-0.0815, 0.166, -0.167, 0.0475, 0.003, 16))
    p.dab("mode-knob", "mode-knob", "case", 6, (0.047, 0.138, -0.165), (0.029, 0.029, 0.011))
    p.dab("sight-glass", "casing", "glass", 5, (0, 0.543, -0.155), (0.032, 0.034, 0.007))
    p.dab("flame-core", "flame", "burn", 6, (0, 0.541, -0.161), (0.013, 0.018, 0.003))


def scale200(p):
    p.cloud("wall-case", "casing", "case", 4, (0, 0.05, 0, 0.209, 0.148, 12), (0, 0.079, 0, 0.22, 0.155, 14), (0, 0.748, 0, 0.22, 0.155, 14), (0, 0.77, 0, 0.211, 0.148, 12))
    p.cloud("connection-0", "connections", "pipe", 3, (-0.139, 0, 0, 0.013, 0.013), (-0.139, 0.026, 0, 0.015, 0.015), (-0.139, 0.054, 0, 0.012, 0.012))
    p.cloud("connection-1", "connections", "pipe", 3, (-0.07, 0, 0, 0.013, 0.013), (-0.07, 0.026, 0, 0.015, 0.015), (-0.07, 0.054, 0, 0.012, 0.012))
    p.cloud("connection-2", "connections", "pipe", 3, (-0.001, 0, 0, 0.013, 0.013), (-0.001, 0.026, 0, 0.015, 0.015), (-0.001, 0.054, 0, 0.012, 0.012))
    p.cloud("connection-3", "connections", "pipe", 3, (0.068, 0, 0, 0.013, 0.013), (0.068, 0.026, 0, 0.015, 0.015), (0.068, 0.054, 0, 0.012, 0.012))
    p.cloud("connection-4", "connections", "pipe", 3, (0.137, 0, 0, 0.013, 0.013), (0.137, 0.026, 0, 0.015, 0.015), (0.137, 0.054, 0, 0.012, 0.012))
    p.cloud("flue-collar", "collar", "flue", 4, (0, 0.763, 0, 0.08, 0.08), (0, 0.82, 0, 0.061, 0.061))
    p.cloud("panel", "casing", "panel", 5, (0, 0.071, -0.1585, 0.203, 0.0075, 16), (0, 0.202, -0.1585, 0.203, 0.0075, 16))
    p.cloud("display", "casing", "glass", 6, (-0.0815, 0.112, -0.167, 0.0475, 0.003, 16), (-0.0815, 0.166, -0.167, 0.0475, 0.003, 16))
    p.dab("mode-knob", "mode-knob", "case", 6, (0.047, 0.138, -0.165), (0.029, 0.029, 0.011))
    p.dab("sight-glass", "casing", "glass", 5, (0, 0.543, -0.155), (0.032, 0.034, 0.007))
    p.dab("flame-core", "flame", "burn", 6, (0, 0.541, -0.161), (0.013, 0.018, 0.003))


def scale500(p):
    p.cloud("wall-case", "casing", "case", 4, (0, 0.05, 0, 0.209, 0.148, 12), (0, 0.079, 0, 0.22, 0.155, 14), (0, 0.748, 0, 0.22, 0.155, 14), (0, 0.77, 0, 0.211, 0.148, 12))
    p.cloud("connection-0", "connections", "pipe", 3, (-0.139, 0, 0, 0.013, 0.013), (-0.139, 0.026, 0, 0.015, 0.015), (-0.139, 0.054, 0, 0.012, 0.012))
    p.cloud("connection-1", "connections", "pipe", 3, (-0.07, 0, 0, 0.013, 0.013), (-0.07, 0.026, 0, 0.015, 0.015), (-0.07, 0.054, 0, 0.012, 0.012))
    p.cloud("connection-2", "connections", "pipe", 3, (-0.001, 0, 0, 0.013, 0.013), (-0.001, 0.026, 0, 0.015, 0.015), (-0.001, 0.054, 0, 0.012, 0.012))
    p.cloud("connection-3", "connections", "pipe", 3, (0.068, 0, 0, 0.013, 0.013), (0.068, 0.026, 0, 0.015, 0.015), (0.068, 0.054, 0, 0.012, 0.012))
    p.cloud("connection-4", "connections", "pipe", 3, (0.137, 0, 0, 0.013, 0.013), (0.137, 0.026, 0, 0.015, 0.015), (0.137, 0.054, 0, 0.012, 0.012))
    p.cloud("flue-collar", "collar", "flue", 4, (0, 0.763, 0, 0.08, 0.08), (0, 0.82, 0, 0.061, 0.061))
    p.cloud("panel", "casing", "panel", 5, (0, 0.071, -0.1585, 0.203, 0.0075, 16), (0, 0.202, -0.1585, 0.203, 0.0075, 16))
    p.cloud("display", "casing", "glass", 6, (-0.0815, 0.112, -0.167, 0.0475, 0.003, 16), (-0.0815, 0.166, -0.167, 0.0475, 0.003, 16))
    p.dab("mode-knob", "mode-knob", "case", 6, (0.047, 0.138, -0.165), (0.029, 0.029, 0.011))
    p.dab("sight-glass", "casing", "glass", 5, (0, 0.543, -0.155), (0.032, 0.034, 0.007))
    p.dab("flame-core", "flame", "burn", 6, (0, 0.541, -0.161), (0.013, 0.018, 0.003))


draw("🔌️appliances/gas-boiler", "casing", PALETTE, [["A white boiler hangs above five brass connections","Ein weißes Heizgerät hängt über fünf Messinganschlüssen"],["A small sight glass sits above the dark control panel","Ein kleines Sichtglas liegt über dem dunklen Bedienfeld"]], [
    (50, scale50, [0,0,0.203,0.159,0.004], ["Five service tails punctuate the lower edge","Fünf Anschlussenden gliedern die Unterkante"], ["Fine fittings merge into the pipe ends","Feine Verschraubungen gehen in den Rohrenden auf"]),
    (100, scale100, [0,0,0.203,0.159,0.004], ["A concentric flue rises from the top","Ein konzentrischer Abgasstutzen ragt oben hinaus"], ["Fine fittings merge into the pipe ends","Feine Verschraubungen gehen in den Rohrenden auf"]),
    (200, scale200, [0,0,0.203,0.159,0.004], ["A small sight glass sits above the dark control panel","Ein kleines Sichtglas liegt über dem dunklen Bedienfeld"], ["Fine fittings merge into the pipe ends","Feine Verschraubungen gehen in den Rohrenden auf"]),
    (500, scale500, [0,0,0.203,0.159,0.004], ["A white boiler hangs above five brass connections","Ein weißes Heizgerät hängt über fünf Messinganschlüssen"], ["Fine fittings merge into the pipe ends","Feine Verschraubungen gehen in den Rohrenden auf"]),
])
