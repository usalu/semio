"""🎨 Open service face of a brine heat pump."""
from garden import draw

PALETTE = {
    "wood": ("softwood", "yellow-ochre-pale", .8),
    "coat": ("painted-steel", "paper", .8),
    "rack": ("galvanised-steel", "neutral-tint-pale", .8),
    "comp": ("compressor-steel", "neutral-tint", .8),
    "pipe": ("copper", "burnt-sienna", .8),
    "ins": ("armaflex", "graphite", .8),
}


def scale50(p):
    p.cloud("sleeper-minus-0p35", "pallet", "wood", 1, (-0.35, 0, 0, 0.05, 0.3, 16), (-0.35, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("sleeper-0", "pallet", "wood", 1, (0, 0, 0, 0.05, 0.3, 16), (0, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("sleeper-0p35", "pallet", "wood", 1, (0.35, 0, 0, 0.05, 0.3, 16), (0.35, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("boards", "pallet", "wood", 2, (0, 0.1, 0, 0.4, 0.3, 16), (0, 0.144, 0, 0.4, 0.3, 16))
    p.cloud("base", "unit", "rack", 3, (0, 0.144, 0, 0.35, 0.3, 16), (0, 0.233, 0, 0.35, 0.3, 16))
    p.cloud("cheek-minus-0p3", "unit", "coat", 4, (0, 0.229, -0.29, 0.35, 0.01, 16), (0, 1.293, -0.29, 0.35, 0.01, 16))
    p.cloud("cheek-0p28", "unit", "coat", 4, (0, 0.229, 0.29, 0.35, 0.01, 16), (0, 1.293, 0.29, 0.35, 0.01, 16))
    p.cloud("back", "unit", "coat", 3, (-0.3395, 0.229, 0, 0.0105, 0.29, 16), (-0.3395, 1.293, 0, 0.0105, 0.29, 16))
    p.cloud("roof", "unit", "coat", 5, (0, 1.273, 0, 0.35, 0.3, 16), (0, 1.294, 0, 0.35, 0.3, 16))
    p.cloud("compressor", "unit", "comp", 5, (0.1, 0.265, -0.129, 0.09, 0.09), (0.1, 0.35, -0.129, 0.12, 0.12), (0.1, 0.6, -0.129, 0.12, 0.12), (0.1, 0.668, -0.129, 0.058, 0.058))
    p.cloud("exchanger", "unit", "ins", 4, (-0.2, 0.29, 0.199, 0.1, 0.05, 16), (-0.2, 0.81, 0.199, 0.1, 0.05, 16))
    p.branch("union-minus-0p26-0p2", "unit", "pipe", 6, (-0.26, 1.294, -0.2, 0.021), (-0.26, 1.42, -0.2, 0.022))
    p.branch("union-minus-0p260p2", "unit", "ins", 6, (-0.26, 1.294, 0.2, 0.021), (-0.26, 1.42, 0.2, 0.022))
    p.branch("union-minus-0p14-0p2", "unit", "pipe", 6, (-0.14, 1.294, -0.2, 0.021), (-0.14, 1.42, -0.2, 0.022))
    p.branch("union-minus-0p140p2", "unit", "ins", 6, (-0.14, 1.294, 0.2, 0.021), (-0.14, 1.42, 0.2, 0.022))
    p.branch("pipe-0", "unit", "pipe", 6, (-0.1, 0.72, 0.19, 0.011), (-0.1, 1.27, 0.19, 0.011))
    p.branch("pipe-1", "unit", "pipe", 6, (-0.055, 0.72, 0.19, 0.011), (-0.055, 1.27, 0.19, 0.011))
    p.branch("pipe-2", "unit", "pipe", 6, (-0.01, 0.72, 0.19, 0.011), (-0.01, 1.27, 0.19, 0.011))
    p.branch("pipe-3", "unit", "pipe", 6, (0.035, 0.72, 0.19, 0.011), (0.035, 1.27, 0.19, 0.011))


def scale100(p):
    p.cloud("sleeper-minus-0p35", "pallet", "wood", 1, (-0.35, 0, 0, 0.05, 0.3, 16), (-0.35, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("sleeper-0", "pallet", "wood", 1, (0, 0, 0, 0.05, 0.3, 16), (0, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("sleeper-0p35", "pallet", "wood", 1, (0.35, 0, 0, 0.05, 0.3, 16), (0.35, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("boards", "pallet", "wood", 2, (0, 0.1, 0, 0.4, 0.3, 16), (0, 0.144, 0, 0.4, 0.3, 16))
    p.cloud("base", "unit", "rack", 3, (0, 0.144, 0, 0.35, 0.3, 16), (0, 0.233, 0, 0.35, 0.3, 16))
    p.cloud("cheek-minus-0p3", "unit", "coat", 4, (0, 0.229, -0.29, 0.35, 0.01, 16), (0, 1.293, -0.29, 0.35, 0.01, 16))
    p.cloud("cheek-0p28", "unit", "coat", 4, (0, 0.229, 0.29, 0.35, 0.01, 16), (0, 1.293, 0.29, 0.35, 0.01, 16))
    p.cloud("back", "unit", "coat", 3, (-0.3395, 0.229, 0, 0.0105, 0.29, 16), (-0.3395, 1.293, 0, 0.0105, 0.29, 16))
    p.cloud("roof", "unit", "coat", 5, (0, 1.273, 0, 0.35, 0.3, 16), (0, 1.294, 0, 0.35, 0.3, 16))
    p.cloud("compressor", "unit", "comp", 5, (0.1, 0.265, -0.129, 0.09, 0.09), (0.1, 0.35, -0.129, 0.12, 0.12), (0.1, 0.6, -0.129, 0.12, 0.12), (0.1, 0.668, -0.129, 0.058, 0.058))
    p.cloud("exchanger", "unit", "ins", 4, (-0.2, 0.29, 0.199, 0.1, 0.05, 16), (-0.2, 0.81, 0.199, 0.1, 0.05, 16))
    p.branch("union-minus-0p26-0p2", "unit", "pipe", 6, (-0.26, 1.294, -0.2, 0.021), (-0.26, 1.42, -0.2, 0.022))
    p.branch("union-minus-0p260p2", "unit", "ins", 6, (-0.26, 1.294, 0.2, 0.021), (-0.26, 1.42, 0.2, 0.022))
    p.branch("union-minus-0p14-0p2", "unit", "pipe", 6, (-0.14, 1.294, -0.2, 0.021), (-0.14, 1.42, -0.2, 0.022))
    p.branch("union-minus-0p140p2", "unit", "ins", 6, (-0.14, 1.294, 0.2, 0.021), (-0.14, 1.42, 0.2, 0.022))
    p.branch("pipe-0", "unit", "pipe", 6, (-0.1, 0.72, 0.19, 0.011), (-0.1, 1.27, 0.19, 0.011))
    p.branch("pipe-1", "unit", "pipe", 6, (-0.055, 0.72, 0.19, 0.011), (-0.055, 1.27, 0.19, 0.011))
    p.branch("pipe-2", "unit", "pipe", 6, (-0.01, 0.72, 0.19, 0.011), (-0.01, 1.27, 0.19, 0.011))


def scale200(p):
    p.cloud("sleeper-minus-0p35", "pallet", "wood", 1, (-0.35, 0, 0, 0.05, 0.3, 16), (-0.35, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("sleeper-0", "pallet", "wood", 1, (0, 0, 0, 0.05, 0.3, 16), (0, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("sleeper-0p35", "pallet", "wood", 1, (0.35, 0, 0, 0.05, 0.3, 16), (0.35, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("boards", "pallet", "wood", 2, (0, 0.1, 0, 0.4, 0.3, 16), (0, 0.144, 0, 0.4, 0.3, 16))
    p.cloud("base", "unit", "rack", 3, (0, 0.144, 0, 0.35, 0.3, 16), (0, 0.233, 0, 0.35, 0.3, 16))
    p.cloud("cheek-minus-0p3", "unit", "coat", 4, (0, 0.229, -0.29, 0.35, 0.01, 16), (0, 1.293, -0.29, 0.35, 0.01, 16))
    p.cloud("cheek-0p28", "unit", "coat", 4, (0, 0.229, 0.29, 0.35, 0.01, 16), (0, 1.293, 0.29, 0.35, 0.01, 16))
    p.cloud("back", "unit", "coat", 3, (-0.3395, 0.229, 0, 0.0105, 0.29, 16), (-0.3395, 1.293, 0, 0.0105, 0.29, 16))
    p.cloud("roof", "unit", "coat", 5, (0, 1.273, 0, 0.35, 0.3, 16), (0, 1.294, 0, 0.35, 0.3, 16))
    p.cloud("compressor", "unit", "comp", 5, (0.1, 0.265, -0.129, 0.09, 0.09), (0.1, 0.35, -0.129, 0.12, 0.12), (0.1, 0.6, -0.129, 0.12, 0.12), (0.1, 0.668, -0.129, 0.058, 0.058))
    p.cloud("exchanger", "unit", "ins", 4, (-0.2, 0.29, 0.199, 0.1, 0.05, 16), (-0.2, 0.81, 0.199, 0.1, 0.05, 16))
    p.branch("union-minus-0p26-0p2", "unit", "pipe", 6, (-0.26, 1.294, -0.2, 0.021), (-0.26, 1.42, -0.2, 0.022))
    p.branch("union-minus-0p260p2", "unit", "ins", 6, (-0.26, 1.294, 0.2, 0.021), (-0.26, 1.42, 0.2, 0.022))
    p.branch("union-minus-0p14-0p2", "unit", "pipe", 6, (-0.14, 1.294, -0.2, 0.021), (-0.14, 1.42, -0.2, 0.022))
    p.branch("union-minus-0p140p2", "unit", "ins", 6, (-0.14, 1.294, 0.2, 0.021), (-0.14, 1.42, 0.2, 0.022))
    p.branch("pipe-0", "unit", "pipe", 6, (-0.1, 0.72, 0.19, 0.011), (-0.1, 1.27, 0.19, 0.011))
    p.branch("pipe-1", "unit", "pipe", 6, (-0.055, 0.72, 0.19, 0.011), (-0.055, 1.27, 0.19, 0.011))


def scale500(p):
    p.cloud("sleeper-minus-0p35", "pallet", "wood", 1, (-0.35, 0, 0, 0.05, 0.3, 16), (-0.35, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("sleeper-0", "pallet", "wood", 1, (0, 0, 0, 0.05, 0.3, 16), (0, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("sleeper-0p35", "pallet", "wood", 1, (0.35, 0, 0, 0.05, 0.3, 16), (0.35, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("boards", "pallet", "wood", 2, (0, 0.1, 0, 0.4, 0.3, 16), (0, 0.144, 0, 0.4, 0.3, 16))
    p.cloud("base", "unit", "rack", 3, (0, 0.144, 0, 0.35, 0.3, 16), (0, 0.233, 0, 0.35, 0.3, 16))
    p.cloud("cheek-minus-0p3", "unit", "coat", 4, (0, 0.229, -0.29, 0.35, 0.01, 16), (0, 1.293, -0.29, 0.35, 0.01, 16))
    p.cloud("cheek-0p28", "unit", "coat", 4, (0, 0.229, 0.29, 0.35, 0.01, 16), (0, 1.293, 0.29, 0.35, 0.01, 16))
    p.cloud("back", "unit", "coat", 3, (-0.3395, 0.229, 0, 0.0105, 0.29, 16), (-0.3395, 1.293, 0, 0.0105, 0.29, 16))
    p.cloud("roof", "unit", "coat", 5, (0, 1.273, 0, 0.35, 0.3, 16), (0, 1.294, 0, 0.35, 0.3, 16))
    p.cloud("compressor", "unit", "comp", 5, (0.1, 0.265, -0.129, 0.09, 0.09), (0.1, 0.35, -0.129, 0.12, 0.12), (0.1, 0.6, -0.129, 0.12, 0.12), (0.1, 0.668, -0.129, 0.058, 0.058))
    p.cloud("exchanger", "unit", "ins", 4, (-0.2, 0.29, 0.199, 0.1, 0.05, 16), (-0.2, 0.81, 0.199, 0.1, 0.05, 16))
    p.branch("union-minus-0p26-0p2", "unit", "pipe", 6, (-0.26, 1.294, -0.2, 0.021), (-0.26, 1.42, -0.2, 0.022))
    p.branch("union-minus-0p260p2", "unit", "ins", 6, (-0.26, 1.294, 0.2, 0.021), (-0.26, 1.42, 0.2, 0.022))
    p.branch("union-minus-0p14-0p2", "unit", "pipe", 6, (-0.14, 1.294, -0.2, 0.021), (-0.14, 1.42, -0.2, 0.022))
    p.branch("union-minus-0p140p2", "unit", "ins", 6, (-0.14, 1.294, 0.2, 0.021), (-0.14, 1.42, 0.2, 0.022))
    p.branch("pipe-0", "unit", "pipe", 6, (-0.1, 0.72, 0.19, 0.011), (-0.1, 1.27, 0.19, 0.011))


draw("🧱️components/used-brine-water-heat-pump", "pallet", PALETTE, [["Open service face of a brine heat pump","Offene Wartungsseite einer Solewärmepumpe"],["Compressor below four capped roof connections","Verdichter unter vier gekappten Dachanschlüssen"]], [
    (50, scale50, [0,0,0.4,0.3,0.008], ["Copper pipe returns and open cabinet","Kupferrückläufe und offener Schrank"], ["Small wiring and terminal screws","Kleine Leitungen und Klemmschrauben"]),
    (100, scale100, [0,0,0.4,0.3,0.008], ["Compressor vessel and paired exchangers","Verdichter und zwei Tauscher"], ["Small wiring and terminal screws","Kleine Leitungen und Klemmschrauben"]),
    (200, scale200, [0,0,0.4,0.3,0.008], ["Service opening and roof stubs","Wartungsöffnung und Dachstutzen"], ["Small wiring and terminal screws","Kleine Leitungen und Klemmschrauben"]),
    (500, scale500, [0,0,0.4,0.3,0.008], ["Plant enclosure on pallet","Gerätegehäuse auf Palette"], ["Small wiring and terminal screws","Kleine Leitungen und Klemmschrauben"]),
])
