"""🎨 A balcony slab projects from an insulated wall."""
from garden import draw

PALETTE = {
    "stone": ("concrete", "neutral-tint-pale", .8),
    "bolt": ("steel", "neutral-tint", .8),
    "wool": ("mineral-wool", "yellow-ochre-pale", .8),
    "coat": ("render", "paper", .8),
    "break": ("break-module", "burnt-sienna-pale", .8),
}


def scale50(p):
    p.cloud("concrete", "slab", "stone", 3, (0.75, 0, 0, 0.75, 0.5, 16), (0.75, 0.2, 0, 0.75, 0.5, 16))
    p.cloud("break", "slab", "break", 4, (-0.06, 0, 0, 0.06, 0.5, 16), (-0.06, 0.2, 0, 0.06, 0.5, 16))
    p.cloud("wall-core", "slab", "stone", 4, (-0.21, 0, 0, 0.09, 0.5, 16), (-0.21, 1.3, 0, 0.09, 0.5, 16))
    p.cloud("insulation", "slab", "wool", 5, (-0.07, 0.2, 0, 0.05, 0.5, 16), (-0.07, 1.3, 0, 0.05, 0.5, 16))
    p.cloud("render", "slab", "coat", 6, (-0.01, 0.2, 0, 0.01, 0.5, 16), (-0.01, 1.3, 0, 0.01, 0.5, 16))
    p.cloud("plate", "railing", "bolt", 5, (1.38, 0.19, 0, 0.077, 0.076, 16), (1.38, 0.207, 0, 0.077, 0.076, 16))
    p.branch("post", "railing", "bolt", 7, (1.38, 0.205, 0, 0.026), (1.38, 1.23, 0, 0.025))
    p.branch("handrail", "railing", "bolt", 8, (1.38, 1.25, -0.5, 0.03), (1.38, 1.25, 0.5, 0.03))
    p.cloud("chord26", "railing", "bolt", 6, (1.38, 0.258, 0, 0.015, 0.5, 16), (1.38, 0.27, 0, 0.015, 0.5, 16))
    p.cloud("chord113", "railing", "bolt", 6, (1.38, 1.128, 0, 0.015, 0.5, 16), (1.38, 1.14, 0, 0.015, 0.5, 16))
    p.branch("baluster52", "railing", "bolt", 6, (1.38, 0.267, -0.448, 0.007), (1.38, 1.132, -0.448, 0.007))
    p.branch("baluster163", "railing", "bolt", 6, (1.38, 0.267, -0.337, 0.007), (1.38, 1.132, -0.337, 0.007))
    p.branch("baluster275", "railing", "bolt", 6, (1.38, 0.267, -0.225, 0.007), (1.38, 1.132, -0.225, 0.007))
    p.branch("baluster380", "railing", "bolt", 6, (1.38, 0.267, -0.12, 0.007), (1.38, 1.132, -0.12, 0.007))
    p.branch("baluster620", "railing", "bolt", 6, (1.38, 0.267, 0.12, 0.007), (1.38, 1.132, 0.12, 0.007))
    p.branch("baluster725", "railing", "bolt", 6, (1.38, 0.267, 0.225, 0.007), (1.38, 1.132, 0.225, 0.007))
    p.branch("baluster837", "railing", "bolt", 6, (1.38, 0.267, 0.337, 0.007), (1.38, 1.132, 0.337, 0.007))
    p.branch("baluster948", "railing", "bolt", 6, (1.38, 0.267, 0.448, 0.007), (1.38, 1.132, 0.448, 0.007))
    p.dab("nut133r", "railing", "bolt", 7, (1.328, 0.211, -0.053), (0.011, 0.01, 0.011))
    p.dab("nut133l", "railing", "bolt", 7, (1.328, 0.211, 0.053), (0.011, 0.01, 0.011))
    p.dab("nut143r", "railing", "bolt", 7, (1.431, 0.211, -0.053), (0.011, 0.01, 0.011))
    p.dab("nut143l", "railing", "bolt", 7, (1.431, 0.211, 0.053), (0.011, 0.01, 0.011))


def scale100(p):
    p.cloud("concrete", "slab", "stone", 3, (0.75, 0, 0, 0.75, 0.5, 16), (0.75, 0.2, 0, 0.75, 0.5, 16))
    p.cloud("break", "slab", "break", 4, (-0.06, 0, 0, 0.06, 0.5, 16), (-0.06, 0.2, 0, 0.06, 0.5, 16))
    p.cloud("wall-core", "slab", "stone", 4, (-0.21, 0, 0, 0.09, 0.5, 16), (-0.21, 1.3, 0, 0.09, 0.5, 16))
    p.cloud("insulation", "slab", "wool", 5, (-0.07, 0.2, 0, 0.05, 0.5, 16), (-0.07, 1.3, 0, 0.05, 0.5, 16))
    p.cloud("render", "slab", "coat", 6, (-0.01, 0.2, 0, 0.01, 0.5, 16), (-0.01, 1.3, 0, 0.01, 0.5, 16))
    p.cloud("plate", "railing", "bolt", 5, (1.38, 0.19, 0, 0.077, 0.076, 16), (1.38, 0.207, 0, 0.077, 0.076, 16))
    p.branch("post", "railing", "bolt", 7, (1.38, 0.205, 0, 0.026), (1.38, 1.23, 0, 0.025))
    p.branch("handrail", "railing", "bolt", 8, (1.38, 1.25, -0.5, 0.03), (1.38, 1.25, 0.5, 0.03))
    p.cloud("chord26", "railing", "bolt", 6, (1.38, 0.258, 0, 0.015, 0.5, 16), (1.38, 0.27, 0, 0.015, 0.5, 16))
    p.cloud("chord113", "railing", "bolt", 6, (1.38, 1.128, 0, 0.015, 0.5, 16), (1.38, 1.14, 0, 0.015, 0.5, 16))
    p.branch("baluster60", "railing", "bolt", 6, (1.38, 0.267, -0.44, 0.007), (1.38, 1.132, -0.44, 0.007))
    p.branch("baluster220", "railing", "bolt", 6, (1.38, 0.267, -0.28, 0.007), (1.38, 1.132, -0.28, 0.007))
    p.branch("baluster380", "railing", "bolt", 6, (1.38, 0.267, -0.12, 0.007), (1.38, 1.132, -0.12, 0.007))
    p.branch("baluster620", "railing", "bolt", 6, (1.38, 0.267, 0.12, 0.007), (1.38, 1.132, 0.12, 0.007))
    p.branch("baluster780", "railing", "bolt", 6, (1.38, 0.267, 0.28, 0.007), (1.38, 1.132, 0.28, 0.007))
    p.branch("baluster940", "railing", "bolt", 6, (1.38, 0.267, 0.44, 0.007), (1.38, 1.132, 0.44, 0.007))


def scale200(p):
    p.cloud("concrete", "slab", "stone", 3, (0.75, 0, 0, 0.75, 0.5, 16), (0.75, 0.2, 0, 0.75, 0.5, 16))
    p.cloud("break", "slab", "break", 4, (-0.06, 0, 0, 0.06, 0.5, 16), (-0.06, 0.2, 0, 0.06, 0.5, 16))
    p.cloud("wall-core", "slab", "stone", 4, (-0.21, 0, 0, 0.09, 0.5, 16), (-0.21, 1.3, 0, 0.09, 0.5, 16))
    p.cloud("insulation", "slab", "wool", 5, (-0.07, 0.2, 0, 0.05, 0.5, 16), (-0.07, 1.3, 0, 0.05, 0.5, 16))
    p.cloud("render", "slab", "coat", 6, (-0.01, 0.2, 0, 0.01, 0.5, 16), (-0.01, 1.3, 0, 0.01, 0.5, 16))
    p.cloud("plate", "railing", "bolt", 5, (1.38, 0.19, 0, 0.077, 0.076, 16), (1.38, 0.207, 0, 0.077, 0.076, 16))
    p.branch("post", "railing", "bolt", 7, (1.38, 0.205, 0, 0.026), (1.38, 1.23, 0, 0.025))
    p.branch("handrail", "railing", "bolt", 8, (1.38, 1.25, -0.5, 0.03), (1.38, 1.25, 0.5, 0.03))
    p.cloud("chord26", "railing", "bolt", 6, (1.38, 0.258, 0, 0.015, 0.5, 16), (1.38, 0.27, 0, 0.015, 0.5, 16))
    p.cloud("chord113", "railing", "bolt", 6, (1.38, 1.128, 0, 0.015, 0.5, 16), (1.38, 1.14, 0, 0.015, 0.5, 16))
    p.branch("baluster70", "railing", "bolt", 6, (1.38, 0.267, -0.43, 0.007), (1.38, 1.132, -0.43, 0.007))
    p.branch("baluster280", "railing", "bolt", 6, (1.38, 0.267, -0.22, 0.007), (1.38, 1.132, -0.22, 0.007))
    p.branch("baluster720", "railing", "bolt", 6, (1.38, 0.267, 0.22, 0.007), (1.38, 1.132, 0.22, 0.007))
    p.branch("baluster930", "railing", "bolt", 6, (1.38, 0.267, 0.43, 0.007), (1.38, 1.132, 0.43, 0.007))


def scale500(p):
    p.cloud("concrete", "slab", "stone", 3, (0.75, 0, 0, 0.75, 0.5, 16), (0.75, 0.2, 0, 0.75, 0.5, 16))
    p.cloud("break", "slab", "break", 4, (-0.06, 0, 0, 0.06, 0.5, 16), (-0.06, 0.2, 0, 0.06, 0.5, 16))
    p.cloud("wall-core", "slab", "stone", 4, (-0.21, 0, 0, 0.09, 0.5, 16), (-0.21, 1.3, 0, 0.09, 0.5, 16))
    p.cloud("insulation", "slab", "wool", 5, (-0.07, 0.2, 0, 0.05, 0.5, 16), (-0.07, 1.3, 0, 0.05, 0.5, 16))
    p.cloud("render", "slab", "coat", 6, (-0.01, 0.2, 0, 0.01, 0.5, 16), (-0.01, 1.3, 0, 0.01, 0.5, 16))
    p.cloud("plate", "railing", "bolt", 5, (1.38, 0.19, 0, 0.077, 0.076, 16), (1.38, 0.207, 0, 0.077, 0.076, 16))
    p.branch("post", "railing", "bolt", 7, (1.38, 0.205, 0, 0.026), (1.38, 1.23, 0, 0.025))
    p.branch("handrail", "railing", "bolt", 8, (1.38, 1.25, -0.5, 0.03), (1.38, 1.25, 0.5, 0.03))
    p.cloud("chord26", "railing", "bolt", 6, (1.38, 0.258, 0, 0.015, 0.5, 16), (1.38, 0.27, 0, 0.015, 0.5, 16))
    p.cloud("chord113", "railing", "bolt", 6, (1.38, 1.128, 0, 0.015, 0.5, 16), (1.38, 1.14, 0, 0.015, 0.5, 16))
    p.branch("baluster110", "railing", "bolt", 6, (1.38, 0.267, -0.39, 0.007), (1.38, 1.132, -0.39, 0.007))
    p.branch("baluster890", "railing", "bolt", 6, (1.38, 0.267, 0.39, 0.007), (1.38, 1.132, 0.39, 0.007))


draw("🧱️components/cantilever-balcony", "slab", PALETTE, [["A balcony slab projects from an insulated wall","Eine Balkonplatte kragt aus der gedämmten Wand"],["A single post carries the front railing","Ein Pfosten trägt das stirnseitige Geländer"]], [
    (50, scale50, [0.58,0,0.91,0.5,0.006], ["Post plate and anchors","Fußplatte und Anker"], ["Threads merge into the foot plate","Gewinde gehen in der Fußplatte auf"]),
    (100, scale100, [0.58,0,0.91,0.5,0.006], ["Separate lower rail","Eigener Untergurt"], ["Threads merge into the foot plate","Gewinde gehen in der Fußplatte auf"]),
    (200, scale200, [0.58,0,0.91,0.5,0.006], ["Grouped vertical bars","Gruppierte Stäbe"], ["Threads merge into the foot plate","Gewinde gehen in der Fußplatte auf"]),
    (500, scale500, [0.58,0,0.91,0.5,0.006], ["Three upright strokes","Drei stehende Striche"], ["Threads merge into the foot plate","Gewinde gehen in der Fußplatte auf"]),
])
