"""🎨 A gabled noticeboard shelters a faded park map"""
from garden import draw

PALETTE = {
    "larch": ("larch-weathered", "burnt-sienna-pale", .83),
    "map": ("poster-paper", "yellow-ochre-pale", .76),
    "route": ("poster-paper", "sap-green", .72),
    "door": ("larch-painted", "sap-green", .82),
    "roof": ("roof-deck", "neutral-tint", .8),
    "slab": ("concrete-weathered", "shadow-blue", .66),
    "glass": ("laminated-glass", "ultramarine-pale", .57),
}


def scale50(p):
    p.cloud("concrete-l", "footing-l", "slab", 1, (0, -0.8, 0.81, 0.18, 0.17, 16), (0, 0.025, 0.81, 0.18, 0.17, 16))
    p.cloud("post-l", "post-l", "larch", 3, (0, -0.14, 0.81, 0.061, 0.063, 16), (0, 2.035, 0.81, 0.061, 0.063, 16))
    p.cloud("concrete-r", "footing-r", "slab", 1, (0, -0.8, -0.81, 0.18, 0.17, 16), (0, 0.025, -0.81, 0.18, 0.17, 16))
    p.cloud("post-r", "post-r", "larch", 3, (0, -0.14, -0.81, 0.061, 0.063, 16), (0, 2.035, -0.81, 0.061, 0.063, 16))
    p.cloud("back-case", "case", "larch", 3, (-0.0245, 0.948, 0, 0.0805, 0.77, 16), (-0.0245, 1.986, 0, 0.0805, 0.77, 16))
    p.cloud("map-sheet", "case", "map", 4, (0.0595, 1.004, 0, 0.0045, 0.706, 16), (0.0595, 1.917, 0, 0.0045, 0.706, 16))
    p.cloud("door-stile-0", "door", "door", 6, (0.0795, 0.971, -0.741, 0.0145, 0.027, 16), (0.0795, 1.965, -0.741, 0.0145, 0.027, 16))
    p.cloud("door-stile-1", "door", "door", 6, (0.0795, 0.971, 0.741, 0.0145, 0.027, 16), (0.0795, 1.965, 0.741, 0.0145, 0.027, 16))
    p.cloud("door-rail-base", "door", "door", 6, (0.0805, 0.961, 0, 0.0155, 0.754, 16), (0.0805, 1.001, 0, 0.0155, 0.754, 16))
    p.cloud("door-rail-top", "door", "door", 6, (0.0805, 1.924, 0, 0.0155, 0.754, 16), (0.0805, 1.964, 0, 0.0155, 0.754, 16))
    p.branch("mapped-footpath", "case", "route", 5, (0.066, 1.19, -0.63, 0.011), (0.066, 1.29, -0.4, 0.011), (0.066, 1.25, -0.17, 0.012), (0.066, 1.49, 0.08, 0.011), (0.066, 1.42, 0.34, 0.011), (0.066, 1.66, 0.58, 0.01))
    p.cloud("roof-slope-rear", "roof", "roof", 7, (-0.257, 2.018, 0, 0.023, 1.01, 17), (-0.014, 2.172, 0, 0.018, 1.01, 17))
    p.cloud("roof-slope-front", "roof", "roof", 7, (0.257, 2.018, 0, 0.023, 1.01, 17), (0.014, 2.172, 0, 0.018, 1.01, 17))
    p.branch("glass-crack", "door", "glass", 7, (0.099, 1.79, -0.67, 0.004), (0.099, 1.73, -0.6, 0.004), (0.099, 1.69, -0.61, 0.003), (0.099, 1.65, -0.53, 0.003))


def scale100(p):
    p.cloud("concrete-l", "footing-l", "slab", 1, (0, -0.8, 0.81, 0.18, 0.17, 16), (0, 0.025, 0.81, 0.18, 0.17, 16))
    p.cloud("post-l", "post-l", "larch", 3, (0, -0.14, 0.81, 0.061, 0.063, 16), (0, 2.035, 0.81, 0.061, 0.063, 16))
    p.cloud("concrete-r", "footing-r", "slab", 1, (0, -0.8, -0.81, 0.18, 0.17, 16), (0, 0.025, -0.81, 0.18, 0.17, 16))
    p.cloud("post-r", "post-r", "larch", 3, (0, -0.14, -0.81, 0.061, 0.063, 16), (0, 2.035, -0.81, 0.061, 0.063, 16))
    p.cloud("back-case", "case", "larch", 3, (-0.0245, 0.948, 0, 0.0805, 0.77, 16), (-0.0245, 1.986, 0, 0.0805, 0.77, 16))
    p.cloud("map-sheet", "case", "map", 4, (0.0595, 1.004, 0, 0.0045, 0.706, 16), (0.0595, 1.917, 0, 0.0045, 0.706, 16))
    p.cloud("door-stile-0", "door", "door", 6, (0.0795, 0.971, -0.741, 0.0145, 0.027, 16), (0.0795, 1.965, -0.741, 0.0145, 0.027, 16))
    p.cloud("door-stile-1", "door", "door", 6, (0.0795, 0.971, 0.741, 0.0145, 0.027, 16), (0.0795, 1.965, 0.741, 0.0145, 0.027, 16))
    p.cloud("door-rail-base", "door", "door", 6, (0.0805, 0.961, 0, 0.0155, 0.754, 16), (0.0805, 1.001, 0, 0.0155, 0.754, 16))
    p.cloud("door-rail-top", "door", "door", 6, (0.0805, 1.924, 0, 0.0155, 0.754, 16), (0.0805, 1.964, 0, 0.0155, 0.754, 16))
    p.branch("mapped-footpath", "case", "route", 5, (0.066, 1.19, -0.63, 0.011), (0.066, 1.29, -0.4, 0.011), (0.066, 1.25, -0.17, 0.012), (0.066, 1.49, 0.08, 0.011), (0.066, 1.42, 0.34, 0.011), (0.066, 1.66, 0.58, 0.01))
    p.cloud("roof-slope-rear", "roof", "roof", 7, (-0.257, 2.018, 0, 0.023, 1.01, 17), (-0.014, 2.172, 0, 0.018, 1.01, 17))
    p.cloud("roof-slope-front", "roof", "roof", 7, (0.257, 2.018, 0, 0.023, 1.01, 17), (0.014, 2.172, 0, 0.018, 1.01, 17))
    p.branch("glass-crack", "door", "glass", 7, (0.099, 1.79, -0.67, 0.004), (0.099, 1.73, -0.6, 0.004), (0.099, 1.69, -0.61, 0.003), (0.099, 1.65, -0.53, 0.003))


def scale200(p):
    p.cloud("concrete-l", "footing-l", "slab", 1, (0, -0.8, 0.81, 0.18, 0.17, 16), (0, 0.025, 0.81, 0.18, 0.17, 16))
    p.cloud("post-l", "post-l", "larch", 3, (0, -0.14, 0.81, 0.061, 0.063, 16), (0, 2.035, 0.81, 0.061, 0.063, 16))
    p.cloud("concrete-r", "footing-r", "slab", 1, (0, -0.8, -0.81, 0.18, 0.17, 16), (0, 0.025, -0.81, 0.18, 0.17, 16))
    p.cloud("post-r", "post-r", "larch", 3, (0, -0.14, -0.81, 0.061, 0.063, 16), (0, 2.035, -0.81, 0.061, 0.063, 16))
    p.cloud("back-case", "case", "larch", 3, (-0.0245, 0.948, 0, 0.0805, 0.77, 16), (-0.0245, 1.986, 0, 0.0805, 0.77, 16))
    p.cloud("map-sheet", "case", "map", 4, (0.0595, 1.004, 0, 0.0045, 0.706, 16), (0.0595, 1.917, 0, 0.0045, 0.706, 16))
    p.cloud("door-stile-0", "door", "door", 6, (0.0795, 0.971, -0.741, 0.0145, 0.027, 16), (0.0795, 1.965, -0.741, 0.0145, 0.027, 16))
    p.cloud("door-stile-1", "door", "door", 6, (0.0795, 0.971, 0.741, 0.0145, 0.027, 16), (0.0795, 1.965, 0.741, 0.0145, 0.027, 16))
    p.cloud("door-rail-base", "door", "door", 6, (0.0805, 0.961, 0, 0.0155, 0.754, 16), (0.0805, 1.001, 0, 0.0155, 0.754, 16))
    p.cloud("door-rail-top", "door", "door", 6, (0.0805, 1.924, 0, 0.0155, 0.754, 16), (0.0805, 1.964, 0, 0.0155, 0.754, 16))
    p.branch("mapped-footpath", "case", "route", 5, (0.066, 1.19, -0.63, 0.011), (0.066, 1.29, -0.4, 0.011), (0.066, 1.25, -0.17, 0.012), (0.066, 1.49, 0.08, 0.011), (0.066, 1.42, 0.34, 0.011), (0.066, 1.66, 0.58, 0.01))
    p.cloud("roof-slope-rear", "roof", "roof", 7, (-0.257, 2.018, 0, 0.023, 1.01, 17), (-0.014, 2.172, 0, 0.018, 1.01, 17))
    p.cloud("roof-slope-front", "roof", "roof", 7, (0.257, 2.018, 0, 0.023, 1.01, 17), (0.014, 2.172, 0, 0.018, 1.01, 17))


def scale500(p):
    p.cloud("concrete-l", "footing-l", "slab", 1, (0, -0.8, 0.81, 0.18, 0.17, 16), (0, 0.025, 0.81, 0.18, 0.17, 16))
    p.cloud("post-l", "post-l", "larch", 3, (0, -0.14, 0.81, 0.061, 0.063, 16), (0, 2.035, 0.81, 0.061, 0.063, 16))
    p.cloud("concrete-r", "footing-r", "slab", 1, (0, -0.8, -0.81, 0.18, 0.17, 16), (0, 0.025, -0.81, 0.18, 0.17, 16))
    p.cloud("post-r", "post-r", "larch", 3, (0, -0.14, -0.81, 0.061, 0.063, 16), (0, 2.035, -0.81, 0.061, 0.063, 16))
    p.cloud("back-case", "case", "larch", 3, (-0.0245, 0.948, 0, 0.0805, 0.77, 16), (-0.0245, 1.986, 0, 0.0805, 0.77, 16))
    p.cloud("map-sheet", "case", "map", 4, (0.0595, 1.004, 0, 0.0045, 0.706, 16), (0.0595, 1.917, 0, 0.0045, 0.706, 16))
    p.cloud("door-stile-0", "door", "door", 6, (0.0795, 0.971, -0.741, 0.0145, 0.027, 16), (0.0795, 1.965, -0.741, 0.0145, 0.027, 16))
    p.cloud("door-stile-1", "door", "door", 6, (0.0795, 0.971, 0.741, 0.0145, 0.027, 16), (0.0795, 1.965, 0.741, 0.0145, 0.027, 16))
    p.cloud("door-rail-base", "door", "door", 6, (0.0805, 0.961, 0, 0.0155, 0.754, 16), (0.0805, 1.001, 0, 0.0155, 0.754, 16))
    p.cloud("door-rail-top", "door", "door", 6, (0.0805, 1.924, 0, 0.0155, 0.754, 16), (0.0805, 1.964, 0, 0.0155, 0.754, 16))
    p.branch("mapped-footpath", "case", "route", 5, (0.066, 1.19, -0.63, 0.011), (0.066, 1.29, -0.4, 0.011), (0.066, 1.25, -0.17, 0.012), (0.066, 1.49, 0.08, 0.011), (0.066, 1.42, 0.34, 0.011), (0.066, 1.66, 0.58, 0.01))
    p.cloud("roof-slope-rear", "roof", "roof", 7, (-0.257, 2.018, 0, 0.023, 1.01, 17), (-0.014, 2.172, 0, 0.018, 1.01, 17))
    p.cloud("roof-slope-front", "roof", "roof", 7, (0.257, 2.018, 0, 0.023, 1.01, 17), (0.014, 2.172, 0, 0.018, 1.01, 17))


draw("🪑️objects/used-park-noticeboard", "base", PALETTE, [["A gabled noticeboard shelters a faded park map","Ein Infokasten mit Giebeldach schützt eine verblasste Parkkarte"],["Tall timber posts support the glazed map case","Hohe Holzpfosten tragen den verglasten Kartenkasten"]], [
    (50, scale50, [0,0,0.24,0.89,0.006], ["A branching route crosses the sheet","Ein verzweigter Weg quert die Karte"], ["Small lettering merges into the map wash","Kleine Schrift geht in der Kartenlasur auf"]),
    (100, scale100, [0,0,0.24,0.89,0.006], ["A dark door frame outlines the map","Ein dunkler Türrahmen fasst die Karte"], ["Small lettering merges into the map wash","Kleine Schrift geht in der Kartenlasur auf"]),
    (200, scale200, [0,0,0.24,0.89,0.006], ["Tall timber posts support the glazed map case","Hohe Holzpfosten tragen den verglasten Kartenkasten"], ["Small lettering merges into the map wash","Kleine Schrift geht in der Kartenlasur auf"]),
    (500, scale500, [0,0,0.24,0.89,0.006], ["A gabled noticeboard shelters a faded park map","Ein Infokasten mit Giebeldach schützt eine verblasste Parkkarte"], ["Small lettering merges into the map wash","Kleine Schrift geht in der Kartenlasur auf"]),
])
