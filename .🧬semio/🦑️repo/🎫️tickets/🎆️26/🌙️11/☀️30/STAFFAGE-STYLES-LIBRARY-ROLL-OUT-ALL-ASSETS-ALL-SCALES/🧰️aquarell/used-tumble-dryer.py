"""🎨 A condenser dryer stands on a rumpled blue blanket"""
from garden import draw

PALETTE = {
    "pad": ("moving-blanket", "ultramarine-pale", .8),
    "body": ("enamel-steel", "paper", .8),
    "pl": ("base-pp", "neutral-tint-pale", .8),
    "ring": ("door-abs", "neutral-tint-pale", .8),
    "glass": ("door-glass", "shadow-blue", .8),
    "face": ("fascia-abs", "paper", .8),
    "tank": ("tank-pp", "yellow-ochre-pale", .8),
}


def scale50(p):
    p.cloud("moving-blanket", "blanket", "pad", 1, (0, 0, 0, 0.45, 0.375, 16), (0, 0.016, 0, 0.45, 0.375, 16))
    p.cloud("feet", "unit", "pl", 2, (-0.0195, 0.016, 0, 0.2705, 0.267, 16), (-0.0195, 0.034, 0, 0.2705, 0.267, 16))
    p.cloud("case", "unit", "body", 4, (-0.0255, 0.032, 0, 0.2935, 0.3, 16), (-0.0255, 0.845, 0, 0.2935, 0.3, 16))
    p.cloud("top", "unit", "body", 6, (-0.0215, 0.844, 0, 0.3005, 0.3, 16), (-0.0215, 0.866, 0, 0.3005, 0.3, 16))
    p.cloud("kickplate", "unit", "pl", 5, (0.2755, 0.052, 0, 0.0075, 0.298, 16), (0.2755, 0.203, 0, 0.0075, 0.298, 16))
    p.cloud("fascia", "unit", "face", 5, (0.276, 0.734, 0, 0.008, 0.298, 16), (0.276, 0.846, 0, 0.008, 0.298, 16))
    p.cloud("tank", "tank", "tank", 6, (0.1175, 0.736, 0.1995, 0.1675, 0.0995, 16), (0.1175, 0.846, 0.1995, 0.1675, 0.0995, 16))
    p.dab("cycle-dial", "unit", "pl", 7, (0.296, 0.791, -0.061), (0.013, 0.028, 0.028))
    p.dab("door-ring", "door", "ring", 6, (0.289, 0.471, 0), (0.022, 0.23, 0.23))
    p.dab("door-glass", "door", "glass", 7, (0.306, 0.471, 0), (0.008, 0.161, 0.161))
    p.cloud("lint-cassette", "lint-filter", "pl", 3, (0.242, 0.293, 0, 0.032, 0.1, 16), (0.242, 0.313, 0, 0.032, 0.1, 16))
    p.cloud("vent191", "unit", "ring", 6, (0.2835, 0.09, -0.19, 0.0015, 0.008, 16), (0.2835, 0.155, -0.19, 0.0015, 0.008, 16))
    p.cloud("vent198", "unit", "ring", 6, (0.2835, 0.09, -0.12, 0.0015, 0.008, 16), (0.2835, 0.155, -0.12, 0.0015, 0.008, 16))
    p.cloud("vent205", "unit", "ring", 6, (0.2835, 0.09, -0.05, 0.0015, 0.008, 16), (0.2835, 0.155, -0.05, 0.0015, 0.008, 16))
    p.cloud("vent212", "unit", "ring", 6, (0.2835, 0.09, 0.02, 0.0015, 0.008, 16), (0.2835, 0.155, 0.02, 0.0015, 0.008, 16))
    p.cloud("vent219", "unit", "ring", 6, (0.2835, 0.09, 0.09, 0.0015, 0.008, 16), (0.2835, 0.155, 0.09, 0.0015, 0.008, 16))
    p.cloud("vent226", "unit", "ring", 6, (0.2835, 0.09, 0.16, 0.0015, 0.008, 16), (0.2835, 0.155, 0.16, 0.0015, 0.008, 16))


def scale100(p):
    p.cloud("moving-blanket", "blanket", "pad", 1, (0, 0, 0, 0.45, 0.375, 16), (0, 0.016, 0, 0.45, 0.375, 16))
    p.cloud("feet", "unit", "pl", 2, (-0.0195, 0.016, 0, 0.2705, 0.267, 16), (-0.0195, 0.034, 0, 0.2705, 0.267, 16))
    p.cloud("case", "unit", "body", 4, (-0.0255, 0.032, 0, 0.2935, 0.3, 16), (-0.0255, 0.845, 0, 0.2935, 0.3, 16))
    p.cloud("top", "unit", "body", 6, (-0.0215, 0.844, 0, 0.3005, 0.3, 16), (-0.0215, 0.866, 0, 0.3005, 0.3, 16))
    p.cloud("kickplate", "unit", "pl", 5, (0.2755, 0.052, 0, 0.0075, 0.298, 16), (0.2755, 0.203, 0, 0.0075, 0.298, 16))
    p.cloud("fascia", "unit", "face", 5, (0.276, 0.734, 0, 0.008, 0.298, 16), (0.276, 0.846, 0, 0.008, 0.298, 16))
    p.cloud("tank", "tank", "tank", 6, (0.1175, 0.736, 0.1995, 0.1675, 0.0995, 16), (0.1175, 0.846, 0.1995, 0.1675, 0.0995, 16))
    p.dab("cycle-dial", "unit", "pl", 7, (0.296, 0.791, -0.061), (0.013, 0.028, 0.028))
    p.dab("door-ring", "door", "ring", 6, (0.289, 0.471, 0), (0.022, 0.23, 0.23))
    p.dab("door-glass", "door", "glass", 7, (0.306, 0.471, 0), (0.008, 0.161, 0.161))
    p.cloud("lint-cassette", "lint-filter", "pl", 3, (0.242, 0.293, 0, 0.032, 0.1, 16), (0.242, 0.313, 0, 0.032, 0.1, 16))
    p.cloud("vent192", "unit", "ring", 6, (0.2835, 0.09, -0.18, 0.0015, 0.008, 16), (0.2835, 0.155, -0.18, 0.0015, 0.008, 16))
    p.cloud("vent203", "unit", "ring", 6, (0.2835, 0.09, -0.07, 0.0015, 0.008, 16), (0.2835, 0.155, -0.07, 0.0015, 0.008, 16))
    p.cloud("vent214", "unit", "ring", 6, (0.2835, 0.09, 0.04, 0.0015, 0.008, 16), (0.2835, 0.155, 0.04, 0.0015, 0.008, 16))
    p.cloud("vent225", "unit", "ring", 6, (0.2835, 0.09, 0.15, 0.0015, 0.008, 16), (0.2835, 0.155, 0.15, 0.0015, 0.008, 16))


def scale200(p):
    p.cloud("moving-blanket", "blanket", "pad", 1, (0, 0, 0, 0.45, 0.375, 16), (0, 0.016, 0, 0.45, 0.375, 16))
    p.cloud("feet", "unit", "pl", 2, (-0.0195, 0.016, 0, 0.2705, 0.267, 16), (-0.0195, 0.034, 0, 0.2705, 0.267, 16))
    p.cloud("case", "unit", "body", 4, (-0.0255, 0.032, 0, 0.2935, 0.3, 16), (-0.0255, 0.845, 0, 0.2935, 0.3, 16))
    p.cloud("top", "unit", "body", 6, (-0.0215, 0.844, 0, 0.3005, 0.3, 16), (-0.0215, 0.866, 0, 0.3005, 0.3, 16))
    p.cloud("kickplate", "unit", "pl", 5, (0.2755, 0.052, 0, 0.0075, 0.298, 16), (0.2755, 0.203, 0, 0.0075, 0.298, 16))
    p.cloud("fascia", "unit", "face", 5, (0.276, 0.734, 0, 0.008, 0.298, 16), (0.276, 0.846, 0, 0.008, 0.298, 16))
    p.cloud("tank", "tank", "tank", 6, (0.1175, 0.736, 0.1995, 0.1675, 0.0995, 16), (0.1175, 0.846, 0.1995, 0.1675, 0.0995, 16))
    p.dab("cycle-dial", "unit", "pl", 7, (0.296, 0.791, -0.061), (0.013, 0.028, 0.028))
    p.dab("door-ring", "door", "ring", 6, (0.289, 0.471, 0), (0.022, 0.23, 0.23))
    p.dab("door-glass", "door", "glass", 7, (0.306, 0.471, 0), (0.008, 0.161, 0.161))
    p.cloud("lint-cassette", "lint-filter", "pl", 3, (0.242, 0.293, 0, 0.032, 0.1, 16), (0.242, 0.313, 0, 0.032, 0.1, 16))
    p.cloud("vent194", "unit", "ring", 6, (0.2835, 0.09, -0.16, 0.0015, 0.008, 16), (0.2835, 0.155, -0.16, 0.0015, 0.008, 16))
    p.cloud("vent210", "unit", "ring", 6, (0.2835, 0.09, 0, 0.0015, 0.008, 16), (0.2835, 0.155, 0, 0.0015, 0.008, 16))
    p.cloud("vent226", "unit", "ring", 6, (0.2835, 0.09, 0.16, 0.0015, 0.008, 16), (0.2835, 0.155, 0.16, 0.0015, 0.008, 16))


def scale500(p):
    p.cloud("moving-blanket", "blanket", "pad", 1, (0, 0, 0, 0.45, 0.375, 16), (0, 0.016, 0, 0.45, 0.375, 16))
    p.cloud("feet", "unit", "pl", 2, (-0.0195, 0.016, 0, 0.2705, 0.267, 16), (-0.0195, 0.034, 0, 0.2705, 0.267, 16))
    p.cloud("case", "unit", "body", 4, (-0.0255, 0.032, 0, 0.2935, 0.3, 16), (-0.0255, 0.845, 0, 0.2935, 0.3, 16))
    p.cloud("top", "unit", "body", 6, (-0.0215, 0.844, 0, 0.3005, 0.3, 16), (-0.0215, 0.866, 0, 0.3005, 0.3, 16))
    p.cloud("kickplate", "unit", "pl", 5, (0.2755, 0.052, 0, 0.0075, 0.298, 16), (0.2755, 0.203, 0, 0.0075, 0.298, 16))
    p.cloud("fascia", "unit", "face", 5, (0.276, 0.734, 0, 0.008, 0.298, 16), (0.276, 0.846, 0, 0.008, 0.298, 16))
    p.cloud("tank", "tank", "tank", 6, (0.1175, 0.736, 0.1995, 0.1675, 0.0995, 16), (0.1175, 0.846, 0.1995, 0.1675, 0.0995, 16))
    p.dab("cycle-dial", "unit", "pl", 7, (0.296, 0.791, -0.061), (0.013, 0.028, 0.028))
    p.dab("door-ring", "door", "ring", 6, (0.289, 0.471, 0), (0.022, 0.23, 0.23))
    p.dab("door-glass", "door", "glass", 7, (0.306, 0.471, 0), (0.008, 0.161, 0.161))
    p.cloud("lint-cassette", "lint-filter", "pl", 3, (0.242, 0.293, 0, 0.032, 0.1, 16), (0.242, 0.313, 0, 0.032, 0.1, 16))
    p.cloud("vent198", "unit", "ring", 6, (0.2835, 0.09, -0.12, 0.0015, 0.008, 16), (0.2835, 0.155, -0.12, 0.0015, 0.008, 16))
    p.cloud("vent222", "unit", "ring", 6, (0.2835, 0.09, 0.12, 0.0015, 0.008, 16), (0.2835, 0.155, 0.12, 0.0015, 0.008, 16))


draw("🔌️appliances/used-tumble-dryer", "ground", PALETTE, [["A condenser dryer stands on a rumpled blue blanket","Ein Kondenstrockner steht auf einer blauen Umzugsdecke"],["The round porthole sits below the water tank and dial","Das runde Bullauge liegt unter Wassertank und Drehknopf"]], [
    (50, scale50, [0,0,0.45,0.375,0.004], ["Water tank and dial","Wassertank und Knopf"], ["Small vents become short grey bars","Kleine Schlitze werden zu kurzen grauen Balken"]),
    (100, scale100, [0,0,0.45,0.375,0.004], ["A deep glass porthole","Ein tiefes Glasbullauge"], ["Small vents become short grey bars","Kleine Schlitze werden zu kurzen grauen Balken"]),
    (200, scale200, [0,0,0.45,0.375,0.004], ["Grey lower plinth","Grauer unterer Sockel"], ["Small vents become short grey bars","Kleine Schlitze werden zu kurzen grauen Balken"]),
    (500, scale500, [0,0,0.45,0.375,0.004], ["Round door on square cabinet","Runde Tür am eckigen Gehäuse"], ["Small vents become short grey bars","Kleine Schlitze werden zu kurzen grauen Balken"]),
])
