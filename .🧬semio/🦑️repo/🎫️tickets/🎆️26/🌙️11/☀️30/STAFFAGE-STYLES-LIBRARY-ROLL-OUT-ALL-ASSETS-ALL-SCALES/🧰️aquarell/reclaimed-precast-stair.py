"""🎨 Laid flat terrazzo stair flight."""
from garden import draw

PALETTE = {
    "core": ("reinforced-concrete", "neutral-tint-pale", .8),
    "tread": ("terrazzo", "paper", .8),
    "wear": ("terrazzo", "yellow-ochre-pale", .8),
    "bear": ("softwood", "yellow-ochre", .8),
}


def scale50(p):
    p.cloud("concrete-waist", "flight", "core", 3, (1.441, 0.12, 0, 1.648, 0.55, 16), (1.441, 0.258, 0, 1.648, 0.55, 16))
    p.cloud("tread-0", "flight", "wear", 5, (-0.01, 0.253, 0, 0.13, 0.55, 16), (0.0576, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-1", "flight", "tread", 5, (0.32, 0.253, 0, 0.13, 0.55, 16), (0.3876, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-2", "flight", "tread", 5, (0.65, 0.253, 0, 0.13, 0.55, 16), (0.7176, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-3", "flight", "tread", 5, (0.98, 0.253, 0, 0.13, 0.55, 16), (1.0476, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-4", "flight", "wear", 5, (1.31, 0.253, 0, 0.13, 0.55, 16), (1.3776, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-5", "flight", "tread", 5, (1.64, 0.253, 0, 0.13, 0.55, 16), (1.7076, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-6", "flight", "tread", 5, (1.97, 0.253, 0, 0.13, 0.55, 16), (2.0376, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-7", "flight", "tread", 5, (2.3, 0.253, 0, 0.13, 0.55, 16), (2.3676, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-8", "flight", "wear", 5, (2.63, 0.253, 0, 0.13, 0.55, 16), (2.6976, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-9", "flight", "tread", 5, (2.94, 0.253, 0, 0.11, 0.55, 16), (2.9972, 0.423, 0, 0.0462, 0.55, 16))
    p.cloud("bearer-lower", "bearer-lower", "bear", 1, (0.219, 0, 0, 0.06, 0.7, 16), (0.219, 0.12, 0, 0.06, 0.7, 16))
    p.cloud("bearer-upper", "bearer-upper", "bear", 1, (2.477, 0, 0, 0.06, 0.7, 16), (2.477, 0.12, 0, 0.06, 0.7, 16))


def scale100(p):
    p.cloud("concrete-waist", "flight", "core", 3, (1.441, 0.12, 0, 1.648, 0.55, 16), (1.441, 0.258, 0, 1.648, 0.55, 16))
    p.cloud("tread-0", "flight", "wear", 5, (-0.01, 0.253, 0, 0.13, 0.55, 16), (0.0576, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-1", "flight", "tread", 5, (0.32, 0.253, 0, 0.13, 0.55, 16), (0.3876, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-2", "flight", "tread", 5, (0.65, 0.253, 0, 0.13, 0.55, 16), (0.7176, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-3", "flight", "wear", 5, (0.98, 0.253, 0, 0.13, 0.55, 16), (1.0476, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-4", "flight", "tread", 5, (1.31, 0.253, 0, 0.13, 0.55, 16), (1.3776, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-5", "flight", "tread", 5, (1.64, 0.253, 0, 0.13, 0.55, 16), (1.7076, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-6", "flight", "wear", 5, (1.97, 0.253, 0, 0.13, 0.55, 16), (2.0376, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-7", "flight", "tread", 5, (2.3, 0.253, 0, 0.13, 0.55, 16), (2.3676, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-8", "flight", "tread", 5, (2.63, 0.253, 0, 0.13, 0.55, 16), (2.6976, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-9", "flight", "wear", 5, (2.94, 0.253, 0, 0.11, 0.55, 16), (2.9972, 0.423, 0, 0.0462, 0.55, 16))
    p.cloud("bearer-lower", "bearer-lower", "bear", 1, (0.219, 0, 0, 0.06, 0.7, 16), (0.219, 0.12, 0, 0.06, 0.7, 16))
    p.cloud("bearer-upper", "bearer-upper", "bear", 1, (2.477, 0, 0, 0.06, 0.7, 16), (2.477, 0.12, 0, 0.06, 0.7, 16))


def scale200(p):
    p.cloud("concrete-waist", "flight", "core", 3, (1.441, 0.12, 0, 1.648, 0.55, 16), (1.441, 0.258, 0, 1.648, 0.55, 16))
    p.cloud("tread-0", "flight", "wear", 5, (-0.01, 0.253, 0, 0.13, 0.55, 16), (0.0576, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-1", "flight", "tread", 5, (0.32, 0.253, 0, 0.13, 0.55, 16), (0.3876, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-2", "flight", "wear", 5, (0.65, 0.253, 0, 0.13, 0.55, 16), (0.7176, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-3", "flight", "tread", 5, (0.98, 0.253, 0, 0.13, 0.55, 16), (1.0476, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-4", "flight", "wear", 5, (1.31, 0.253, 0, 0.13, 0.55, 16), (1.3776, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-5", "flight", "tread", 5, (1.64, 0.253, 0, 0.13, 0.55, 16), (1.7076, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-6", "flight", "wear", 5, (1.97, 0.253, 0, 0.13, 0.55, 16), (2.0376, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-7", "flight", "tread", 5, (2.3, 0.253, 0, 0.13, 0.55, 16), (2.3676, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-8", "flight", "wear", 5, (2.63, 0.253, 0, 0.13, 0.55, 16), (2.6976, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-9", "flight", "tread", 5, (2.94, 0.253, 0, 0.11, 0.55, 16), (2.9972, 0.423, 0, 0.0462, 0.55, 16))
    p.cloud("bearer-lower", "bearer-lower", "bear", 1, (0.219, 0, 0, 0.06, 0.7, 16), (0.219, 0.12, 0, 0.06, 0.7, 16))
    p.cloud("bearer-upper", "bearer-upper", "bear", 1, (2.477, 0, 0, 0.06, 0.7, 16), (2.477, 0.12, 0, 0.06, 0.7, 16))


def scale500(p):
    p.cloud("concrete-waist", "flight", "core", 3, (1.441, 0.12, 0, 1.648, 0.55, 16), (1.441, 0.258, 0, 1.648, 0.55, 16))
    p.cloud("tread-0", "flight", "wear", 5, (-0.01, 0.253, 0, 0.13, 0.55, 16), (0.0576, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-1", "flight", "tread", 5, (0.32, 0.253, 0, 0.13, 0.55, 16), (0.3876, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-2", "flight", "tread", 5, (0.65, 0.253, 0, 0.13, 0.55, 16), (0.7176, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-3", "flight", "tread", 5, (0.98, 0.253, 0, 0.13, 0.55, 16), (1.0476, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-4", "flight", "tread", 5, (1.31, 0.253, 0, 0.13, 0.55, 16), (1.3776, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-5", "flight", "wear", 5, (1.64, 0.253, 0, 0.13, 0.55, 16), (1.7076, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-6", "flight", "tread", 5, (1.97, 0.253, 0, 0.13, 0.55, 16), (2.0376, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-7", "flight", "tread", 5, (2.3, 0.253, 0, 0.13, 0.55, 16), (2.3676, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-8", "flight", "tread", 5, (2.63, 0.253, 0, 0.13, 0.55, 16), (2.6976, 0.423, 0, 0.0546, 0.55, 16))
    p.cloud("tread-9", "flight", "tread", 5, (2.94, 0.253, 0, 0.11, 0.55, 16), (2.9972, 0.423, 0, 0.0462, 0.55, 16))
    p.cloud("bearer-lower", "bearer-lower", "bear", 1, (0.219, 0, 0, 0.06, 0.7, 16), (0.219, 0.12, 0, 0.06, 0.7, 16))
    p.cloud("bearer-upper", "bearer-upper", "bear", 1, (2.477, 0, 0, 0.06, 0.7, 16), (2.477, 0.12, 0, 0.06, 0.7, 16))


draw("🧱️components/reclaimed-precast-stair", "flight", PALETTE, [["Laid flat terrazzo stair flight","Flach gelagerter Terrazzolauf"],["Nine inclined nosings across a concrete waist","Neun schräge Nasen über einer Betonplatte"]], [
    (50, scale50, [1.44,0,1.66,0.7,0.01], ["Worn treads over two bearers","Abgetretene Stufen auf zwei Kanthölzern"], ["Scattered terrazzo chips","Einzelne Terrazzosplitter"]),
    (100, scale100, [1.44,0,1.66,0.7,0.01], ["Pale nosings and waist","Helle Nasen und Laufplatte"], ["Scattered terrazzo chips","Einzelne Terrazzosplitter"]),
    (200, scale200, [1.44,0,1.66,0.7,0.01], ["Regular sawtooth surface","Regelmäßige Sägezahnfläche"], ["Scattered terrazzo chips","Einzelne Terrazzosplitter"]),
    (500, scale500, [1.44,0,1.66,0.7,0.01], ["Terrazzo ridges","Terrazzokanten"], ["Scattered terrazzo chips","Einzelne Terrazzosplitter"]),
])
