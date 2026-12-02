"""🎨 Wall hung boiler strapped to a pallet."""
from garden import draw

PALETTE = {
    "wood": ("pallet-pine", "yellow-ochre-pale", .8),
    "coat": ("painted-steel-aged", "paper", .8),
    "face": ("polycarbonate", "neutral-tint-pale", .8),
    "dial": ("display-glass", "ultramarine-pale", .8),
    "flue": ("flue-aluminium", "shadow-blue", .8),
    "band": ("polyester-webbing", "alizarin", .8),
    "drop": ("condensate-water", "ultramarine-pale", .8),
    "metal": ("galv", "neutral-tint", .8),
}


def scale50(p):
    p.cloud("sleeper-minus-0p54", "pallet", "wood", 1, (-0.54, 0, 0, 0.06, 0.4, 16), (-0.54, 0.105, 0, 0.06, 0.4, 16))
    p.cloud("sleeper-0", "pallet", "wood", 1, (0, 0, 0, 0.06, 0.4, 16), (0, 0.105, 0, 0.06, 0.4, 16))
    p.cloud("sleeper-0p54", "pallet", "wood", 1, (0.54, 0, 0, 0.06, 0.4, 16), (0.54, 0.105, 0, 0.06, 0.4, 16))
    p.cloud("boards", "pallet", "wood", 2, (0, 0.105, 0, 0.6, 0.4, 16), (0, 0.144, 0, 0.6, 0.4, 16))
    p.cloud("pad", "pallet", "wood", 2, (0, 0.144, 0, 0.18, 0.22, 16), (0, 0.224, 0, 0.18, 0.22, 16))
    p.cloud("case", "boiler", "coat", 3, (0, 0.224, 0, 0.175, 0.22, 16), (0, 0.924, 0, 0.175, 0.22, 16))
    p.cloud("fascia", "boiler", "face", 5, (0.183, 0.244, 0, 0.008, 0.2, 16), (0.183, 0.329, 0, 0.008, 0.2, 16))
    p.cloud("outlet", "boiler", "flue", 4, (0, 0.924, 0, 0.057, 0.057), (0, 1.029, 0, 0.057, 0.057))
    p.cloud("wall-rail", "bracket", "metal", 5, (-0.183, 0.859, 0, 0.008, 0.19, 16), (-0.183, 0.904, 0, 0.008, 0.19, 16))
    p.dab("droplet", "drip", "drop", 6, (0.07, 0.16, 0), (0.004, 0.004, 0.004))
    p.branch("tie-frontfoot-0p16", "strap-front-foot", "band", 7, (0.6, 0.15, -0.16, 0.012), (0.535, 0.28, -0.16, 0.012))
    p.branch("tie-frontleg-0p16", "strap-front-leg", "band", 7, (0.535, 0.28, -0.16, 0.012), (0.18, 0.924, -0.16, 0.012))
    p.branch("tie-fronttop-0p16", "strap-front-top", "band", 7, (0.18, 0.925, -0.16, 0.012), (0, 0.925, -0.16, 0.012))
    p.branch("tie-backfoot-0p16", "strap-back-foot", "band", 7, (-0.6, 0.15, -0.16, 0.012), (-0.535, 0.28, -0.16, 0.012))
    p.branch("tie-backleg-0p16", "strap-back-leg", "band", 7, (-0.535, 0.28, -0.16, 0.012), (-0.18, 0.924, -0.16, 0.012))
    p.branch("tie-backtop-0p16", "strap-back-top", "band", 7, (-0.18, 0.925, -0.16, 0.012), (0, 0.925, -0.16, 0.012))
    p.branch("tie-frontfoot0p16", "strap-front-foot", "band", 7, (0.6, 0.15, 0.16, 0.012), (0.535, 0.28, 0.16, 0.012))
    p.branch("tie-frontleg0p16", "strap-front-leg", "band", 7, (0.535, 0.28, 0.16, 0.012), (0.18, 0.924, 0.16, 0.012))
    p.branch("tie-fronttop0p16", "strap-front-top", "band", 7, (0.18, 0.925, 0.16, 0.012), (0, 0.925, 0.16, 0.012))
    p.branch("tie-backfoot0p16", "strap-back-foot", "band", 7, (-0.6, 0.15, 0.16, 0.012), (-0.535, 0.28, 0.16, 0.012))
    p.branch("tie-backleg0p16", "strap-back-leg", "band", 7, (-0.535, 0.28, 0.16, 0.012), (-0.18, 0.924, 0.16, 0.012))
    p.branch("tie-backtop0p16", "strap-back-top", "band", 7, (-0.18, 0.925, 0.16, 0.012), (0, 0.925, 0.16, 0.012))
    p.cloud("display", "boiler", "dial", 6, (0.193, 0.267, -0.04, 0.002, 0.05, 16), (0.193, 0.307, -0.04, 0.002, 0.05, 16))
    p.dab("dial-0p1", "boiler", "metal", 6, (0.196, 0.286, 0.1), (0.007, 0.012, 0.012))
    p.dab("dial-0p145", "boiler", "metal", 6, (0.196, 0.286, 0.145), (0.007, 0.012, 0.012))


def scale100(p):
    p.cloud("sleeper-minus-0p54", "pallet", "wood", 1, (-0.54, 0, 0, 0.06, 0.4, 16), (-0.54, 0.105, 0, 0.06, 0.4, 16))
    p.cloud("sleeper-0", "pallet", "wood", 1, (0, 0, 0, 0.06, 0.4, 16), (0, 0.105, 0, 0.06, 0.4, 16))
    p.cloud("sleeper-0p54", "pallet", "wood", 1, (0.54, 0, 0, 0.06, 0.4, 16), (0.54, 0.105, 0, 0.06, 0.4, 16))
    p.cloud("boards", "pallet", "wood", 2, (0, 0.105, 0, 0.6, 0.4, 16), (0, 0.144, 0, 0.6, 0.4, 16))
    p.cloud("pad", "pallet", "wood", 2, (0, 0.144, 0, 0.18, 0.22, 16), (0, 0.224, 0, 0.18, 0.22, 16))
    p.cloud("case", "boiler", "coat", 3, (0, 0.224, 0, 0.175, 0.22, 16), (0, 0.924, 0, 0.175, 0.22, 16))
    p.cloud("fascia", "boiler", "face", 5, (0.183, 0.244, 0, 0.008, 0.2, 16), (0.183, 0.329, 0, 0.008, 0.2, 16))
    p.cloud("outlet", "boiler", "flue", 4, (0, 0.924, 0, 0.057, 0.057), (0, 1.029, 0, 0.057, 0.057))
    p.cloud("wall-rail", "bracket", "metal", 5, (-0.183, 0.859, 0, 0.008, 0.19, 16), (-0.183, 0.904, 0, 0.008, 0.19, 16))
    p.dab("droplet", "drip", "drop", 6, (0.07, 0.16, 0), (0.004, 0.004, 0.004))
    p.branch("tie-frontfoot-0p16", "strap-front-foot", "band", 7, (0.6, 0.15, -0.16, 0.012), (0.535, 0.28, -0.16, 0.012))
    p.branch("tie-frontleg-0p16", "strap-front-leg", "band", 7, (0.535, 0.28, -0.16, 0.012), (0.18, 0.924, -0.16, 0.012))
    p.branch("tie-fronttop-0p16", "strap-front-top", "band", 7, (0.18, 0.925, -0.16, 0.012), (0, 0.925, -0.16, 0.012))
    p.branch("tie-backfoot-0p16", "strap-back-foot", "band", 7, (-0.6, 0.15, -0.16, 0.012), (-0.535, 0.28, -0.16, 0.012))
    p.branch("tie-backleg-0p16", "strap-back-leg", "band", 7, (-0.535, 0.28, -0.16, 0.012), (-0.18, 0.924, -0.16, 0.012))
    p.branch("tie-backtop-0p16", "strap-back-top", "band", 7, (-0.18, 0.925, -0.16, 0.012), (0, 0.925, -0.16, 0.012))
    p.branch("tie-frontfoot0p16", "strap-front-foot", "band", 7, (0.6, 0.15, 0.16, 0.012), (0.535, 0.28, 0.16, 0.012))
    p.branch("tie-frontleg0p16", "strap-front-leg", "band", 7, (0.535, 0.28, 0.16, 0.012), (0.18, 0.924, 0.16, 0.012))
    p.branch("tie-fronttop0p16", "strap-front-top", "band", 7, (0.18, 0.925, 0.16, 0.012), (0, 0.925, 0.16, 0.012))
    p.branch("tie-backfoot0p16", "strap-back-foot", "band", 7, (-0.6, 0.15, 0.16, 0.012), (-0.535, 0.28, 0.16, 0.012))
    p.branch("tie-backleg0p16", "strap-back-leg", "band", 7, (-0.535, 0.28, 0.16, 0.012), (-0.18, 0.924, 0.16, 0.012))
    p.branch("tie-backtop0p16", "strap-back-top", "band", 7, (-0.18, 0.925, 0.16, 0.012), (0, 0.925, 0.16, 0.012))
    p.cloud("display", "boiler", "dial", 6, (0.193, 0.267, -0.04, 0.002, 0.05, 16), (0.193, 0.307, -0.04, 0.002, 0.05, 16))
    p.dab("dial-0p1", "boiler", "metal", 6, (0.196, 0.286, 0.1), (0.007, 0.012, 0.012))
    p.dab("dial-0p145", "boiler", "metal", 6, (0.196, 0.286, 0.145), (0.007, 0.012, 0.012))


def scale200(p):
    p.cloud("sleeper-minus-0p54", "pallet", "wood", 1, (-0.54, 0, 0, 0.06, 0.4, 16), (-0.54, 0.105, 0, 0.06, 0.4, 16))
    p.cloud("sleeper-0", "pallet", "wood", 1, (0, 0, 0, 0.06, 0.4, 16), (0, 0.105, 0, 0.06, 0.4, 16))
    p.cloud("sleeper-0p54", "pallet", "wood", 1, (0.54, 0, 0, 0.06, 0.4, 16), (0.54, 0.105, 0, 0.06, 0.4, 16))
    p.cloud("boards", "pallet", "wood", 2, (0, 0.105, 0, 0.6, 0.4, 16), (0, 0.144, 0, 0.6, 0.4, 16))
    p.cloud("pad", "pallet", "wood", 2, (0, 0.144, 0, 0.18, 0.22, 16), (0, 0.224, 0, 0.18, 0.22, 16))
    p.cloud("case", "boiler", "coat", 3, (0, 0.224, 0, 0.175, 0.22, 16), (0, 0.924, 0, 0.175, 0.22, 16))
    p.cloud("fascia", "boiler", "face", 5, (0.183, 0.244, 0, 0.008, 0.2, 16), (0.183, 0.329, 0, 0.008, 0.2, 16))
    p.cloud("outlet", "boiler", "flue", 4, (0, 0.924, 0, 0.057, 0.057), (0, 1.029, 0, 0.057, 0.057))
    p.cloud("wall-rail", "bracket", "metal", 5, (-0.183, 0.859, 0, 0.008, 0.19, 16), (-0.183, 0.904, 0, 0.008, 0.19, 16))
    p.dab("droplet", "drip", "drop", 6, (0.07, 0.16, 0), (0.004, 0.004, 0.004))
    p.branch("tie-frontfoot-0p16", "strap-front-foot", "band", 7, (0.6, 0.15, -0.16, 0.012), (0.535, 0.28, -0.16, 0.012))
    p.branch("tie-frontleg-0p16", "strap-front-leg", "band", 7, (0.535, 0.28, -0.16, 0.012), (0.18, 0.924, -0.16, 0.012))
    p.branch("tie-fronttop-0p16", "strap-front-top", "band", 7, (0.18, 0.925, -0.16, 0.012), (0, 0.925, -0.16, 0.012))
    p.branch("tie-backfoot-0p16", "strap-back-foot", "band", 7, (-0.6, 0.15, -0.16, 0.012), (-0.535, 0.28, -0.16, 0.012))
    p.branch("tie-backleg-0p16", "strap-back-leg", "band", 7, (-0.535, 0.28, -0.16, 0.012), (-0.18, 0.924, -0.16, 0.012))
    p.branch("tie-backtop-0p16", "strap-back-top", "band", 7, (-0.18, 0.925, -0.16, 0.012), (0, 0.925, -0.16, 0.012))
    p.branch("tie-frontfoot0p16", "strap-front-foot", "band", 7, (0.6, 0.15, 0.16, 0.012), (0.535, 0.28, 0.16, 0.012))
    p.branch("tie-frontleg0p16", "strap-front-leg", "band", 7, (0.535, 0.28, 0.16, 0.012), (0.18, 0.924, 0.16, 0.012))
    p.branch("tie-fronttop0p16", "strap-front-top", "band", 7, (0.18, 0.925, 0.16, 0.012), (0, 0.925, 0.16, 0.012))
    p.branch("tie-backfoot0p16", "strap-back-foot", "band", 7, (-0.6, 0.15, 0.16, 0.012), (-0.535, 0.28, 0.16, 0.012))
    p.branch("tie-backleg0p16", "strap-back-leg", "band", 7, (-0.535, 0.28, 0.16, 0.012), (-0.18, 0.924, 0.16, 0.012))
    p.branch("tie-backtop0p16", "strap-back-top", "band", 7, (-0.18, 0.925, 0.16, 0.012), (0, 0.925, 0.16, 0.012))
    p.cloud("display", "boiler", "dial", 6, (0.193, 0.267, -0.04, 0.002, 0.05, 16), (0.193, 0.307, -0.04, 0.002, 0.05, 16))


def scale500(p):
    p.cloud("sleeper-minus-0p54", "pallet", "wood", 1, (-0.54, 0, 0, 0.06, 0.4, 16), (-0.54, 0.105, 0, 0.06, 0.4, 16))
    p.cloud("sleeper-0", "pallet", "wood", 1, (0, 0, 0, 0.06, 0.4, 16), (0, 0.105, 0, 0.06, 0.4, 16))
    p.cloud("sleeper-0p54", "pallet", "wood", 1, (0.54, 0, 0, 0.06, 0.4, 16), (0.54, 0.105, 0, 0.06, 0.4, 16))
    p.cloud("boards", "pallet", "wood", 2, (0, 0.105, 0, 0.6, 0.4, 16), (0, 0.144, 0, 0.6, 0.4, 16))
    p.cloud("pad", "pallet", "wood", 2, (0, 0.144, 0, 0.18, 0.22, 16), (0, 0.224, 0, 0.18, 0.22, 16))
    p.cloud("case", "boiler", "coat", 3, (0, 0.224, 0, 0.175, 0.22, 16), (0, 0.924, 0, 0.175, 0.22, 16))
    p.cloud("fascia", "boiler", "face", 5, (0.183, 0.244, 0, 0.008, 0.2, 16), (0.183, 0.329, 0, 0.008, 0.2, 16))
    p.cloud("outlet", "boiler", "flue", 4, (0, 0.924, 0, 0.057, 0.057), (0, 1.029, 0, 0.057, 0.057))
    p.cloud("wall-rail", "bracket", "metal", 5, (-0.183, 0.859, 0, 0.008, 0.19, 16), (-0.183, 0.904, 0, 0.008, 0.19, 16))
    p.dab("droplet", "drip", "drop", 6, (0.07, 0.16, 0), (0.004, 0.004, 0.004))
    p.branch("tie-frontfoot-0p16", "strap-front-foot", "band", 7, (0.6, 0.15, -0.16, 0.012), (0.535, 0.28, -0.16, 0.012))
    p.branch("tie-frontleg-0p16", "strap-front-leg", "band", 7, (0.535, 0.28, -0.16, 0.012), (0.18, 0.924, -0.16, 0.012))
    p.branch("tie-fronttop-0p16", "strap-front-top", "band", 7, (0.18, 0.925, -0.16, 0.012), (0, 0.925, -0.16, 0.012))
    p.branch("tie-backfoot-0p16", "strap-back-foot", "band", 7, (-0.6, 0.15, -0.16, 0.012), (-0.535, 0.28, -0.16, 0.012))
    p.branch("tie-backleg-0p16", "strap-back-leg", "band", 7, (-0.535, 0.28, -0.16, 0.012), (-0.18, 0.924, -0.16, 0.012))
    p.branch("tie-backtop-0p16", "strap-back-top", "band", 7, (-0.18, 0.925, -0.16, 0.012), (0, 0.925, -0.16, 0.012))
    p.branch("tie-frontfoot0p16", "strap-front-foot", "band", 7, (0.6, 0.15, 0.16, 0.012), (0.535, 0.28, 0.16, 0.012))
    p.branch("tie-frontleg0p16", "strap-front-leg", "band", 7, (0.535, 0.28, 0.16, 0.012), (0.18, 0.924, 0.16, 0.012))
    p.branch("tie-fronttop0p16", "strap-front-top", "band", 7, (0.18, 0.925, 0.16, 0.012), (0, 0.925, 0.16, 0.012))
    p.branch("tie-backfoot0p16", "strap-back-foot", "band", 7, (-0.6, 0.15, 0.16, 0.012), (-0.535, 0.28, 0.16, 0.012))
    p.branch("tie-backleg0p16", "strap-back-leg", "band", 7, (-0.535, 0.28, 0.16, 0.012), (-0.18, 0.924, 0.16, 0.012))
    p.branch("tie-backtop0p16", "strap-back-top", "band", 7, (-0.18, 0.925, 0.16, 0.012), (0, 0.925, 0.16, 0.012))


draw("🧱️components/used-wall-hung-gas-boiler", "pallet", PALETTE, [["Wall hung boiler strapped to a pallet","Wandheizkessel auf Palette verzurrt"],["Two triangular straps steady a narrow cabinet","Zwei Dreiecksgurte sichern das schmale Gehäuse"]], [
    (50, scale50, [0,0,0.61,0.4,0.008], ["Fascia, controls and low connections","Blende, Bedienung und untere Anschlüsse"], ["Service label lettering","Schrift des Wartungsetiketts"]),
    (100, scale100, [0,0,0.61,0.4,0.008], ["Sloping straps and flue","Schräge Gurte und Abgasstutzen"], ["Service label lettering","Schrift des Wartungsetiketts"]),
    (200, scale200, [0,0,0.61,0.4,0.008], ["Two shipping webs","Zwei Transportgurte"], ["Service label lettering","Schrift des Wartungsetiketts"]),
    (500, scale500, [0,0,0.61,0.4,0.008], ["Boiler and pallet triangle","Kessel und Palettendreieck"], ["Service label lettering","Schrift des Wartungsetiketts"]),
])
