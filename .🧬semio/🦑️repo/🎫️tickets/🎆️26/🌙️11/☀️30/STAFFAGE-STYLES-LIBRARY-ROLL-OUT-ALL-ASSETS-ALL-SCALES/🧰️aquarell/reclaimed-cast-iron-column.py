"""🎨 Laid cast iron column."""
from garden import draw

PALETTE = {
    "iron": ("cast-iron-painted", "sap-green-pale", .8),
    "rust": ("cast-iron-rusted", "burnt-sienna", .8),
    "timber": ("softwood", "yellow-ochre", .8),
    "sling": ("polyester-sling", "alizarin", .8),
}


def scale50(p):
    p.cloud("sole", "column", "rust", 4, (0.0115, 0.036, 0, 0.0185, 0.18, 16), (0.0115, 0.396, 0, 0.0185, 0.18, 16))
    p.branch("foot", "column", "rust", 4, (0.03, 0.216, 0, 0.135), (0.15, 0.216, 0, 0.087))
    p.branch("shaft", "column", "iron", 5, (0.15, 0.216, 0, 0.086), (3.07, 0.216, 0, 0.078))
    p.branch("capital", "column", "iron", 6, (3.06, 0.216, 0, 0.079), (3.32, 0.216, 0, 0.14))
    p.cloud("cap", "column", "rust", 6, (3.355, 0.046, 0, 0.035, 0.17, 16), (3.355, 0.386, 0, 0.035, 0.17, 16))
    p.cloud("block-0", "cradle-a", "timber", 2, (0.55, 0, 0, 0.08, 0.35, 16), (0.55, 0.146, 0, 0.08, 0.35, 16))
    p.cloud("block-1", "cradle-b", "timber", 2, (2.85, 0, 0, 0.08, 0.35, 16), (2.85, 0.146, 0, 0.08, 0.35, 16))
    p.cloud("web-0", "sling-a", "sling", 7, (1.226, 0.292, 0.0005, 0.47, 0.0245, 16), (1.226, 0.315, 0.0005, 0.47, 0.0245, 16))
    p.cloud("web-1", "sling-b", "sling", 7, (2.172, 0.292, 0.0005, 0.47, 0.0245, 16), (2.172, 0.315, 0.0005, 0.47, 0.0245, 16))
    p.branch("collar-90", "column", "rust", 7, (0.09, 0.216, 0, 0.11), (0.116, 0.216, 0, 0.11))
    p.branch("collar-135", "column", "rust", 7, (0.135, 0.216, 0, 0.11), (0.161, 0.216, 0, 0.11))
    p.branch("collar-3100", "column", "rust", 7, (3.1, 0.216, 0, 0.136), (3.126, 0.216, 0, 0.136))
    p.branch("collar-3200", "column", "rust", 7, (3.2, 0.216, 0, 0.136), (3.226, 0.216, 0, 0.136))
    p.branch("collar-3275", "column", "rust", 7, (3.275, 0.216, 0, 0.136), (3.301, 0.216, 0, 0.136))


def scale100(p):
    p.cloud("sole", "column", "rust", 4, (0.0115, 0.036, 0, 0.0185, 0.18, 16), (0.0115, 0.396, 0, 0.0185, 0.18, 16))
    p.branch("foot", "column", "rust", 4, (0.03, 0.216, 0, 0.135), (0.15, 0.216, 0, 0.087))
    p.branch("shaft", "column", "iron", 5, (0.15, 0.216, 0, 0.086), (3.07, 0.216, 0, 0.078))
    p.branch("capital", "column", "iron", 6, (3.06, 0.216, 0, 0.079), (3.32, 0.216, 0, 0.14))
    p.cloud("cap", "column", "rust", 6, (3.355, 0.046, 0, 0.035, 0.17, 16), (3.355, 0.386, 0, 0.035, 0.17, 16))
    p.cloud("block-0", "cradle-a", "timber", 2, (0.55, 0, 0, 0.08, 0.35, 16), (0.55, 0.146, 0, 0.08, 0.35, 16))
    p.cloud("block-1", "cradle-b", "timber", 2, (2.85, 0, 0, 0.08, 0.35, 16), (2.85, 0.146, 0, 0.08, 0.35, 16))
    p.cloud("web-0", "sling-a", "sling", 7, (1.226, 0.292, 0.0005, 0.47, 0.0245, 16), (1.226, 0.315, 0.0005, 0.47, 0.0245, 16))
    p.cloud("web-1", "sling-b", "sling", 7, (2.172, 0.292, 0.0005, 0.47, 0.0245, 16), (2.172, 0.315, 0.0005, 0.47, 0.0245, 16))
    p.branch("collar-120", "column", "rust", 7, (0.12, 0.216, 0, 0.11), (0.146, 0.216, 0, 0.11))
    p.branch("collar-3130", "column", "rust", 7, (3.13, 0.216, 0, 0.136), (3.156, 0.216, 0, 0.136))
    p.branch("collar-3270", "column", "rust", 7, (3.27, 0.216, 0, 0.136), (3.296, 0.216, 0, 0.136))


def scale200(p):
    p.cloud("sole", "column", "rust", 4, (0.0115, 0.036, 0, 0.0185, 0.18, 16), (0.0115, 0.396, 0, 0.0185, 0.18, 16))
    p.branch("foot", "column", "rust", 4, (0.03, 0.216, 0, 0.135), (0.15, 0.216, 0, 0.087))
    p.branch("shaft", "column", "iron", 5, (0.15, 0.216, 0, 0.086), (3.07, 0.216, 0, 0.078))
    p.branch("capital", "column", "iron", 6, (3.06, 0.216, 0, 0.079), (3.32, 0.216, 0, 0.14))
    p.cloud("cap", "column", "rust", 6, (3.355, 0.046, 0, 0.035, 0.17, 16), (3.355, 0.386, 0, 0.035, 0.17, 16))
    p.cloud("block-0", "cradle-a", "timber", 2, (0.55, 0, 0, 0.08, 0.35, 16), (0.55, 0.146, 0, 0.08, 0.35, 16))
    p.cloud("block-1", "cradle-b", "timber", 2, (2.85, 0, 0, 0.08, 0.35, 16), (2.85, 0.146, 0, 0.08, 0.35, 16))
    p.cloud("web-0", "sling-a", "sling", 7, (1.226, 0.292, 0.0005, 0.47, 0.0245, 16), (1.226, 0.315, 0.0005, 0.47, 0.0245, 16))
    p.cloud("web-1", "sling-b", "sling", 7, (2.172, 0.292, 0.0005, 0.47, 0.0245, 16), (2.172, 0.315, 0.0005, 0.47, 0.0245, 16))
    p.branch("collar-120", "column", "rust", 7, (0.12, 0.216, 0, 0.11), (0.146, 0.216, 0, 0.11))
    p.branch("collar-3250", "column", "rust", 7, (3.25, 0.216, 0, 0.136), (3.276, 0.216, 0, 0.136))


def scale500(p):
    p.cloud("sole", "column", "rust", 4, (0.0115, 0.036, 0, 0.0185, 0.18, 16), (0.0115, 0.396, 0, 0.0185, 0.18, 16))
    p.branch("foot", "column", "rust", 4, (0.03, 0.216, 0, 0.135), (0.15, 0.216, 0, 0.087))
    p.branch("shaft", "column", "iron", 5, (0.15, 0.216, 0, 0.086), (3.07, 0.216, 0, 0.078))
    p.branch("capital", "column", "iron", 6, (3.06, 0.216, 0, 0.079), (3.32, 0.216, 0, 0.14))
    p.cloud("cap", "column", "rust", 6, (3.355, 0.046, 0, 0.035, 0.17, 16), (3.355, 0.386, 0, 0.035, 0.17, 16))
    p.cloud("block-0", "cradle-a", "timber", 2, (0.55, 0, 0, 0.08, 0.35, 16), (0.55, 0.146, 0, 0.08, 0.35, 16))
    p.cloud("block-1", "cradle-b", "timber", 2, (2.85, 0, 0, 0.08, 0.35, 16), (2.85, 0.146, 0, 0.08, 0.35, 16))
    p.cloud("web-0", "sling-a", "sling", 7, (1.226, 0.292, 0.0005, 0.47, 0.0245, 16), (1.226, 0.315, 0.0005, 0.47, 0.0245, 16))
    p.cloud("web-1", "sling-b", "sling", 7, (2.172, 0.292, 0.0005, 0.47, 0.0245, 16), (2.172, 0.315, 0.0005, 0.47, 0.0245, 16))
    p.branch("collar-3270", "column", "rust", 7, (3.27, 0.216, 0, 0.136), (3.296, 0.216, 0, 0.136))


draw("🧱️components/reclaimed-cast-iron-column", "column", PALETTE, [["Laid cast iron column","Liegende Gusseisensäule"],["Moulded capital on a long painted shaft","Profiliertes Kapitell am langen Schaft"]], [
    (50, scale50, [1.7,0,1.71,0.36,0.009], ["Foot collars and casting seams","Fußringe und Gussnähte"], ["Small bolt stubs","Kleine Bolzenreste"]),
    (100, scale100, [1.7,0,1.71,0.36,0.009], ["Capital collars","Kapitellringe"], ["Small bolt stubs","Kleine Bolzenreste"]),
    (200, scale200, [1.7,0,1.71,0.36,0.009], ["Taper and square plates","Verjüngung und quadratische Platten"], ["Small bolt stubs","Kleine Bolzenreste"]),
    (500, scale500, [1.7,0,1.71,0.36,0.009], ["End plates and slings","Endplatten und Hebegurte"], ["Small bolt stubs","Kleine Bolzenreste"]),
])
