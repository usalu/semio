"""🎨 A two-door refrigerator waits beside a sack truck"""
from garden import draw

PALETTE = {
    "wd": ("corrugated-board", "yellow-ochre-pale", .8),
    "shell": ("cabinet-wall", "paper", .8),
    "face": ("door-panel", "neutral-tint-pale", .8),
    "ch": ("truck-tube", "sap-green", .8),
    "steel": ("aluminium-bar", "neutral-tint", .8),
    "wire": ("condenser-tube", "sepia", .8),
    "rim": ("tyre-rubber", "neutral-tint", .8),
    "sh": ("glass-shelf", "shadow-blue", .8),
}


def scale50(p):
    p.cloud("card", "cardboard", "wd", 1, (0.315, 0, 0, 0.345, 0.33, 16), (0.315, 0.004, 0, 0.345, 0.33, 16))
    p.dab("wheelr", "truck-base", "rim", 3, (-0.69, 0.13, -0.244), (0.13, 0.128, 0.043))
    p.dab("wheell", "truck-base", "rim", 3, (-0.69, 0.13, 0.244), (0.13, 0.128, 0.043))
    p.branch("railr", "truck-frame", "ch", 3, (-0.599, 0.015, -0.19, 0.015), (-0.6, 1.367, -0.19, 0.014))
    p.branch("raill", "truck-frame", "ch", 3, (-0.599, 0.015, 0.19, 0.015), (-0.6, 1.367, 0.19, 0.014))
    p.branch("cross-tube", "truck-frame", "ch", 4, (-0.6, 1.367, -0.19, 0.013), (-0.6, 1.367, 0.19, 0.013))
    p.cloud("toe-plate", "truck-frame", "ch", 2, (-0.5005, 0, 0, 0.1105, 0.212, 16), (-0.5005, 0.018, 0, 0.1105, 0.212, 16))
    p.branch("cross35", "truck-frame", "ch", 3, (-0.6, 0.35, -0.19, 0.013), (-0.6, 0.35, 0.19, 0.013))
    p.branch("cross85", "truck-frame", "ch", 3, (-0.6, 0.85, -0.19, 0.013), (-0.6, 0.85, 0.19, 0.013))
    p.cloud("cabinet-back", "cabinet", "shell", 3, (0.026, 0.004, 0, 0.027, 0.3, 16), (0.026, 1.852, 0, 0.027, 0.3, 16))
    p.cloud("sider", "cabinet", "shell", 6, (0.286, 0.004, -0.282, 0.252, 0.018, 16), (0.286, 1.852, -0.282, 0.252, 0.018, 16))
    p.cloud("sidel", "cabinet", "shell", 6, (0.286, 0.004, 0.282, 0.252, 0.018, 16), (0.286, 1.852, 0.282, 0.252, 0.018, 16))
    p.cloud("base", "cabinet", "shell", 5, (0.2795, 0.005, 0, 0.2595, 0.284, 16), (0.2795, 0.041, 0, 0.2595, 0.284, 16))
    p.cloud("top", "cabinet", "shell", 5, (0.2795, 1.815, 0, 0.2595, 0.284, 16), (0.2795, 1.851, 0, 0.2595, 0.284, 16))
    p.cloud("divider", "cabinet", "shell", 5, (0.2795, 0.748, 0, 0.2595, 0.284, 16), (0.2795, 0.784, 0, 0.2595, 0.284, 16))
    p.cloud("shelf1095", "cabinet", "sh", 4, (0.2345, 1.095, 0, 0.1745, 0.251, 16), (0.2345, 1.1, 0, 0.1745, 0.251, 16))
    p.cloud("shelf1315", "cabinet", "sh", 4, (0.2345, 1.315, 0, 0.1745, 0.251, 16), (0.2345, 1.32, 0, 0.1745, 0.251, 16))
    p.cloud("shelf1535", "cabinet", "sh", 4, (0.2345, 1.535, 0, 0.1745, 0.251, 16), (0.2345, 1.54, 0, 0.1745, 0.251, 16))
    p.cloud("fridge-door", "fridge-door", "face", 7, (0.5635, 0.779, 0, 0.0255, 0.299, 16), (0.5635, 1.839, 0, 0.0255, 0.299, 16))
    p.cloud("freezer-door", "freezer-door", "face", 7, (0.5635, 0.093, 0, 0.0255, 0.299, 16), (0.5635, 0.775, 0, 0.0255, 0.299, 16))
    p.cloud("handle", "fridge-door", "steel", 8, (0.61, 1.08, 0.2585, 0.009, 0.0115, 16), (0.61, 1.429, 0.2585, 0.009, 0.0115, 16))
    p.cloud("freezer-grip", "freezer-door", "steel", 8, (0.597, 0.699, 0.1905, 0.008, 0.0855, 16), (0.597, 0.751, 0.1905, 0.008, 0.0855, 16))
    p.branch("condenser36", "condenser", "wire", 2, (-0.017, 0.36, -0.24, 0.006), (-0.017, 0.36, 0.24, 0.006))
    p.branch("condenser55", "condenser", "wire", 2, (-0.017, 0.55, -0.24, 0.006), (-0.017, 0.55, 0.24, 0.006))
    p.branch("condenser74", "condenser", "wire", 2, (-0.017, 0.74, -0.24, 0.006), (-0.017, 0.74, 0.24, 0.006))
    p.branch("condenser93", "condenser", "wire", 2, (-0.017, 0.93, -0.24, 0.006), (-0.017, 0.93, 0.24, 0.006))
    p.branch("condenser112", "condenser", "wire", 2, (-0.017, 1.12, -0.24, 0.006), (-0.017, 1.12, 0.24, 0.006))
    p.branch("condenser131", "condenser", "wire", 2, (-0.017, 1.31, -0.24, 0.006), (-0.017, 1.31, 0.24, 0.006))
    p.branch("condenser150", "condenser", "wire", 2, (-0.017, 1.5, -0.24, 0.006), (-0.017, 1.5, 0.24, 0.006))
    p.branch("condenser170", "condenser", "wire", 2, (-0.017, 1.7, -0.24, 0.006), (-0.017, 1.7, 0.24, 0.006))


def scale100(p):
    p.cloud("card", "cardboard", "wd", 1, (0.315, 0, 0, 0.345, 0.33, 16), (0.315, 0.004, 0, 0.345, 0.33, 16))
    p.dab("wheelr", "truck-base", "rim", 3, (-0.69, 0.13, -0.244), (0.13, 0.128, 0.043))
    p.dab("wheell", "truck-base", "rim", 3, (-0.69, 0.13, 0.244), (0.13, 0.128, 0.043))
    p.branch("railr", "truck-frame", "ch", 3, (-0.599, 0.015, -0.19, 0.015), (-0.6, 1.367, -0.19, 0.014))
    p.branch("raill", "truck-frame", "ch", 3, (-0.599, 0.015, 0.19, 0.015), (-0.6, 1.367, 0.19, 0.014))
    p.branch("cross-tube", "truck-frame", "ch", 4, (-0.6, 1.367, -0.19, 0.013), (-0.6, 1.367, 0.19, 0.013))
    p.cloud("toe-plate", "truck-frame", "ch", 2, (-0.5005, 0, 0, 0.1105, 0.212, 16), (-0.5005, 0.018, 0, 0.1105, 0.212, 16))
    p.branch("cross35", "truck-frame", "ch", 3, (-0.6, 0.35, -0.19, 0.013), (-0.6, 0.35, 0.19, 0.013))
    p.branch("cross85", "truck-frame", "ch", 3, (-0.6, 0.85, -0.19, 0.013), (-0.6, 0.85, 0.19, 0.013))
    p.cloud("cabinet-back", "cabinet", "shell", 3, (0.026, 0.004, 0, 0.027, 0.3, 16), (0.026, 1.852, 0, 0.027, 0.3, 16))
    p.cloud("sider", "cabinet", "shell", 6, (0.286, 0.004, -0.282, 0.252, 0.018, 16), (0.286, 1.852, -0.282, 0.252, 0.018, 16))
    p.cloud("sidel", "cabinet", "shell", 6, (0.286, 0.004, 0.282, 0.252, 0.018, 16), (0.286, 1.852, 0.282, 0.252, 0.018, 16))
    p.cloud("base", "cabinet", "shell", 5, (0.2795, 0.005, 0, 0.2595, 0.284, 16), (0.2795, 0.041, 0, 0.2595, 0.284, 16))
    p.cloud("top", "cabinet", "shell", 5, (0.2795, 1.815, 0, 0.2595, 0.284, 16), (0.2795, 1.851, 0, 0.2595, 0.284, 16))
    p.cloud("divider", "cabinet", "shell", 5, (0.2795, 0.748, 0, 0.2595, 0.284, 16), (0.2795, 0.784, 0, 0.2595, 0.284, 16))
    p.cloud("shelf1095", "cabinet", "sh", 4, (0.2345, 1.095, 0, 0.1745, 0.251, 16), (0.2345, 1.1, 0, 0.1745, 0.251, 16))
    p.cloud("shelf1315", "cabinet", "sh", 4, (0.2345, 1.315, 0, 0.1745, 0.251, 16), (0.2345, 1.32, 0, 0.1745, 0.251, 16))
    p.cloud("shelf1535", "cabinet", "sh", 4, (0.2345, 1.535, 0, 0.1745, 0.251, 16), (0.2345, 1.54, 0, 0.1745, 0.251, 16))
    p.cloud("fridge-door", "fridge-door", "face", 7, (0.5635, 0.779, 0, 0.0255, 0.299, 16), (0.5635, 1.839, 0, 0.0255, 0.299, 16))
    p.cloud("freezer-door", "freezer-door", "face", 7, (0.5635, 0.093, 0, 0.0255, 0.299, 16), (0.5635, 0.775, 0, 0.0255, 0.299, 16))
    p.cloud("handle", "fridge-door", "steel", 8, (0.61, 1.08, 0.2585, 0.009, 0.0115, 16), (0.61, 1.429, 0.2585, 0.009, 0.0115, 16))
    p.cloud("freezer-grip", "freezer-door", "steel", 8, (0.597, 0.699, 0.1905, 0.008, 0.0855, 16), (0.597, 0.751, 0.1905, 0.008, 0.0855, 16))
    p.branch("condenser36", "condenser", "wire", 2, (-0.017, 0.36, -0.24, 0.006), (-0.017, 0.36, 0.24, 0.006))
    p.branch("condenser64", "condenser", "wire", 2, (-0.017, 0.64, -0.24, 0.006), (-0.017, 0.64, 0.24, 0.006))
    p.branch("condenser92", "condenser", "wire", 2, (-0.017, 0.92, -0.24, 0.006), (-0.017, 0.92, 0.24, 0.006))
    p.branch("condenser120", "condenser", "wire", 2, (-0.017, 1.2, -0.24, 0.006), (-0.017, 1.2, 0.24, 0.006))
    p.branch("condenser148", "condenser", "wire", 2, (-0.017, 1.48, -0.24, 0.006), (-0.017, 1.48, 0.24, 0.006))
    p.branch("condenser170", "condenser", "wire", 2, (-0.017, 1.7, -0.24, 0.006), (-0.017, 1.7, 0.24, 0.006))


def scale200(p):
    p.cloud("card", "cardboard", "wd", 1, (0.315, 0, 0, 0.345, 0.33, 16), (0.315, 0.004, 0, 0.345, 0.33, 16))
    p.dab("wheelr", "truck-base", "rim", 3, (-0.69, 0.13, -0.244), (0.13, 0.128, 0.043))
    p.dab("wheell", "truck-base", "rim", 3, (-0.69, 0.13, 0.244), (0.13, 0.128, 0.043))
    p.branch("railr", "truck-frame", "ch", 3, (-0.599, 0.015, -0.19, 0.015), (-0.6, 1.367, -0.19, 0.014))
    p.branch("raill", "truck-frame", "ch", 3, (-0.599, 0.015, 0.19, 0.015), (-0.6, 1.367, 0.19, 0.014))
    p.branch("cross-tube", "truck-frame", "ch", 4, (-0.6, 1.367, -0.19, 0.013), (-0.6, 1.367, 0.19, 0.013))
    p.cloud("toe-plate", "truck-frame", "ch", 2, (-0.5005, 0, 0, 0.1105, 0.212, 16), (-0.5005, 0.018, 0, 0.1105, 0.212, 16))
    p.branch("cross35", "truck-frame", "ch", 3, (-0.6, 0.35, -0.19, 0.013), (-0.6, 0.35, 0.19, 0.013))
    p.branch("cross85", "truck-frame", "ch", 3, (-0.6, 0.85, -0.19, 0.013), (-0.6, 0.85, 0.19, 0.013))
    p.cloud("cabinet-back", "cabinet", "shell", 3, (0.026, 0.004, 0, 0.027, 0.3, 16), (0.026, 1.852, 0, 0.027, 0.3, 16))
    p.cloud("sider", "cabinet", "shell", 6, (0.286, 0.004, -0.282, 0.252, 0.018, 16), (0.286, 1.852, -0.282, 0.252, 0.018, 16))
    p.cloud("sidel", "cabinet", "shell", 6, (0.286, 0.004, 0.282, 0.252, 0.018, 16), (0.286, 1.852, 0.282, 0.252, 0.018, 16))
    p.cloud("base", "cabinet", "shell", 5, (0.2795, 0.005, 0, 0.2595, 0.284, 16), (0.2795, 0.041, 0, 0.2595, 0.284, 16))
    p.cloud("top", "cabinet", "shell", 5, (0.2795, 1.815, 0, 0.2595, 0.284, 16), (0.2795, 1.851, 0, 0.2595, 0.284, 16))
    p.cloud("divider", "cabinet", "shell", 5, (0.2795, 0.748, 0, 0.2595, 0.284, 16), (0.2795, 0.784, 0, 0.2595, 0.284, 16))
    p.cloud("shelf1095", "cabinet", "sh", 4, (0.2345, 1.095, 0, 0.1745, 0.251, 16), (0.2345, 1.1, 0, 0.1745, 0.251, 16))
    p.cloud("shelf1315", "cabinet", "sh", 4, (0.2345, 1.315, 0, 0.1745, 0.251, 16), (0.2345, 1.32, 0, 0.1745, 0.251, 16))
    p.cloud("shelf1535", "cabinet", "sh", 4, (0.2345, 1.535, 0, 0.1745, 0.251, 16), (0.2345, 1.54, 0, 0.1745, 0.251, 16))
    p.cloud("fridge-door", "fridge-door", "face", 7, (0.5635, 0.779, 0, 0.0255, 0.299, 16), (0.5635, 1.839, 0, 0.0255, 0.299, 16))
    p.cloud("freezer-door", "freezer-door", "face", 7, (0.5635, 0.093, 0, 0.0255, 0.299, 16), (0.5635, 0.775, 0, 0.0255, 0.299, 16))
    p.cloud("handle", "fridge-door", "steel", 8, (0.61, 1.08, 0.2585, 0.009, 0.0115, 16), (0.61, 1.429, 0.2585, 0.009, 0.0115, 16))
    p.cloud("freezer-grip", "freezer-door", "steel", 8, (0.597, 0.699, 0.1905, 0.008, 0.0855, 16), (0.597, 0.751, 0.1905, 0.008, 0.0855, 16))
    p.branch("condenser39", "condenser", "wire", 2, (-0.017, 0.39, -0.24, 0.006), (-0.017, 0.39, 0.24, 0.006))
    p.branch("condenser80", "condenser", "wire", 2, (-0.017, 0.8, -0.24, 0.006), (-0.017, 0.8, 0.24, 0.006))
    p.branch("condenser123", "condenser", "wire", 2, (-0.017, 1.23, -0.24, 0.006), (-0.017, 1.23, 0.24, 0.006))
    p.branch("condenser168", "condenser", "wire", 2, (-0.017, 1.68, -0.24, 0.006), (-0.017, 1.68, 0.24, 0.006))


def scale500(p):
    p.cloud("card", "cardboard", "wd", 1, (0.315, 0, 0, 0.345, 0.33, 16), (0.315, 0.004, 0, 0.345, 0.33, 16))
    p.dab("wheelr", "truck-base", "rim", 3, (-0.69, 0.13, -0.244), (0.13, 0.128, 0.043))
    p.dab("wheell", "truck-base", "rim", 3, (-0.69, 0.13, 0.244), (0.13, 0.128, 0.043))
    p.branch("railr", "truck-frame", "ch", 3, (-0.599, 0.015, -0.19, 0.015), (-0.6, 1.367, -0.19, 0.014))
    p.branch("raill", "truck-frame", "ch", 3, (-0.599, 0.015, 0.19, 0.015), (-0.6, 1.367, 0.19, 0.014))
    p.branch("cross-tube", "truck-frame", "ch", 4, (-0.6, 1.367, -0.19, 0.013), (-0.6, 1.367, 0.19, 0.013))
    p.cloud("toe-plate", "truck-frame", "ch", 2, (-0.5005, 0, 0, 0.1105, 0.212, 16), (-0.5005, 0.018, 0, 0.1105, 0.212, 16))
    p.branch("cross35", "truck-frame", "ch", 3, (-0.6, 0.35, -0.19, 0.013), (-0.6, 0.35, 0.19, 0.013))
    p.branch("cross85", "truck-frame", "ch", 3, (-0.6, 0.85, -0.19, 0.013), (-0.6, 0.85, 0.19, 0.013))
    p.cloud("cabinet-back", "cabinet", "shell", 3, (0.026, 0.004, 0, 0.027, 0.3, 16), (0.026, 1.852, 0, 0.027, 0.3, 16))
    p.cloud("sider", "cabinet", "shell", 6, (0.286, 0.004, -0.282, 0.252, 0.018, 16), (0.286, 1.852, -0.282, 0.252, 0.018, 16))
    p.cloud("sidel", "cabinet", "shell", 6, (0.286, 0.004, 0.282, 0.252, 0.018, 16), (0.286, 1.852, 0.282, 0.252, 0.018, 16))
    p.cloud("base", "cabinet", "shell", 5, (0.2795, 0.005, 0, 0.2595, 0.284, 16), (0.2795, 0.041, 0, 0.2595, 0.284, 16))
    p.cloud("top", "cabinet", "shell", 5, (0.2795, 1.815, 0, 0.2595, 0.284, 16), (0.2795, 1.851, 0, 0.2595, 0.284, 16))
    p.cloud("divider", "cabinet", "shell", 5, (0.2795, 0.748, 0, 0.2595, 0.284, 16), (0.2795, 0.784, 0, 0.2595, 0.284, 16))
    p.cloud("shelf1095", "cabinet", "sh", 4, (0.2345, 1.095, 0, 0.1745, 0.251, 16), (0.2345, 1.1, 0, 0.1745, 0.251, 16))
    p.cloud("shelf1315", "cabinet", "sh", 4, (0.2345, 1.315, 0, 0.1745, 0.251, 16), (0.2345, 1.32, 0, 0.1745, 0.251, 16))
    p.cloud("shelf1535", "cabinet", "sh", 4, (0.2345, 1.535, 0, 0.1745, 0.251, 16), (0.2345, 1.54, 0, 0.1745, 0.251, 16))
    p.cloud("fridge-door", "fridge-door", "face", 7, (0.5635, 0.779, 0, 0.0255, 0.299, 16), (0.5635, 1.839, 0, 0.0255, 0.299, 16))
    p.cloud("freezer-door", "freezer-door", "face", 7, (0.5635, 0.093, 0, 0.0255, 0.299, 16), (0.5635, 0.775, 0, 0.0255, 0.299, 16))
    p.cloud("handle", "fridge-door", "steel", 8, (0.61, 1.08, 0.2585, 0.009, 0.0115, 16), (0.61, 1.429, 0.2585, 0.009, 0.0115, 16))
    p.cloud("freezer-grip", "freezer-door", "steel", 8, (0.597, 0.699, 0.1905, 0.008, 0.0855, 16), (0.597, 0.751, 0.1905, 0.008, 0.0855, 16))
    p.branch("condenser45", "condenser", "wire", 2, (-0.017, 0.45, -0.24, 0.006), (-0.017, 0.45, 0.24, 0.006))
    p.branch("condenser160", "condenser", "wire", 2, (-0.017, 1.6, -0.24, 0.006), (-0.017, 1.6, 0.24, 0.006))


draw("🔌️appliances/used-fridge-freezer", "ground", PALETTE, [["A two-door refrigerator waits beside a sack truck","Ein Kühl-Gefrierschrank steht neben einer Sackkarre"],["The short lower door separates from the tall refrigerator door","Die kurze untere Tür ist von der hohen Kühlschranktür getrennt"]], [
    (50, scale50, [-0.08,0,0.74,0.34,0.007], ["Three glass shelves","Drei Glasböden"], ["Narrow condenser loops become a ladder","Schmale Kondensatorschleifen werden zur Leiter"]),
    (100, scale100, [-0.08,0,0.74,0.34,0.007], ["A separate pull handle","Ein eigener Stangengriff"], ["Narrow condenser loops become a ladder","Schmale Kondensatorschleifen werden zur Leiter"]),
    (200, scale200, [-0.08,0,0.74,0.34,0.007], ["Two green hand-truck rails","Zwei grüne Karrenholme"], ["Narrow condenser loops become a ladder","Schmale Kondensatorschleifen werden zur Leiter"]),
    (500, scale500, [-0.08,0,0.74,0.34,0.007], ["Two doors and twin wheels","Zwei Türen und zwei Räder"], ["Narrow condenser loops become a ladder","Schmale Kondensatorschleifen werden zur Leiter"]),
])
