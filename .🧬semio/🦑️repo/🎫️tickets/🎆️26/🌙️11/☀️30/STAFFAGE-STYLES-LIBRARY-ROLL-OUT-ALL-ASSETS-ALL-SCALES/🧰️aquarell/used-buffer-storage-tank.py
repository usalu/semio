"""🎨 Buffer vessel beside its rolled insulation."""
from garden import draw

PALETTE = {
    "wall": ("primed-steel", "ultramarine-pale", .8),
    "plug": ("galvanised-iron", "neutral-tint", .8),
    "roll": ("fleece-jacket", "yellow-ochre-pale", .8),
    "band": ("polyester-strap", "sap-green", .8),
    "foot": ("spruce-weathered", "burnt-sienna-pale", .8),
}


def scale50(p):
    p.cloud("bearer-a", "bearer-a", "foot", 1, (0.6, 0, 0, 0.05, 0.4, 16), (0.6, 0.14, 0, 0.05, 0.4, 16))
    p.cloud("bearer-b", "bearer-b", "foot", 1, (1.4, 0, 0, 0.05, 0.4, 16), (1.4, 0.14, 0, 0.05, 0.4, 16))
    p.branch("vessel", "tank", "wall", 4, (0.1, 0.493, 0, 0.21), (0.24, 0.493, 0, 0.391), (1.65, 0.493, 0, 0.391), (1.8, 0.493, 0, 0.21))
    p.cloud("feet-minus-0p24", "tank", "wall", 4, (0.08, 0.6, -0.24, 0.08, 0.032, 16), (0.08, 0.65, -0.24, 0.08, 0.032, 16))
    p.cloud("feet-0", "tank", "wall", 4, (0.08, 0.19, 0, 0.08, 0.032, 16), (0.08, 0.23, 0, 0.08, 0.032, 16))
    p.cloud("feet-0p24", "tank", "wall", 4, (0.08, 0.6, 0.24, 0.08, 0.032, 16), (0.08, 0.65, 0.24, 0.08, 0.032, 16))
    p.branch("blanket", "jacket-roll", "roll", 3, (0.075, 0.29, 0.801, 0.286), (1.725, 0.29, 0.801, 0.286))
    p.branch("strap-0p4", "jacket-roll", "band", 4, (0.38, 0.29, 0.801, 0.293), (0.42, 0.29, 0.801, 0.293))
    p.branch("strap-1p42", "jacket-roll", "band", 4, (1.4, 0.29, 0.801, 0.293), (1.44, 0.29, 0.801, 0.293))
    p.branch("plug-0p3-0p44", "tank", "plug", 6, (0.3, 0.493, -0.375, 0.024), (0.3, 0.493, -0.44, 0.026))
    p.branch("plug-0p30p44", "tank", "plug", 6, (0.3, 0.493, 0.375, 0.024), (0.3, 0.493, 0.44, 0.026))
    p.branch("plug-0p7-0p44", "tank", "plug", 6, (0.7, 0.493, -0.375, 0.024), (0.7, 0.493, -0.44, 0.026))
    p.branch("plug-0p70p44", "tank", "plug", 6, (0.7, 0.493, 0.375, 0.024), (0.7, 0.493, 0.44, 0.026))
    p.branch("plug-1p15-0p44", "tank", "plug", 6, (1.15, 0.493, -0.375, 0.024), (1.15, 0.493, -0.44, 0.026))
    p.branch("plug-1p150p44", "tank", "plug", 6, (1.15, 0.493, 0.375, 0.024), (1.15, 0.493, 0.44, 0.026))
    p.branch("plug-1p55-0p44", "tank", "plug", 6, (1.55, 0.493, -0.375, 0.024), (1.55, 0.493, -0.44, 0.026))
    p.branch("plug-1p550p44", "tank", "plug", 6, (1.55, 0.493, 0.375, 0.024), (1.55, 0.493, 0.44, 0.026))


def scale100(p):
    p.cloud("bearer-a", "bearer-a", "foot", 1, (0.6, 0, 0, 0.05, 0.4, 16), (0.6, 0.14, 0, 0.05, 0.4, 16))
    p.cloud("bearer-b", "bearer-b", "foot", 1, (1.4, 0, 0, 0.05, 0.4, 16), (1.4, 0.14, 0, 0.05, 0.4, 16))
    p.branch("vessel", "tank", "wall", 4, (0.1, 0.493, 0, 0.21), (0.24, 0.493, 0, 0.391), (1.65, 0.493, 0, 0.391), (1.8, 0.493, 0, 0.21))
    p.cloud("feet-minus-0p24", "tank", "wall", 4, (0.08, 0.6, -0.24, 0.08, 0.032, 16), (0.08, 0.65, -0.24, 0.08, 0.032, 16))
    p.cloud("feet-0", "tank", "wall", 4, (0.08, 0.19, 0, 0.08, 0.032, 16), (0.08, 0.23, 0, 0.08, 0.032, 16))
    p.cloud("feet-0p24", "tank", "wall", 4, (0.08, 0.6, 0.24, 0.08, 0.032, 16), (0.08, 0.65, 0.24, 0.08, 0.032, 16))
    p.branch("blanket", "jacket-roll", "roll", 3, (0.075, 0.29, 0.801, 0.286), (1.725, 0.29, 0.801, 0.286))
    p.branch("strap-0p4", "jacket-roll", "band", 4, (0.38, 0.29, 0.801, 0.293), (0.42, 0.29, 0.801, 0.293))
    p.branch("strap-1p42", "jacket-roll", "band", 4, (1.4, 0.29, 0.801, 0.293), (1.44, 0.29, 0.801, 0.293))
    p.branch("plug-0p3-0p44", "tank", "plug", 6, (0.3, 0.493, -0.375, 0.024), (0.3, 0.493, -0.44, 0.026))
    p.branch("plug-0p30p44", "tank", "plug", 6, (0.3, 0.493, 0.375, 0.024), (0.3, 0.493, 0.44, 0.026))
    p.branch("plug-0p7-0p44", "tank", "plug", 6, (0.7, 0.493, -0.375, 0.024), (0.7, 0.493, -0.44, 0.026))
    p.branch("plug-0p70p44", "tank", "plug", 6, (0.7, 0.493, 0.375, 0.024), (0.7, 0.493, 0.44, 0.026))
    p.branch("plug-1p15-0p44", "tank", "plug", 6, (1.15, 0.493, -0.375, 0.024), (1.15, 0.493, -0.44, 0.026))
    p.branch("plug-1p150p44", "tank", "plug", 6, (1.15, 0.493, 0.375, 0.024), (1.15, 0.493, 0.44, 0.026))


def scale200(p):
    p.cloud("bearer-a", "bearer-a", "foot", 1, (0.6, 0, 0, 0.05, 0.4, 16), (0.6, 0.14, 0, 0.05, 0.4, 16))
    p.cloud("bearer-b", "bearer-b", "foot", 1, (1.4, 0, 0, 0.05, 0.4, 16), (1.4, 0.14, 0, 0.05, 0.4, 16))
    p.branch("vessel", "tank", "wall", 4, (0.1, 0.493, 0, 0.21), (0.24, 0.493, 0, 0.391), (1.65, 0.493, 0, 0.391), (1.8, 0.493, 0, 0.21))
    p.cloud("feet-minus-0p24", "tank", "wall", 4, (0.08, 0.6, -0.24, 0.08, 0.032, 16), (0.08, 0.65, -0.24, 0.08, 0.032, 16))
    p.cloud("feet-0", "tank", "wall", 4, (0.08, 0.19, 0, 0.08, 0.032, 16), (0.08, 0.23, 0, 0.08, 0.032, 16))
    p.cloud("feet-0p24", "tank", "wall", 4, (0.08, 0.6, 0.24, 0.08, 0.032, 16), (0.08, 0.65, 0.24, 0.08, 0.032, 16))
    p.branch("blanket", "jacket-roll", "roll", 3, (0.075, 0.29, 0.801, 0.286), (1.725, 0.29, 0.801, 0.286))
    p.branch("strap-0p4", "jacket-roll", "band", 4, (0.38, 0.29, 0.801, 0.293), (0.42, 0.29, 0.801, 0.293))
    p.branch("strap-1p42", "jacket-roll", "band", 4, (1.4, 0.29, 0.801, 0.293), (1.44, 0.29, 0.801, 0.293))
    p.branch("plug-0p3-0p44", "tank", "plug", 6, (0.3, 0.493, -0.375, 0.024), (0.3, 0.493, -0.44, 0.026))
    p.branch("plug-0p30p44", "tank", "plug", 6, (0.3, 0.493, 0.375, 0.024), (0.3, 0.493, 0.44, 0.026))
    p.branch("plug-0p7-0p44", "tank", "plug", 6, (0.7, 0.493, -0.375, 0.024), (0.7, 0.493, -0.44, 0.026))
    p.branch("plug-0p70p44", "tank", "plug", 6, (0.7, 0.493, 0.375, 0.024), (0.7, 0.493, 0.44, 0.026))


def scale500(p):
    p.cloud("bearer-a", "bearer-a", "foot", 1, (0.6, 0, 0, 0.05, 0.4, 16), (0.6, 0.14, 0, 0.05, 0.4, 16))
    p.cloud("bearer-b", "bearer-b", "foot", 1, (1.4, 0, 0, 0.05, 0.4, 16), (1.4, 0.14, 0, 0.05, 0.4, 16))
    p.branch("vessel", "tank", "wall", 4, (0.1, 0.493, 0, 0.21), (0.24, 0.493, 0, 0.391), (1.65, 0.493, 0, 0.391), (1.8, 0.493, 0, 0.21))
    p.cloud("feet-minus-0p24", "tank", "wall", 4, (0.08, 0.6, -0.24, 0.08, 0.032, 16), (0.08, 0.65, -0.24, 0.08, 0.032, 16))
    p.cloud("feet-0", "tank", "wall", 4, (0.08, 0.19, 0, 0.08, 0.032, 16), (0.08, 0.23, 0, 0.08, 0.032, 16))
    p.cloud("feet-0p24", "tank", "wall", 4, (0.08, 0.6, 0.24, 0.08, 0.032, 16), (0.08, 0.65, 0.24, 0.08, 0.032, 16))
    p.branch("blanket", "jacket-roll", "roll", 3, (0.075, 0.29, 0.801, 0.286), (1.725, 0.29, 0.801, 0.286))
    p.branch("strap-0p4", "jacket-roll", "band", 4, (0.38, 0.29, 0.801, 0.293), (0.42, 0.29, 0.801, 0.293))
    p.branch("strap-1p42", "jacket-roll", "band", 4, (1.4, 0.29, 0.801, 0.293), (1.44, 0.29, 0.801, 0.293))
    p.branch("plug-0p3-0p44", "tank", "plug", 6, (0.3, 0.493, -0.375, 0.024), (0.3, 0.493, -0.44, 0.026))
    p.branch("plug-0p30p44", "tank", "plug", 6, (0.3, 0.493, 0.375, 0.024), (0.3, 0.493, 0.44, 0.026))


draw("🧱️components/used-buffer-storage-tank", "tank", PALETTE, [["Buffer vessel beside its rolled insulation","Pufferspeicher neben seiner aufgerollten Dämmung"],["Two parallel cylinders of unequal diameters","Zwei parallele Zylinder unterschiedlicher Durchmesser"]], [
    (50, scale50, [0.9,0.32,0.9,0.78,0.01], ["Domed tank with sleeve plugs","Gewölbter Tank mit Muffenstopfen"], ["Fine weld seams","Feine Schweißnähte"]),
    (100, scale100, [0.9,0.32,0.9,0.78,0.01], ["Shell connections and jacket bands","Tankanschlüsse und Mantelgurte"], ["Fine weld seams","Feine Schweißnähte"]),
    (200, scale200, [0.9,0.32,0.9,0.78,0.01], ["Paired cylinders on bearers","Zylinderpaar auf Hölzern"], ["Fine weld seams","Feine Schweißnähte"]),
    (500, scale500, [0.9,0.32,0.9,0.78,0.01], ["Blue shell and bedding roll","Blaue Hülle und Dämmrolle"], ["Fine weld seams","Feine Schweißnähte"]),
])
