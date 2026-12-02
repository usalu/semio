"""🎨 Compact oil burner in a shallow pine crate."""
from garden import draw

PALETTE = {
    "wood": ("pine", "yellow-ochre-pale", .8),
    "coat": ("housing-alu", "burnt-sienna", .8),
    "metal": ("motor-steel", "neutral-tint-pale", .8),
    "box": ("polyamide", "neutral-tint", .8),
    "flange": ("flange-steel", "shadow-blue", .8),
    "tube": ("stainless-tube", "paper", .8),
    "hose": ("braided-hose", "graphite", .8),
}


def scale50(p):
    p.cloud("skid-minus-0p21", "crate", "wood", 1, (0.31, 0, -0.1725, 0.31, 0.0375, 16), (0.31, 0.045, -0.1725, 0.31, 0.0375, 16))
    p.cloud("skid-0p135", "crate", "wood", 1, (0.31, 0, 0.1725, 0.31, 0.0375, 16), (0.31, 0.045, 0.1725, 0.31, 0.0375, 16))
    p.cloud("boards", "crate", "wood", 2, (0.31, 0.045, 0, 0.31, 0.21, 16), (0.31, 0.063, 0, 0.31, 0.21, 16))
    p.cloud("wall-minus-0p21", "crate", "wood", 3, (0.31, 0.063, -0.201, 0.31, 0.009, 16), (0.31, 0.175, -0.201, 0.31, 0.009, 16))
    p.cloud("wall-0p192", "crate", "wood", 3, (0.31, 0.063, 0.201, 0.31, 0.009, 16), (0.31, 0.175, 0.201, 0.31, 0.009, 16))
    p.cloud("end-0", "crate", "wood", 3, (0.009, 0.063, 0, 0.009, 0.192, 16), (0.009, 0.175, 0, 0.009, 0.192, 16))
    p.cloud("end-0p602", "crate", "wood", 3, (0.611, 0.063, 0, 0.009, 0.192, 16), (0.611, 0.175, 0, 0.009, 0.192, 16))
    p.dab("housing", "burner", "coat", 4, (0.207, 0.183, 0), (0.117, 0.12, 0.097))
    p.cloud("controller", "burner", "box", 6, (0.155, 0.287, 0, 0.06, 0.065, 16), (0.155, 0.366, 0, 0.06, 0.065, 16))
    p.branch("motor", "burner", "metal", 5, (0.16, 0.173, 0.077, 0.055), (0.16, 0.173, 0.182, 0.055))
    p.branch("tube", "burner", "tube", 6, (0.3, 0.193, 0, 0.044), (0.51, 0.193, 0, 0.044))
    p.cloud("flange", "burner", "flange", 7, (0.356, 0.108, 0, 0.004, 0.085, 16), (0.356, 0.278, 0, 0.004, 0.085, 16))
    p.cloud("shutter", "air-damper", "coat", 5, (0.0825, 0.143, 0, 0.0075, 0.055, 16), (0.0825, 0.233, 0, 0.0075, 0.055, 16))
    p.branch("hose-minus-0p115", "hoses", "hose", 6, (0.16, 0.11, -0.115, 0.008), (0.52, 0.077, -0.115, 0.008))
    p.branch("hose-minus-0p137", "hoses", "hose", 6, (0.16, 0.11, -0.137, 0.008), (0.52, 0.077, -0.137, 0.008))
    p.cloud("spark-box", "burner", "box", 6, (0.275, 0.29, 0, 0.04, 0.05, 16), (0.275, 0.343, 0, 0.04, 0.05, 16))
    p.cloud("plug", "burner", "metal", 7, (0.16, 0.308, -0.087, 0.015, 0.022, 16), (0.16, 0.348, -0.087, 0.015, 0.022, 16))


def scale100(p):
    p.cloud("skid-minus-0p21", "crate", "wood", 1, (0.31, 0, -0.1725, 0.31, 0.0375, 16), (0.31, 0.045, -0.1725, 0.31, 0.0375, 16))
    p.cloud("skid-0p135", "crate", "wood", 1, (0.31, 0, 0.1725, 0.31, 0.0375, 16), (0.31, 0.045, 0.1725, 0.31, 0.0375, 16))
    p.cloud("boards", "crate", "wood", 2, (0.31, 0.045, 0, 0.31, 0.21, 16), (0.31, 0.063, 0, 0.31, 0.21, 16))
    p.cloud("wall-minus-0p21", "crate", "wood", 3, (0.31, 0.063, -0.201, 0.31, 0.009, 16), (0.31, 0.175, -0.201, 0.31, 0.009, 16))
    p.cloud("wall-0p192", "crate", "wood", 3, (0.31, 0.063, 0.201, 0.31, 0.009, 16), (0.31, 0.175, 0.201, 0.31, 0.009, 16))
    p.cloud("end-0", "crate", "wood", 3, (0.009, 0.063, 0, 0.009, 0.192, 16), (0.009, 0.175, 0, 0.009, 0.192, 16))
    p.cloud("end-0p602", "crate", "wood", 3, (0.611, 0.063, 0, 0.009, 0.192, 16), (0.611, 0.175, 0, 0.009, 0.192, 16))
    p.dab("housing", "burner", "coat", 4, (0.207, 0.183, 0), (0.117, 0.12, 0.097))
    p.cloud("controller", "burner", "box", 6, (0.155, 0.287, 0, 0.06, 0.065, 16), (0.155, 0.366, 0, 0.06, 0.065, 16))
    p.branch("motor", "burner", "metal", 5, (0.16, 0.173, 0.077, 0.055), (0.16, 0.173, 0.182, 0.055))
    p.branch("tube", "burner", "tube", 6, (0.3, 0.193, 0, 0.044), (0.51, 0.193, 0, 0.044))
    p.cloud("flange", "burner", "flange", 7, (0.356, 0.108, 0, 0.004, 0.085, 16), (0.356, 0.278, 0, 0.004, 0.085, 16))
    p.cloud("shutter", "air-damper", "coat", 5, (0.0825, 0.143, 0, 0.0075, 0.055, 16), (0.0825, 0.233, 0, 0.0075, 0.055, 16))
    p.branch("hose-minus-0p115", "hoses", "hose", 6, (0.16, 0.11, -0.115, 0.008), (0.52, 0.077, -0.115, 0.008))
    p.branch("hose-minus-0p137", "hoses", "hose", 6, (0.16, 0.11, -0.137, 0.008), (0.52, 0.077, -0.137, 0.008))
    p.cloud("spark-box", "burner", "box", 6, (0.275, 0.29, 0, 0.04, 0.05, 16), (0.275, 0.343, 0, 0.04, 0.05, 16))
    p.cloud("plug", "burner", "metal", 7, (0.16, 0.308, -0.087, 0.015, 0.022, 16), (0.16, 0.348, -0.087, 0.015, 0.022, 16))


def scale200(p):
    p.cloud("skid-minus-0p21", "crate", "wood", 1, (0.31, 0, -0.1725, 0.31, 0.0375, 16), (0.31, 0.045, -0.1725, 0.31, 0.0375, 16))
    p.cloud("skid-0p135", "crate", "wood", 1, (0.31, 0, 0.1725, 0.31, 0.0375, 16), (0.31, 0.045, 0.1725, 0.31, 0.0375, 16))
    p.cloud("boards", "crate", "wood", 2, (0.31, 0.045, 0, 0.31, 0.21, 16), (0.31, 0.063, 0, 0.31, 0.21, 16))
    p.cloud("wall-minus-0p21", "crate", "wood", 3, (0.31, 0.063, -0.201, 0.31, 0.009, 16), (0.31, 0.175, -0.201, 0.31, 0.009, 16))
    p.cloud("wall-0p192", "crate", "wood", 3, (0.31, 0.063, 0.201, 0.31, 0.009, 16), (0.31, 0.175, 0.201, 0.31, 0.009, 16))
    p.cloud("end-0", "crate", "wood", 3, (0.009, 0.063, 0, 0.009, 0.192, 16), (0.009, 0.175, 0, 0.009, 0.192, 16))
    p.cloud("end-0p602", "crate", "wood", 3, (0.611, 0.063, 0, 0.009, 0.192, 16), (0.611, 0.175, 0, 0.009, 0.192, 16))
    p.dab("housing", "burner", "coat", 4, (0.207, 0.183, 0), (0.117, 0.12, 0.097))
    p.cloud("controller", "burner", "box", 6, (0.155, 0.287, 0, 0.06, 0.065, 16), (0.155, 0.366, 0, 0.06, 0.065, 16))
    p.branch("motor", "burner", "metal", 5, (0.16, 0.173, 0.077, 0.055), (0.16, 0.173, 0.182, 0.055))
    p.branch("tube", "burner", "tube", 6, (0.3, 0.193, 0, 0.044), (0.51, 0.193, 0, 0.044))
    p.cloud("flange", "burner", "flange", 7, (0.356, 0.108, 0, 0.004, 0.085, 16), (0.356, 0.278, 0, 0.004, 0.085, 16))
    p.cloud("shutter", "air-damper", "coat", 5, (0.0825, 0.143, 0, 0.0075, 0.055, 16), (0.0825, 0.233, 0, 0.0075, 0.055, 16))
    p.branch("hose-minus-0p115", "hoses", "hose", 6, (0.16, 0.11, -0.115, 0.008), (0.52, 0.077, -0.115, 0.008))
    p.branch("hose-minus-0p137", "hoses", "hose", 6, (0.16, 0.11, -0.137, 0.008), (0.52, 0.077, -0.137, 0.008))
    p.cloud("spark-box", "burner", "box", 6, (0.275, 0.29, 0, 0.04, 0.05, 16), (0.275, 0.343, 0, 0.04, 0.05, 16))


def scale500(p):
    p.cloud("skid-minus-0p21", "crate", "wood", 1, (0.31, 0, -0.1725, 0.31, 0.0375, 16), (0.31, 0.045, -0.1725, 0.31, 0.0375, 16))
    p.cloud("skid-0p135", "crate", "wood", 1, (0.31, 0, 0.1725, 0.31, 0.0375, 16), (0.31, 0.045, 0.1725, 0.31, 0.0375, 16))
    p.cloud("boards", "crate", "wood", 2, (0.31, 0.045, 0, 0.31, 0.21, 16), (0.31, 0.063, 0, 0.31, 0.21, 16))
    p.cloud("wall-minus-0p21", "crate", "wood", 3, (0.31, 0.063, -0.201, 0.31, 0.009, 16), (0.31, 0.175, -0.201, 0.31, 0.009, 16))
    p.cloud("wall-0p192", "crate", "wood", 3, (0.31, 0.063, 0.201, 0.31, 0.009, 16), (0.31, 0.175, 0.201, 0.31, 0.009, 16))
    p.cloud("end-0", "crate", "wood", 3, (0.009, 0.063, 0, 0.009, 0.192, 16), (0.009, 0.175, 0, 0.009, 0.192, 16))
    p.cloud("end-0p602", "crate", "wood", 3, (0.611, 0.063, 0, 0.009, 0.192, 16), (0.611, 0.175, 0, 0.009, 0.192, 16))
    p.dab("housing", "burner", "coat", 4, (0.207, 0.183, 0), (0.117, 0.12, 0.097))
    p.cloud("controller", "burner", "box", 6, (0.155, 0.287, 0, 0.06, 0.065, 16), (0.155, 0.366, 0, 0.06, 0.065, 16))
    p.branch("motor", "burner", "metal", 5, (0.16, 0.173, 0.077, 0.055), (0.16, 0.173, 0.182, 0.055))
    p.branch("tube", "burner", "tube", 6, (0.3, 0.193, 0, 0.044), (0.51, 0.193, 0, 0.044))
    p.cloud("flange", "burner", "flange", 7, (0.356, 0.108, 0, 0.004, 0.085, 16), (0.356, 0.278, 0, 0.004, 0.085, 16))
    p.cloud("shutter", "air-damper", "coat", 5, (0.0825, 0.143, 0, 0.0075, 0.055, 16), (0.0825, 0.233, 0, 0.0075, 0.055, 16))
    p.branch("hose-minus-0p115", "hoses", "hose", 6, (0.16, 0.11, -0.115, 0.008), (0.52, 0.077, -0.115, 0.008))
    p.branch("hose-minus-0p137", "hoses", "hose", 6, (0.16, 0.11, -0.137, 0.008), (0.52, 0.077, -0.137, 0.008))


draw("🧱️components/used-forced-draught-oil-burner", "crate", PALETTE, [["Compact oil burner in a shallow pine crate","Kleiner Ölbrenner in flacher Kiefernkiste"],["Blast tube projects from the cast housing","Flammrohr ragt aus dem Gussgehäuse"]], [
    (50, scale50, [0.31,0,0.31,0.21,0.006], ["Separate motor and oil hoses","Separater Motor und Ölschläuche"], ["Small ignition fittings","Kleine Zündanschlüsse"]),
    (100, scale100, [0.31,0,0.31,0.21,0.006], ["Flange and blast tube","Flansch und Flammrohr"], ["Small ignition fittings","Kleine Zündanschlüsse"]),
    (200, scale200, [0.31,0,0.31,0.21,0.006], ["Cased motor and nozzle","Motor und Düsenrohr"], ["Small ignition fittings","Kleine Zündanschlüsse"]),
    (500, scale500, [0.31,0,0.31,0.21,0.006], ["Burner in a shallow tray","Brenner in flacher Wanne"], ["Small ignition fittings","Kleine Zündanschlüsse"]),
])
