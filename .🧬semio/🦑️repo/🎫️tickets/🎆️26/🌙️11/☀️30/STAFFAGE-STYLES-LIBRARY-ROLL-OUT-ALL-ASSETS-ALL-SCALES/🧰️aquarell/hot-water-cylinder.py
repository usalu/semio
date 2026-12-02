"""🎨 Four insulated jacket courses show the tank stratification"""
from garden import draw

PALETTE = {
    "jacket": ("foam-jacket", "ultramarine-pale", .73),
    "warm": ("foam-jacket", "yellow-ochre-pale", .75),
    "cap": ("cap-plastic", "neutral-tint", .78),
    "brass": ("brass", "yellow-ochre", .82),
    "glass": ("window-glass", "paper", .88),
}


def scale50(p):
    p.cloud("base-ring", "base", "cap", 2, (0, 0, 0, 0.274, 0.274), (0, 0.027, 0, 0.293, 0.293), (0, 0.061, 0, 0.294, 0.294))
    p.cloud("jacket-4", "zone-4", "jacket", 3, (0, 0.06, 0, 0.294, 0.294), (0, 0.073, 0, 0.3, 0.3), (0, 0.38, 0, 0.3, 0.3), (0, 0.39, 0, 0.294, 0.294))
    p.cloud("jacket-3", "zone-3", "jacket", 3, (0, 0.39, 0, 0.294, 0.294), (0, 0.403, 0, 0.3, 0.3), (0, 0.71, 0, 0.3, 0.3), (0, 0.72, 0, 0.294, 0.294))
    p.cloud("jacket-2", "zone-2", "warm", 3, (0, 0.72, 0, 0.294, 0.294), (0, 0.733, 0, 0.3, 0.3), (0, 1.04, 0, 0.3, 0.3), (0, 1.05, 0, 0.294, 0.294))
    p.cloud("jacket-1", "zone-1", "warm", 3, (0, 1.05, 0, 0.294, 0.294), (0, 1.063, 0, 0.3, 0.3), (0, 1.37, 0, 0.3, 0.3), (0, 1.38, 0, 0.294, 0.294))
    p.cloud("domed-cap", "cap", "cap", 4, (0, 1.38, 0, 0.298, 0.298), (0, 1.409, 0, 0.29, 0.29), (0, 1.454, 0, 0.207, 0.207), (0, 1.48, 0, 0.074, 0.074))
    p.branch("port-1", "connections", "brass", 4, (-0.28512, 0.23, 0, 0.018), (-0.324, 0.23, 0, 0.018))
    p.branch("port-2", "connections", "brass", 4, (0.28512, 1.177, 0, 0.018), (0.324, 1.177, 0, 0.018))
    p.dab("thermometer", "zone-2", "glass", 6, (0, 0.885, -0.299), (0.041, 0.041, 0.011))
    p.branch("needle", "needle", "cap", 7, (0, 0.885, -0.311, 0.003), (0.022, 0.901, -0.311, 0.003))
    p.cloud("base-seal", "base", "brass", 4, (0, 0.056, 0, 0.296, 0.296), (0, 0.06, 0, 0.296, 0.296))


def scale100(p):
    p.cloud("base-ring", "base", "cap", 2, (0, 0, 0, 0.274, 0.274), (0, 0.027, 0, 0.293, 0.293), (0, 0.061, 0, 0.294, 0.294))
    p.cloud("jacket-4", "zone-4", "jacket", 3, (0, 0.06, 0, 0.294, 0.294), (0, 0.073, 0, 0.3, 0.3), (0, 0.38, 0, 0.3, 0.3), (0, 0.39, 0, 0.294, 0.294))
    p.cloud("jacket-3", "zone-3", "jacket", 3, (0, 0.39, 0, 0.294, 0.294), (0, 0.403, 0, 0.3, 0.3), (0, 0.71, 0, 0.3, 0.3), (0, 0.72, 0, 0.294, 0.294))
    p.cloud("jacket-2", "zone-2", "warm", 3, (0, 0.72, 0, 0.294, 0.294), (0, 0.733, 0, 0.3, 0.3), (0, 1.04, 0, 0.3, 0.3), (0, 1.05, 0, 0.294, 0.294))
    p.cloud("jacket-1", "zone-1", "warm", 3, (0, 1.05, 0, 0.294, 0.294), (0, 1.063, 0, 0.3, 0.3), (0, 1.37, 0, 0.3, 0.3), (0, 1.38, 0, 0.294, 0.294))
    p.cloud("domed-cap", "cap", "cap", 4, (0, 1.38, 0, 0.298, 0.298), (0, 1.409, 0, 0.29, 0.29), (0, 1.454, 0, 0.207, 0.207), (0, 1.48, 0, 0.074, 0.074))
    p.branch("port-1", "connections", "brass", 4, (-0.28512, 0.23, 0, 0.018), (-0.324, 0.23, 0, 0.018))
    p.branch("port-2", "connections", "brass", 4, (0.28512, 1.177, 0, 0.018), (0.324, 1.177, 0, 0.018))
    p.dab("thermometer", "zone-2", "glass", 6, (0, 0.885, -0.299), (0.041, 0.041, 0.011))
    p.branch("needle", "needle", "cap", 7, (0, 0.885, -0.311, 0.003), (0.022, 0.901, -0.311, 0.003))


def scale200(p):
    p.cloud("base-ring", "base", "cap", 2, (0, 0, 0, 0.274, 0.274), (0, 0.027, 0, 0.293, 0.293), (0, 0.061, 0, 0.294, 0.294))
    p.cloud("jacket-4", "zone-4", "jacket", 3, (0, 0.06, 0, 0.294, 0.294), (0, 0.073, 0, 0.3, 0.3), (0, 0.38, 0, 0.3, 0.3), (0, 0.39, 0, 0.294, 0.294))
    p.cloud("jacket-3", "zone-3", "jacket", 3, (0, 0.39, 0, 0.294, 0.294), (0, 0.403, 0, 0.3, 0.3), (0, 0.71, 0, 0.3, 0.3), (0, 0.72, 0, 0.294, 0.294))
    p.cloud("jacket-2", "zone-2", "warm", 3, (0, 0.72, 0, 0.294, 0.294), (0, 0.733, 0, 0.3, 0.3), (0, 1.04, 0, 0.3, 0.3), (0, 1.05, 0, 0.294, 0.294))
    p.cloud("jacket-1", "zone-1", "warm", 3, (0, 1.05, 0, 0.294, 0.294), (0, 1.063, 0, 0.3, 0.3), (0, 1.37, 0, 0.3, 0.3), (0, 1.38, 0, 0.294, 0.294))
    p.cloud("domed-cap", "cap", "cap", 4, (0, 1.38, 0, 0.298, 0.298), (0, 1.409, 0, 0.29, 0.29), (0, 1.454, 0, 0.207, 0.207), (0, 1.48, 0, 0.074, 0.074))
    p.branch("port-1", "connections", "brass", 4, (-0.28512, 0.23, 0, 0.018), (-0.324, 0.23, 0, 0.018))
    p.branch("port-2", "connections", "brass", 4, (0.28512, 1.177, 0, 0.018), (0.324, 1.177, 0, 0.018))
    p.dab("thermometer", "zone-2", "glass", 6, (0, 0.885, -0.299), (0.041, 0.041, 0.011))
    p.branch("needle", "needle", "cap", 7, (0, 0.885, -0.311, 0.003), (0.022, 0.901, -0.311, 0.003))


def scale500(p):
    p.cloud("base-ring", "base", "cap", 2, (0, 0, 0, 0.274, 0.274), (0, 0.027, 0, 0.293, 0.293), (0, 0.061, 0, 0.294, 0.294))
    p.cloud("jacket-4", "zone-4", "jacket", 3, (0, 0.06, 0, 0.294, 0.294), (0, 0.073, 0, 0.3, 0.3), (0, 0.38, 0, 0.3, 0.3), (0, 0.39, 0, 0.294, 0.294))
    p.cloud("jacket-3", "zone-3", "jacket", 3, (0, 0.39, 0, 0.294, 0.294), (0, 0.403, 0, 0.3, 0.3), (0, 0.71, 0, 0.3, 0.3), (0, 0.72, 0, 0.294, 0.294))
    p.cloud("jacket-2", "zone-2", "warm", 3, (0, 0.72, 0, 0.294, 0.294), (0, 0.733, 0, 0.3, 0.3), (0, 1.04, 0, 0.3, 0.3), (0, 1.05, 0, 0.294, 0.294))
    p.cloud("jacket-1", "zone-1", "warm", 3, (0, 1.05, 0, 0.294, 0.294), (0, 1.063, 0, 0.3, 0.3), (0, 1.37, 0, 0.3, 0.3), (0, 1.38, 0, 0.294, 0.294))
    p.cloud("domed-cap", "cap", "cap", 4, (0, 1.38, 0, 0.298, 0.298), (0, 1.409, 0, 0.29, 0.29), (0, 1.454, 0, 0.207, 0.207), (0, 1.48, 0, 0.074, 0.074))
    p.branch("port-1", "connections", "brass", 4, (-0.28512, 0.23, 0, 0.018), (-0.324, 0.23, 0, 0.018))
    p.branch("port-2", "connections", "brass", 4, (0.28512, 1.177, 0, 0.018), (0.324, 1.177, 0, 0.018))
    p.dab("thermometer", "zone-2", "glass", 6, (0, 0.885, -0.299), (0.041, 0.041, 0.011))
    p.branch("needle", "needle", "cap", 7, (0, 0.885, -0.311, 0.003), (0.022, 0.901, -0.311, 0.003))


draw("🔌️appliances/hot-water-cylinder", "base", PALETTE, [["Four insulated jacket courses show the tank stratification","Vier Dämmmantelzonen zeigen die Speicherschichtung"],["A domed cap and a round thermometer finish the tank","Ein gewölbter Deckel und ein Rundthermometer schließen den Speicher ab"]], [
    (50, scale50, [0,0,0.305,0.284,0.005], ["Brass side ports interrupt the cylinder","Seitliche Messingstutzen unterbrechen den Zylinder"], ["Fine jacket seams recede into the wash","Feine Mantelnähte gehen in der Lasur auf"]),
    (100, scale100, [0,0,0.305,0.284,0.005], ["Two warm courses sit above two cool courses","Zwei warme Zonen liegen über zwei kühlen"], ["Fine jacket seams recede into the wash","Feine Mantelnähte gehen in der Lasur auf"]),
    (200, scale200, [0,0,0.305,0.284,0.005], ["A domed cap and a round thermometer finish the tank","Ein gewölbter Deckel und ein Rundthermometer schließen den Speicher ab"], ["Fine jacket seams recede into the wash","Feine Mantelnähte gehen in der Lasur auf"]),
    (500, scale500, [0,0,0.305,0.284,0.005], ["Four insulated jacket courses show the tank stratification","Vier Dämmmantelzonen zeigen die Speicherschichtung"], ["Fine jacket seams recede into the wash","Feine Mantelnähte gehen in der Lasur auf"]),
])
