"""🎨 Granite step stock beside the receiving foundation."""
from garden import draw

PALETTE = {
    "stone": ("granite", "neutral-tint-pale", .8),
    "mortar": ("old-mortar", "paper", .8),
    "timber": ("softwood", "yellow-ochre", .8),
    "base": ("foundation-concrete", "shadow-blue", .8),
    "arm": ("clamp-steel", "graphite", .8),
}


def scale50(p):
    p.cloud("step-1", "step-1", "stone", 4, (0.175, 0.1, -0.01, 0.175, 0.61, 16), (0.175, 0.25, -0.01, 0.175, 0.61, 16))
    p.cloud("step-2", "step-2", "stone", 4, (0.575, 0.1, -0.01, 0.175, 0.61, 16), (0.575, 0.25, -0.01, 0.175, 0.61, 16))
    p.cloud("step-3", "step-3", "stone", 4, (0.975, 0.1, -0.01, 0.175, 0.61, 16), (0.975, 0.25, -0.01, 0.175, 0.61, 16))
    p.cloud("step-4", "step-4", "stone", 5, (0.565, 0.33, -0.425, 0.61, 0.175, 16), (0.565, 0.48, -0.425, 0.61, 0.175, 16))
    p.cloud("step-5", "step-5", "stone", 5, (0.585, 0.33, 0.425, 0.61, 0.175, 16), (0.585, 0.48, 0.425, 0.61, 0.175, 16))
    p.cloud("sleeper-minus-0p4", "bearers", "timber", 1, (0.6, 0, -0.4, 0.65, 0.05, 16), (0.6, 0.1, -0.4, 0.65, 0.05, 16))
    p.cloud("sleeper-0p4", "bearers", "timber", 1, (0.6, 0, 0.4, 0.65, 0.05, 16), (0.6, 0.1, 0.4, 0.65, 0.05, 16))
    p.cloud("batten-0p28", "battens", "timber", 3, (0.28, 0.25, 0, 0.04, 0.6, 16), (0.28, 0.33, 0, 0.04, 0.6, 16))
    p.cloud("batten-1p08", "battens", "timber", 3, (1.08, 0.25, 0, 0.04, 0.6, 16), (1.08, 0.33, 0, 0.04, 0.6, 16))
    p.cloud("bed-0", "foundation", "base", 2, (2.5, 0, 0, 0.6, 0.6, 16), (2.5, 0.15, 0, 0.6, 0.6, 16))
    p.cloud("bed-1", "foundation", "base", 2, (2.65, 0, 0, 0.45, 0.6, 16), (2.65, 0.3, 0, 0.45, 0.6, 16))
    p.cloud("bed-2", "foundation", "base", 2, (2.8, 0, 0, 0.3, 0.6, 16), (2.8, 0.45, 0, 0.3, 0.6, 16))
    p.cloud("bed-3", "foundation", "base", 2, (2.95, 0, 0, 0.15, 0.6, 16), (2.95, 0.6, 0, 0.15, 0.6, 16))
    p.branch("jaw-a", "clamp", "arm", 6, (0.575, 0.367, 0.22, 0.024), (0.575, 0.913, 0.56, 0.019))
    p.branch("jaw-b", "clamp", "arm", 6, (0.575, 0.367, 0.63, 0.024), (0.575, 0.913, 0.285, 0.019))
    p.branch("loop", "clamp", "arm", 6, (0.575, 0.87, 0.427, 0.02), (0.575, 1.2, 0.427, 0.014))


def scale100(p):
    p.cloud("step-1", "step-1", "stone", 4, (0.175, 0.1, -0.01, 0.175, 0.61, 16), (0.175, 0.25, -0.01, 0.175, 0.61, 16))
    p.cloud("step-2", "step-2", "stone", 4, (0.575, 0.1, -0.01, 0.175, 0.61, 16), (0.575, 0.25, -0.01, 0.175, 0.61, 16))
    p.cloud("step-3", "step-3", "stone", 4, (0.975, 0.1, -0.01, 0.175, 0.61, 16), (0.975, 0.25, -0.01, 0.175, 0.61, 16))
    p.cloud("step-4", "step-4", "stone", 5, (0.565, 0.33, -0.425, 0.61, 0.175, 16), (0.565, 0.48, -0.425, 0.61, 0.175, 16))
    p.cloud("step-5", "step-5", "stone", 5, (0.585, 0.33, 0.425, 0.61, 0.175, 16), (0.585, 0.48, 0.425, 0.61, 0.175, 16))
    p.cloud("sleeper-minus-0p4", "bearers", "timber", 1, (0.6, 0, -0.4, 0.65, 0.05, 16), (0.6, 0.1, -0.4, 0.65, 0.05, 16))
    p.cloud("sleeper-0p4", "bearers", "timber", 1, (0.6, 0, 0.4, 0.65, 0.05, 16), (0.6, 0.1, 0.4, 0.65, 0.05, 16))
    p.cloud("batten-0p28", "battens", "timber", 3, (0.28, 0.25, 0, 0.04, 0.6, 16), (0.28, 0.33, 0, 0.04, 0.6, 16))
    p.cloud("batten-1p08", "battens", "timber", 3, (1.08, 0.25, 0, 0.04, 0.6, 16), (1.08, 0.33, 0, 0.04, 0.6, 16))
    p.cloud("bed-0", "foundation", "base", 2, (2.5, 0, 0, 0.6, 0.6, 16), (2.5, 0.2, 0, 0.6, 0.6, 16))
    p.cloud("bed-1", "foundation", "base", 2, (2.7, 0, 0, 0.4, 0.6, 16), (2.7, 0.4, 0, 0.4, 0.6, 16))
    p.cloud("bed-2", "foundation", "base", 2, (2.9, 0, 0, 0.2, 0.6, 16), (2.9, 0.6, 0, 0.2, 0.6, 16))
    p.branch("jaw-a", "clamp", "arm", 6, (0.575, 0.367, 0.22, 0.024), (0.575, 0.913, 0.56, 0.019))
    p.branch("jaw-b", "clamp", "arm", 6, (0.575, 0.367, 0.63, 0.024), (0.575, 0.913, 0.285, 0.019))
    p.branch("loop", "clamp", "arm", 6, (0.575, 0.87, 0.427, 0.02), (0.575, 1.2, 0.427, 0.014))


def scale200(p):
    p.cloud("step-1", "step-1", "stone", 4, (0.175, 0.1, -0.01, 0.175, 0.61, 16), (0.175, 0.25, -0.01, 0.175, 0.61, 16))
    p.cloud("step-2", "step-2", "stone", 4, (0.575, 0.1, -0.01, 0.175, 0.61, 16), (0.575, 0.25, -0.01, 0.175, 0.61, 16))
    p.cloud("step-3", "step-3", "stone", 4, (0.975, 0.1, -0.01, 0.175, 0.61, 16), (0.975, 0.25, -0.01, 0.175, 0.61, 16))
    p.cloud("step-4", "step-4", "stone", 5, (0.565, 0.33, -0.425, 0.61, 0.175, 16), (0.565, 0.48, -0.425, 0.61, 0.175, 16))
    p.cloud("step-5", "step-5", "stone", 5, (0.585, 0.33, 0.425, 0.61, 0.175, 16), (0.585, 0.48, 0.425, 0.61, 0.175, 16))
    p.cloud("sleeper-minus-0p4", "bearers", "timber", 1, (0.6, 0, -0.4, 0.65, 0.05, 16), (0.6, 0.1, -0.4, 0.65, 0.05, 16))
    p.cloud("sleeper-0p4", "bearers", "timber", 1, (0.6, 0, 0.4, 0.65, 0.05, 16), (0.6, 0.1, 0.4, 0.65, 0.05, 16))
    p.cloud("batten-0p28", "battens", "timber", 3, (0.28, 0.25, 0, 0.04, 0.6, 16), (0.28, 0.33, 0, 0.04, 0.6, 16))
    p.cloud("batten-1p08", "battens", "timber", 3, (1.08, 0.25, 0, 0.04, 0.6, 16), (1.08, 0.33, 0, 0.04, 0.6, 16))
    p.cloud("bed-0", "foundation", "base", 2, (2.5, 0, 0, 0.6, 0.6, 16), (2.5, 0.2, 0, 0.6, 0.6, 16))
    p.cloud("bed-1", "foundation", "base", 2, (2.7, 0, 0, 0.4, 0.6, 16), (2.7, 0.4, 0, 0.4, 0.6, 16))
    p.cloud("bed-2", "foundation", "base", 2, (2.9, 0, 0, 0.2, 0.6, 16), (2.9, 0.6, 0, 0.2, 0.6, 16))
    p.branch("jaw-a", "clamp", "arm", 6, (0.575, 0.367, 0.22, 0.024), (0.575, 0.913, 0.56, 0.019))
    p.branch("jaw-b", "clamp", "arm", 6, (0.575, 0.367, 0.63, 0.024), (0.575, 0.913, 0.285, 0.019))
    p.branch("loop", "clamp", "arm", 6, (0.575, 0.87, 0.427, 0.02), (0.575, 1.2, 0.427, 0.014))


def scale500(p):
    p.cloud("step-1", "step-1", "stone", 4, (0.175, 0.1, -0.01, 0.175, 0.61, 16), (0.175, 0.25, -0.01, 0.175, 0.61, 16))
    p.cloud("step-2", "step-2", "stone", 4, (0.575, 0.1, -0.01, 0.175, 0.61, 16), (0.575, 0.25, -0.01, 0.175, 0.61, 16))
    p.cloud("step-3", "step-3", "stone", 4, (0.975, 0.1, -0.01, 0.175, 0.61, 16), (0.975, 0.25, -0.01, 0.175, 0.61, 16))
    p.cloud("step-4", "step-4", "stone", 5, (0.565, 0.33, -0.425, 0.61, 0.175, 16), (0.565, 0.48, -0.425, 0.61, 0.175, 16))
    p.cloud("step-5", "step-5", "stone", 5, (0.585, 0.33, 0.425, 0.61, 0.175, 16), (0.585, 0.48, 0.425, 0.61, 0.175, 16))
    p.cloud("sleeper-minus-0p4", "bearers", "timber", 1, (0.6, 0, -0.4, 0.65, 0.05, 16), (0.6, 0.1, -0.4, 0.65, 0.05, 16))
    p.cloud("sleeper-0p4", "bearers", "timber", 1, (0.6, 0, 0.4, 0.65, 0.05, 16), (0.6, 0.1, 0.4, 0.65, 0.05, 16))
    p.cloud("batten-0p28", "battens", "timber", 3, (0.28, 0.25, 0, 0.04, 0.6, 16), (0.28, 0.33, 0, 0.04, 0.6, 16))
    p.cloud("batten-1p08", "battens", "timber", 3, (1.08, 0.25, 0, 0.04, 0.6, 16), (1.08, 0.33, 0, 0.04, 0.6, 16))
    p.cloud("bed-0", "foundation", "base", 2, (2.5, 0, 0, 0.6, 0.6, 16), (2.5, 0.2, 0, 0.6, 0.6, 16))
    p.cloud("bed-1", "foundation", "base", 2, (2.7, 0, 0, 0.4, 0.6, 16), (2.7, 0.4, 0, 0.4, 0.6, 16))
    p.cloud("bed-2", "foundation", "base", 2, (2.9, 0, 0, 0.2, 0.6, 16), (2.9, 0.6, 0, 0.2, 0.6, 16))
    p.branch("jaw-a", "clamp", "arm", 6, (0.575, 0.367, 0.22, 0.024), (0.575, 0.913, 0.56, 0.019))
    p.branch("jaw-b", "clamp", "arm", 6, (0.575, 0.367, 0.63, 0.024), (0.575, 0.913, 0.285, 0.019))
    p.branch("loop", "clamp", "arm", 6, (0.575, 0.87, 0.427, 0.02), (0.575, 1.2, 0.427, 0.014))


draw("🧱️components/reclaimed-stone-steps", "foundation", PALETTE, [["Granite step stock beside the receiving foundation","Granitstufen neben dem Aufnahmefundament"],["Two crosswise stones wait under the tong","Zwei querliegende Steine unter der Zange"]], [
    (50, scale50, [1.52,0,1.58,0.62,0.016], ["Mortar crusts and crossed jaws","Mörtelkrusten und gekreuzte Backen"], ["Tiny granite pits","Kleine Granitporen"]),
    (100, scale100, [1.52,0,1.58,0.62,0.016], ["Timber between crossed tiers","Holz zwischen gekreuzten Lagen"], ["Tiny granite pits","Kleine Granitporen"]),
    (200, scale200, [1.52,0,1.58,0.62,0.016], ["Five separate stone blocks","Fünf einzelne Steinblöcke"], ["Tiny granite pits","Kleine Granitporen"]),
    (500, scale500, [1.52,0,1.58,0.62,0.016], ["Clamped upper course","Obere Lage in der Zange"], ["Tiny granite pits","Kleine Granitporen"]),
])
