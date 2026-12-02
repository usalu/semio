"""🎨 Timber roof truss between two trestles."""
from garden import draw

PALETTE = {
    "wood": ("softwood-weathered", "burnt-sienna-pale", .8),
    "grain": ("softwood-weathered", "yellow-ochre", .8),
    "plate": ("steel-primed", "shadow-blue", .8),
    "stand": ("softwood-sawn", "yellow-ochre-pale", .8),
    "band": ("polyester-sling", "alizarin", .8),
    "metal": ("chain-steel", "neutral-tint", .8),
}


def scale50(p):
    p.cloud("tie", "truss", "wood", 4, (4.7, 0.12, 0, 4.7, 0.04, 16), (4.7, 0.3, 0, 4.7, 0.04, 16))
    p.branch("rafter-l", "top-chord-l", "grain", 5, (0.28, 0.36, 0, 0.077), (4.7, 2.44, 0, 0.077))
    p.branch("rafter-r", "top-chord-r", "grain", 5, (9.12, 0.36, 0, 0.077), (4.7, 2.44, 0, 0.077))
    p.branch("web-bf", "web-bf", "wood", 4, (2.45, 1.26, 0, 0.05), (3.2, 0.3, 0, 0.05))
    p.branch("web-fc", "web-fc", "wood", 4, (3.2, 0.3, 0, 0.05), (4.7, 2.31, 0, 0.05))
    p.branch("web-gc", "web-gc", "wood", 4, (6.2, 0.3, 0, 0.05), (4.7, 2.31, 0, 0.05))
    p.branch("web-gd", "web-gd", "wood", 4, (6.2, 0.3, 0, 0.05), (6.95, 1.26, 0, 0.05))
    p.cloud("foot-l", "trestle-l", "stand", 1, (2, 0, 0, 0.06, 0.75, 16), (2, 0.11, 0, 0.06, 0.75, 16))
    p.branch("leg-l-0p65", "trestle-l", "stand", 2, (2, 0.05, -0.65, 0.05), (2, 1.11, 0, 0.05))
    p.branch("leg-l0p65", "trestle-l", "stand", 2, (2, 0.05, 0.65, 0.05), (2, 1.11, 0, 0.05))
    p.branch("chain-l", "chain-l", "metal", 7, (2.71, 1.55, 0, 0.012), (4.7, 2.55, 0, 0.012))
    p.cloud("strap-l", "eye-l", "band", 7, (2.71, 1.535, 0, 0.03, 0.024, 16), (2.71, 1.57, 0, 0.03, 0.024, 16))
    p.cloud("fishplate-l", "top-chord-l", "plate", 6, (2.71, 1.28, -0.047, 0.2, 0.007, 16), (2.71, 1.47, -0.047, 0.2, 0.007, 16))
    p.cloud("foot-r", "trestle-r", "stand", 1, (7.4, 0, 0, 0.06, 0.75, 16), (7.4, 0.11, 0, 0.06, 0.75, 16))
    p.branch("leg-r-0p65", "trestle-r", "stand", 2, (7.4, 0.05, -0.65, 0.05), (7.4, 1.11, 0, 0.05))
    p.branch("leg-r0p65", "trestle-r", "stand", 2, (7.4, 0.05, 0.65, 0.05), (7.4, 1.11, 0, 0.05))
    p.branch("chain-r", "chain-r", "metal", 7, (6.69, 1.55, 0, 0.012), (4.7, 2.55, 0, 0.012))
    p.cloud("strap-r", "eye-r", "band", 7, (6.69, 1.535, 0, 0.03, 0.024, 16), (6.69, 1.57, 0, 0.03, 0.024, 16))
    p.cloud("fishplate-r", "top-chord-r", "plate", 6, (6.69, 1.28, -0.047, 0.2, 0.007, 16), (6.69, 1.47, -0.047, 0.2, 0.007, 16))
    p.cloud("link", "master-link", "metal", 7, (4.7615, 2.497, 0, 0.0575, 0.035, 16), (4.7615, 2.564, 0, 0.0575, 0.035, 16))


def scale100(p):
    p.cloud("tie", "truss", "wood", 4, (4.7, 0.12, 0, 4.7, 0.04, 16), (4.7, 0.3, 0, 4.7, 0.04, 16))
    p.branch("rafter-l", "top-chord-l", "grain", 5, (0.28, 0.36, 0, 0.077), (4.7, 2.44, 0, 0.077))
    p.branch("rafter-r", "top-chord-r", "grain", 5, (9.12, 0.36, 0, 0.077), (4.7, 2.44, 0, 0.077))
    p.branch("web-bf", "web-bf", "wood", 4, (2.45, 1.26, 0, 0.05), (3.2, 0.3, 0, 0.05))
    p.branch("web-fc", "web-fc", "wood", 4, (3.2, 0.3, 0, 0.05), (4.7, 2.31, 0, 0.05))
    p.branch("web-gc", "web-gc", "wood", 4, (6.2, 0.3, 0, 0.05), (4.7, 2.31, 0, 0.05))
    p.branch("web-gd", "web-gd", "wood", 4, (6.2, 0.3, 0, 0.05), (6.95, 1.26, 0, 0.05))
    p.cloud("foot-l", "trestle-l", "stand", 1, (2, 0, 0, 0.06, 0.75, 16), (2, 0.11, 0, 0.06, 0.75, 16))
    p.branch("leg-l-0p65", "trestle-l", "stand", 2, (2, 0.05, -0.65, 0.05), (2, 1.11, 0, 0.05))
    p.branch("leg-l0p65", "trestle-l", "stand", 2, (2, 0.05, 0.65, 0.05), (2, 1.11, 0, 0.05))
    p.branch("chain-l", "chain-l", "metal", 7, (2.71, 1.55, 0, 0.012), (4.7, 2.55, 0, 0.012))
    p.cloud("strap-l", "eye-l", "band", 7, (2.71, 1.535, 0, 0.03, 0.024, 16), (2.71, 1.57, 0, 0.03, 0.024, 16))
    p.cloud("fishplate-l", "top-chord-l", "plate", 6, (2.71, 1.28, -0.047, 0.2, 0.007, 16), (2.71, 1.47, -0.047, 0.2, 0.007, 16))
    p.cloud("foot-r", "trestle-r", "stand", 1, (7.4, 0, 0, 0.06, 0.75, 16), (7.4, 0.11, 0, 0.06, 0.75, 16))
    p.branch("leg-r-0p65", "trestle-r", "stand", 2, (7.4, 0.05, -0.65, 0.05), (7.4, 1.11, 0, 0.05))
    p.branch("leg-r0p65", "trestle-r", "stand", 2, (7.4, 0.05, 0.65, 0.05), (7.4, 1.11, 0, 0.05))
    p.branch("chain-r", "chain-r", "metal", 7, (6.69, 1.55, 0, 0.012), (4.7, 2.55, 0, 0.012))
    p.cloud("strap-r", "eye-r", "band", 7, (6.69, 1.535, 0, 0.03, 0.024, 16), (6.69, 1.57, 0, 0.03, 0.024, 16))
    p.cloud("fishplate-r", "top-chord-r", "plate", 6, (6.69, 1.28, -0.047, 0.2, 0.007, 16), (6.69, 1.47, -0.047, 0.2, 0.007, 16))
    p.cloud("link", "master-link", "metal", 7, (4.7615, 2.497, 0, 0.0575, 0.035, 16), (4.7615, 2.564, 0, 0.0575, 0.035, 16))


def scale200(p):
    p.cloud("tie", "truss", "wood", 4, (4.7, 0.12, 0, 4.7, 0.04, 16), (4.7, 0.3, 0, 4.7, 0.04, 16))
    p.branch("rafter-l", "top-chord-l", "grain", 5, (0.28, 0.36, 0, 0.077), (4.7, 2.44, 0, 0.077))
    p.branch("rafter-r", "top-chord-r", "grain", 5, (9.12, 0.36, 0, 0.077), (4.7, 2.44, 0, 0.077))
    p.branch("web-bf", "web-bf", "wood", 4, (2.45, 1.26, 0, 0.05), (3.2, 0.3, 0, 0.05))
    p.branch("web-fc", "web-fc", "wood", 4, (3.2, 0.3, 0, 0.05), (4.7, 2.31, 0, 0.05))
    p.branch("web-gc", "web-gc", "wood", 4, (6.2, 0.3, 0, 0.05), (4.7, 2.31, 0, 0.05))
    p.branch("web-gd", "web-gd", "wood", 4, (6.2, 0.3, 0, 0.05), (6.95, 1.26, 0, 0.05))
    p.cloud("foot-l", "trestle-l", "stand", 1, (2, 0, 0, 0.06, 0.75, 16), (2, 0.11, 0, 0.06, 0.75, 16))
    p.branch("leg-l-0p65", "trestle-l", "stand", 2, (2, 0.05, -0.65, 0.05), (2, 1.11, 0, 0.05))
    p.branch("leg-l0p65", "trestle-l", "stand", 2, (2, 0.05, 0.65, 0.05), (2, 1.11, 0, 0.05))
    p.branch("chain-l", "chain-l", "metal", 7, (2.71, 1.55, 0, 0.012), (4.7, 2.55, 0, 0.012))
    p.cloud("strap-l", "eye-l", "band", 7, (2.71, 1.535, 0, 0.03, 0.024, 16), (2.71, 1.57, 0, 0.03, 0.024, 16))
    p.cloud("fishplate-l", "top-chord-l", "plate", 6, (2.71, 1.28, -0.047, 0.2, 0.007, 16), (2.71, 1.47, -0.047, 0.2, 0.007, 16))
    p.cloud("foot-r", "trestle-r", "stand", 1, (7.4, 0, 0, 0.06, 0.75, 16), (7.4, 0.11, 0, 0.06, 0.75, 16))
    p.branch("leg-r-0p65", "trestle-r", "stand", 2, (7.4, 0.05, -0.65, 0.05), (7.4, 1.11, 0, 0.05))
    p.branch("leg-r0p65", "trestle-r", "stand", 2, (7.4, 0.05, 0.65, 0.05), (7.4, 1.11, 0, 0.05))
    p.branch("chain-r", "chain-r", "metal", 7, (6.69, 1.55, 0, 0.012), (4.7, 2.55, 0, 0.012))
    p.cloud("strap-r", "eye-r", "band", 7, (6.69, 1.535, 0, 0.03, 0.024, 16), (6.69, 1.57, 0, 0.03, 0.024, 16))
    p.cloud("fishplate-r", "top-chord-r", "plate", 6, (6.69, 1.28, -0.047, 0.2, 0.007, 16), (6.69, 1.47, -0.047, 0.2, 0.007, 16))
    p.cloud("link", "master-link", "metal", 7, (4.7615, 2.497, 0, 0.0575, 0.035, 16), (4.7615, 2.564, 0, 0.0575, 0.035, 16))


def scale500(p):
    p.cloud("tie", "truss", "wood", 4, (4.7, 0.12, 0, 4.7, 0.04, 16), (4.7, 0.3, 0, 4.7, 0.04, 16))
    p.branch("rafter-l", "top-chord-l", "grain", 5, (0.28, 0.36, 0, 0.077), (4.7, 2.44, 0, 0.077))
    p.branch("rafter-r", "top-chord-r", "grain", 5, (9.12, 0.36, 0, 0.077), (4.7, 2.44, 0, 0.077))
    p.branch("web-bf", "web-bf", "wood", 4, (2.45, 1.26, 0, 0.05), (3.2, 0.3, 0, 0.05))
    p.branch("web-fc", "web-fc", "wood", 4, (3.2, 0.3, 0, 0.05), (4.7, 2.31, 0, 0.05))
    p.branch("web-gc", "web-gc", "wood", 4, (6.2, 0.3, 0, 0.05), (4.7, 2.31, 0, 0.05))
    p.branch("web-gd", "web-gd", "wood", 4, (6.2, 0.3, 0, 0.05), (6.95, 1.26, 0, 0.05))
    p.cloud("foot-l", "trestle-l", "stand", 1, (2, 0, 0, 0.06, 0.75, 16), (2, 0.11, 0, 0.06, 0.75, 16))
    p.branch("leg-l-0p65", "trestle-l", "stand", 2, (2, 0.05, -0.65, 0.05), (2, 1.11, 0, 0.05))
    p.branch("leg-l0p65", "trestle-l", "stand", 2, (2, 0.05, 0.65, 0.05), (2, 1.11, 0, 0.05))
    p.branch("chain-l", "chain-l", "metal", 7, (2.71, 1.55, 0, 0.012), (4.7, 2.55, 0, 0.012))
    p.cloud("strap-l", "eye-l", "band", 7, (2.71, 1.535, 0, 0.03, 0.024, 16), (2.71, 1.57, 0, 0.03, 0.024, 16))
    p.cloud("foot-r", "trestle-r", "stand", 1, (7.4, 0, 0, 0.06, 0.75, 16), (7.4, 0.11, 0, 0.06, 0.75, 16))
    p.branch("leg-r-0p65", "trestle-r", "stand", 2, (7.4, 0.05, -0.65, 0.05), (7.4, 1.11, 0, 0.05))
    p.branch("leg-r0p65", "trestle-r", "stand", 2, (7.4, 0.05, 0.65, 0.05), (7.4, 1.11, 0, 0.05))
    p.branch("chain-r", "chain-r", "metal", 7, (6.69, 1.55, 0, 0.012), (4.7, 2.55, 0, 0.012))
    p.cloud("strap-r", "eye-r", "band", 7, (6.69, 1.535, 0, 0.03, 0.024, 16), (6.69, 1.57, 0, 0.03, 0.024, 16))
    p.cloud("link", "master-link", "metal", 7, (4.7615, 2.497, 0, 0.0575, 0.035, 16), (4.7615, 2.564, 0, 0.0575, 0.035, 16))


draw("🧱️components/reclaimed-timber-roof-truss", "truss", PALETTE, [["Timber roof truss between two trestles","Holzdachbinder zwischen zwei Böcken"],["Twin roof chords meet above four internal webs","Zwei Obergurte über vier Innenstäben"]], [
    (50, scale50, [4.7,0,4.7,0.75,0.02], ["Gussets and lifting chains","Knotenbleche und Hebeketten"], ["Individual nail heads","Einzelne Nagelköpfe"]),
    (100, scale100, [4.7,0,4.7,0.75,0.02], ["Webs and trestle feet","Innenstäbe und Bockfüße"], ["Individual nail heads","Einzelne Nagelköpfe"]),
    (200, scale200, [4.7,0,4.7,0.75,0.02], ["Triangulated timber outline","Dreieckiger Fachwerkumriss"], ["Individual nail heads","Einzelne Nagelköpfe"]),
    (500, scale500, [4.7,0,4.7,0.75,0.02], ["Open pitched truss","Offener Dachbinder"], ["Individual nail heads","Einzelne Nagelköpfe"]),
])
