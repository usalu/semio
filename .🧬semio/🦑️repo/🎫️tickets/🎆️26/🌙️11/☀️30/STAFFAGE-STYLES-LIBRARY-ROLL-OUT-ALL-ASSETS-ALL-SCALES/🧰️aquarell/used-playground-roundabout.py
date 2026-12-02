"""🎨 Four red handrails rise from a spinning steel disc"""
from garden import draw

PALETTE = {
    "steel": ("steel-galv-weathered", "shadow-blue", .78),
    "red": ("steel-powder-red", "alizarin-pale", .83),
    "pit": ("concrete", "neutral-tint", .63),
    "mat": ("epdm-surfacing", "yellow-ochre-pale", .69),
    "fresh": ("steel-galv-new", "paper", .82),
}


def scale50(p):
    p.cloud("bearing-foundation", "footing", "pit", 1, (0, -0.9, 0, 0.42, 0.42, 8), (0, -0.2, 0, 0.41, 0.41, 8))
    p.cloud("bearing-neck", "footing", "steel", 2, (0, -0.205, 0, 0.118, 0.118), (0, -0.085, 0, 0.108, 0.108), (0, -0.035, 0, 0.136, 0.136))
    p.cloud("rubber-surround", "ground", "mat", 2, (0, -0.083, 0, 1.398, 1.398), (0, -0.018, 0, 1.4, 1.4))
    p.cloud("spinning-platform", "platform", "steel", 4, (0, -0.048, 0, 0.873, 0.873), (0, -0.014, 0, 0.9, 0.9), (0, 0.008, 0, 0.893, 0.893))
    p.cloud("central-post", "column", "red", 6, (0, 0.005, 0, 0.094, 0.094), (0, 0.572, 0, 0.059, 0.059), (0, 0.696, 0, 0.085, 0.085), (0, 0.749, 0, 0.052, 0.052))
    p.branch("radial-rail-a", "rail-a", "red", 6, (0.78, 0.015, 0, 0.02), (0.78, 0.565, 0, 0.02), (0.75, 0.619, 0, 0.021), (0.668, 0.639, 0, 0.021), (0.06, 0.639, 0, 0.021))
    p.branch("bright-grip-a", "rail-a", "fresh", 7, (0.48, 0.639, 0, 0.022), (0.62, 0.639, 0, 0.022))
    p.branch("radial-rail-b", "rail-b", "red", 6, (0.00062, 0.015, 0.78, 0.02), (0.00062, 0.565, 0.78, 0.02), (0.0006, 0.619, 0.75, 0.021), (0.00053, 0.639, 0.668, 0.021), (0.00005, 0.639, 0.06, 0.021))
    p.branch("bright-grip-b", "rail-b", "fresh", 7, (0.00038, 0.639, 0.48, 0.022), (0.00049, 0.639, 0.62, 0.022))
    p.branch("radial-rail-c", "rail-c", "red", 6, (-0.78, 0.015, 0.00124, 0.02), (-0.78, 0.565, 0.00124, 0.02), (-0.75, 0.619, 0.00119, 0.021), (-0.668, 0.639, 0.00106, 0.021), (-0.06, 0.639, 0.0001, 0.021))
    p.branch("bright-grip-c", "rail-c", "fresh", 7, (-0.48, 0.639, 0.00076, 0.022), (-0.62, 0.639, 0.00099, 0.022))
    p.branch("radial-rail-d", "rail-d", "red", 6, (-0.00186, 0.015, -0.78, 0.02), (-0.00186, 0.565, -0.78, 0.02), (-0.00179, 0.619, -0.75, 0.021), (-0.0016, 0.639, -0.668, 0.021), (-0.00014, 0.639, -0.06, 0.021))
    p.branch("bright-grip-d", "rail-d", "fresh", 7, (-0.00115, 0.639, -0.48, 0.022), (-0.00148, 0.639, -0.62, 0.022))
    p.branch("deck-scuff-1", "platform", "fresh", 5, (0.44568, 0.012, 0.30491, 0.004), (0.47262, 0.012, 0.43154, 0.005))
    p.branch("deck-scuff-2", "platform", "fresh", 5, (-0.27262, 0.012, 0.46613, 0.004), (-0.39703, 0.012, 0.50196, 0.005))
    p.branch("deck-scuff-3", "platform", "fresh", 5, (-0.42712, 0.012, -0.3304, 0.004), (-0.44662, 0.012, -0.4584, 0.005))
    p.branch("deck-scuff-4", "platform", "fresh", 5, (0.29936, 0.012, -0.44942, 0.004), (0.42566, 0.012, -0.47793, 0.005))


def scale100(p):
    p.cloud("bearing-foundation", "footing", "pit", 1, (0, -0.9, 0, 0.42, 0.42, 8), (0, -0.2, 0, 0.41, 0.41, 8))
    p.cloud("bearing-neck", "footing", "steel", 2, (0, -0.205, 0, 0.118, 0.118), (0, -0.085, 0, 0.108, 0.108), (0, -0.035, 0, 0.136, 0.136))
    p.cloud("rubber-surround", "ground", "mat", 2, (0, -0.083, 0, 1.398, 1.398), (0, -0.018, 0, 1.4, 1.4))
    p.cloud("spinning-platform", "platform", "steel", 4, (0, -0.048, 0, 0.873, 0.873), (0, -0.014, 0, 0.9, 0.9), (0, 0.008, 0, 0.893, 0.893))
    p.cloud("central-post", "column", "red", 6, (0, 0.005, 0, 0.094, 0.094), (0, 0.572, 0, 0.059, 0.059), (0, 0.696, 0, 0.085, 0.085), (0, 0.749, 0, 0.052, 0.052))
    p.branch("radial-rail-a", "rail-a", "red", 6, (0.78, 0.015, 0, 0.02), (0.78, 0.565, 0, 0.02), (0.75, 0.619, 0, 0.021), (0.668, 0.639, 0, 0.021), (0.06, 0.639, 0, 0.021))
    p.branch("bright-grip-a", "rail-a", "fresh", 7, (0.48, 0.639, 0, 0.022), (0.62, 0.639, 0, 0.022))
    p.branch("radial-rail-b", "rail-b", "red", 6, (0.00062, 0.015, 0.78, 0.02), (0.00062, 0.565, 0.78, 0.02), (0.0006, 0.619, 0.75, 0.021), (0.00053, 0.639, 0.668, 0.021), (0.00005, 0.639, 0.06, 0.021))
    p.branch("bright-grip-b", "rail-b", "fresh", 7, (0.00038, 0.639, 0.48, 0.022), (0.00049, 0.639, 0.62, 0.022))
    p.branch("radial-rail-c", "rail-c", "red", 6, (-0.78, 0.015, 0.00124, 0.02), (-0.78, 0.565, 0.00124, 0.02), (-0.75, 0.619, 0.00119, 0.021), (-0.668, 0.639, 0.00106, 0.021), (-0.06, 0.639, 0.0001, 0.021))
    p.branch("bright-grip-c", "rail-c", "fresh", 7, (-0.48, 0.639, 0.00076, 0.022), (-0.62, 0.639, 0.00099, 0.022))
    p.branch("radial-rail-d", "rail-d", "red", 6, (-0.00186, 0.015, -0.78, 0.02), (-0.00186, 0.565, -0.78, 0.02), (-0.00179, 0.619, -0.75, 0.021), (-0.0016, 0.639, -0.668, 0.021), (-0.00014, 0.639, -0.06, 0.021))
    p.branch("bright-grip-d", "rail-d", "fresh", 7, (-0.00115, 0.639, -0.48, 0.022), (-0.00148, 0.639, -0.62, 0.022))


def scale200(p):
    p.cloud("bearing-foundation", "footing", "pit", 1, (0, -0.9, 0, 0.42, 0.42, 8), (0, -0.2, 0, 0.41, 0.41, 8))
    p.cloud("bearing-neck", "footing", "steel", 2, (0, -0.205, 0, 0.118, 0.118), (0, -0.085, 0, 0.108, 0.108), (0, -0.035, 0, 0.136, 0.136))
    p.cloud("rubber-surround", "ground", "mat", 2, (0, -0.083, 0, 1.398, 1.398), (0, -0.018, 0, 1.4, 1.4))
    p.cloud("spinning-platform", "platform", "steel", 4, (0, -0.048, 0, 0.873, 0.873), (0, -0.014, 0, 0.9, 0.9), (0, 0.008, 0, 0.893, 0.893))
    p.cloud("central-post", "column", "red", 6, (0, 0.005, 0, 0.094, 0.094), (0, 0.572, 0, 0.059, 0.059), (0, 0.696, 0, 0.085, 0.085), (0, 0.749, 0, 0.052, 0.052))
    p.branch("radial-rail-a", "rail-a", "red", 6, (0.78, 0.015, 0, 0.02), (0.78, 0.565, 0, 0.02), (0.75, 0.619, 0, 0.021), (0.668, 0.639, 0, 0.021), (0.06, 0.639, 0, 0.021))
    p.branch("radial-rail-b", "rail-b", "red", 6, (0.00062, 0.015, 0.78, 0.02), (0.00062, 0.565, 0.78, 0.02), (0.0006, 0.619, 0.75, 0.021), (0.00053, 0.639, 0.668, 0.021), (0.00005, 0.639, 0.06, 0.021))
    p.branch("radial-rail-c", "rail-c", "red", 6, (-0.78, 0.015, 0.00124, 0.02), (-0.78, 0.565, 0.00124, 0.02), (-0.75, 0.619, 0.00119, 0.021), (-0.668, 0.639, 0.00106, 0.021), (-0.06, 0.639, 0.0001, 0.021))
    p.branch("radial-rail-d", "rail-d", "red", 6, (-0.00186, 0.015, -0.78, 0.02), (-0.00186, 0.565, -0.78, 0.02), (-0.00179, 0.619, -0.75, 0.021), (-0.0016, 0.639, -0.668, 0.021), (-0.00014, 0.639, -0.06, 0.021))


def scale500(p):
    p.cloud("bearing-foundation", "footing", "pit", 1, (0, -0.9, 0, 0.42, 0.42, 8), (0, -0.2, 0, 0.41, 0.41, 8))
    p.cloud("bearing-neck", "footing", "steel", 2, (0, -0.205, 0, 0.118, 0.118), (0, -0.085, 0, 0.108, 0.108), (0, -0.035, 0, 0.136, 0.136))
    p.cloud("rubber-surround", "ground", "mat", 2, (0, -0.083, 0, 1.398, 1.398), (0, -0.018, 0, 1.4, 1.4))
    p.cloud("spinning-platform", "platform", "steel", 4, (0, -0.048, 0, 0.873, 0.873), (0, -0.014, 0, 0.9, 0.9), (0, 0.008, 0, 0.893, 0.893))
    p.cloud("central-post", "column", "red", 6, (0, 0.005, 0, 0.094, 0.094), (0, 0.572, 0, 0.059, 0.059), (0, 0.696, 0, 0.085, 0.085), (0, 0.749, 0, 0.052, 0.052))
    p.branch("radial-rail-a", "rail-a", "red", 6, (0.78, 0.015, 0, 0.02), (0.78, 0.565, 0, 0.02), (0.75, 0.619, 0, 0.021), (0.668, 0.639, 0, 0.021), (0.06, 0.639, 0, 0.021))
    p.branch("radial-rail-b", "rail-b", "red", 6, (0.00062, 0.015, 0.78, 0.02), (0.00062, 0.565, 0.78, 0.02), (0.0006, 0.619, 0.75, 0.021), (0.00053, 0.639, 0.668, 0.021), (0.00005, 0.639, 0.06, 0.021))
    p.branch("radial-rail-c", "rail-c", "red", 6, (-0.78, 0.015, 0.00124, 0.02), (-0.78, 0.565, 0.00124, 0.02), (-0.75, 0.619, 0.00119, 0.021), (-0.668, 0.639, 0.00106, 0.021), (-0.06, 0.639, 0.0001, 0.021))
    p.branch("radial-rail-d", "rail-d", "red", 6, (-0.00186, 0.015, -0.78, 0.02), (-0.00186, 0.565, -0.78, 0.02), (-0.00179, 0.619, -0.75, 0.021), (-0.0016, 0.639, -0.668, 0.021), (-0.00014, 0.639, -0.06, 0.021))


draw("🪑️objects/used-playground-roundabout", "ground", PALETTE, [["Four red handrails rise from a spinning steel disc","Vier rote Haltebügel steigen aus einer drehenden Stahlscheibe"],["The deck is flush with the rubber surround","Das Deck liegt bündig mit dem Gummibelag"]], [
    (50, scale50, [0,0,1.31,1.31,0.008], ["Bright worn patches catch the light","Helle Abriebstellen fangen Licht"], ["Tread marks blend into blue-grey steel","Riffel gehen in blaugrauen Stahl über"]),
    (100, scale100, [0,0,1.31,1.31,0.008], ["The red rails bend toward the hub","Die roten Bügel biegen zur Nabe"], ["Tread marks blend into blue-grey steel","Riffel gehen in blaugrauen Stahl über"]),
    (200, scale200, [0,0,1.31,1.31,0.008], ["The deck is flush with the rubber surround","Das Deck liegt bündig mit dem Gummibelag"], ["Tread marks blend into blue-grey steel","Riffel gehen in blaugrauen Stahl über"]),
    (500, scale500, [0,0,1.31,1.31,0.008], ["Four red handrails rise from a spinning steel disc","Vier rote Haltebügel steigen aus einer drehenden Stahlscheibe"], ["Tread marks blend into blue-grey steel","Riffel gehen in blaugrauen Stahl über"]),
])
