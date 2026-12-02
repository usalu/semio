"""🎨 Laminated glass stands in a bolted steel shoe."""
from garden import draw

PALETTE = {
    "steel": ("steel", "neutral-tint-pale", .8),
    "glass": ("glass", "shadow-blue", .8),
    "pad": ("elastomer", "neutral-tint", .8),
}


def scale50(p):
    p.cloud("sole", "shoe", "steel", 2, (0, 0, 0, 0.15, 1, 16), (0, 0.015, 0, 0.15, 1, 16))
    p.cloud("cheeki", "shoe", "steel", 6, (-0.0285, 0.015, 0, 0.0075, 1, 16), (-0.0285, 0.125, 0, 0.0075, 1, 16))
    p.cloud("cheeko", "shoe", "steel", 6, (0.0285, 0.015, 0, 0.0075, 1, 16), (0.0285, 0.125, 0, 0.0075, 1, 16))
    p.cloud("glass", "panel", "glass", 4, (0, 0.025, 0, 0.011, 0.98, 16), (0, 1.08, 0, 0.011, 0.98, 16))
    p.cloud("cap", "panel", "steel", 7, (0, 1.077, 0, 0.02, 1, 16), (0, 1.1, 0, 0.02, 1, 16))
    p.cloud("gasket", "shoe", "pad", 5, (-0.016, 0.025, 0, 0.004, 0.98, 16), (-0.016, 0.123, 0, 0.004, 0.98, 16))
    p.dab("bolt100", "shoe", "pad", 7, (-0.04, 0.075, -0.9), (0.011, 0.01, 0.01))
    p.dab("bolt400", "shoe", "pad", 7, (-0.04, 0.075, -0.6), (0.011, 0.01, 0.01))
    p.dab("bolt700", "shoe", "pad", 7, (-0.04, 0.075, -0.3), (0.011, 0.01, 0.01))
    p.dab("bolt1000", "shoe", "pad", 7, (-0.04, 0.075, 0), (0.011, 0.01, 0.01))
    p.dab("bolt1300", "shoe", "pad", 7, (-0.04, 0.075, 0.3), (0.011, 0.01, 0.01))
    p.dab("bolt1600", "shoe", "pad", 7, (-0.04, 0.075, 0.6), (0.011, 0.01, 0.01))
    p.dab("bolt1900", "shoe", "pad", 7, (-0.04, 0.075, 0.9), (0.011, 0.01, 0.01))


def scale100(p):
    p.cloud("sole", "shoe", "steel", 2, (0, 0, 0, 0.15, 1, 16), (0, 0.015, 0, 0.15, 1, 16))
    p.cloud("cheeki", "shoe", "steel", 6, (-0.0285, 0.015, 0, 0.0075, 1, 16), (-0.0285, 0.125, 0, 0.0075, 1, 16))
    p.cloud("cheeko", "shoe", "steel", 6, (0.0285, 0.015, 0, 0.0075, 1, 16), (0.0285, 0.125, 0, 0.0075, 1, 16))
    p.cloud("glass", "panel", "glass", 4, (0, 0.025, 0, 0.011, 0.98, 16), (0, 1.08, 0, 0.011, 0.98, 16))
    p.cloud("cap", "panel", "steel", 7, (0, 1.077, 0, 0.02, 1, 16), (0, 1.1, 0, 0.02, 1, 16))
    p.cloud("gasket", "shoe", "pad", 5, (-0.016, 0.025, 0, 0.004, 0.98, 16), (-0.016, 0.123, 0, 0.004, 0.98, 16))
    p.dab("bolt100", "shoe", "pad", 7, (-0.04, 0.075, -0.9), (0.011, 0.01, 0.01))
    p.dab("bolt550", "shoe", "pad", 7, (-0.04, 0.075, -0.45), (0.011, 0.01, 0.01))
    p.dab("bolt1000", "shoe", "pad", 7, (-0.04, 0.075, 0), (0.011, 0.01, 0.01))
    p.dab("bolt1450", "shoe", "pad", 7, (-0.04, 0.075, 0.45), (0.011, 0.01, 0.01))
    p.dab("bolt1900", "shoe", "pad", 7, (-0.04, 0.075, 0.9), (0.011, 0.01, 0.01))


def scale200(p):
    p.cloud("sole", "shoe", "steel", 2, (0, 0, 0, 0.15, 1, 16), (0, 0.015, 0, 0.15, 1, 16))
    p.cloud("cheeki", "shoe", "steel", 6, (-0.0285, 0.015, 0, 0.0075, 1, 16), (-0.0285, 0.125, 0, 0.0075, 1, 16))
    p.cloud("cheeko", "shoe", "steel", 6, (0.0285, 0.015, 0, 0.0075, 1, 16), (0.0285, 0.125, 0, 0.0075, 1, 16))
    p.cloud("glass", "panel", "glass", 4, (0, 0.025, 0, 0.011, 0.98, 16), (0, 1.08, 0, 0.011, 0.98, 16))
    p.cloud("cap", "panel", "steel", 7, (0, 1.077, 0, 0.02, 1, 16), (0, 1.1, 0, 0.02, 1, 16))
    p.dab("bolt120", "shoe", "pad", 7, (-0.04, 0.075, -0.88), (0.011, 0.01, 0.01))
    p.dab("bolt1000", "shoe", "pad", 7, (-0.04, 0.075, 0), (0.011, 0.01, 0.01))
    p.dab("bolt1880", "shoe", "pad", 7, (-0.04, 0.075, 0.88), (0.011, 0.01, 0.01))


def scale500(p):
    p.cloud("sole", "shoe", "steel", 2, (0, 0, 0, 0.15, 1, 16), (0, 0.015, 0, 0.15, 1, 16))
    p.cloud("cheeki", "shoe", "steel", 6, (-0.0285, 0.015, 0, 0.0075, 1, 16), (-0.0285, 0.125, 0, 0.0075, 1, 16))
    p.cloud("cheeko", "shoe", "steel", 6, (0.0285, 0.015, 0, 0.0075, 1, 16), (0.0285, 0.125, 0, 0.0075, 1, 16))
    p.cloud("glass", "panel", "glass", 4, (0, 0.025, 0, 0.011, 0.98, 16), (0, 1.08, 0, 0.011, 0.98, 16))
    p.cloud("cap", "panel", "steel", 7, (0, 1.077, 0, 0.02, 1, 16), (0, 1.1, 0, 0.02, 1, 16))


draw("🧱️components/glass-balustrade", "shoe", PALETTE, [["Laminated glass stands in a bolted steel shoe","Verbundglas steht in einem verschraubten Stahlschuh"],["The narrow clamp spans the panel width","Die schmale Klemmung reicht über die Feldbreite"]], [
    (50, scale50, [0,0,0.15,1,0.005], ["Rubber gasket and bolt heads","Gummidichtung und Schraubenköpfe"], ["Weld beads merge into the clamp","Schweißnähte gehen in der Klemmung auf"]),
    (100, scale100, [0,0,0.15,1,0.005], ["Twin steel cheeks","Zwei Stahlwangen"], ["Weld beads merge into the clamp","Schweißnähte gehen in der Klemmung auf"]),
    (200, scale200, [0,0,0.15,1,0.005], ["A top cap wash","Eine Lasur am oberen Rand"], ["Weld beads merge into the clamp","Schweißnähte gehen in der Klemmung auf"]),
    (500, scale500, [0,0,0.15,1,0.005], ["Thin solid sheet","Dünne massive Scheibe"], ["Weld beads merge into the clamp","Schweißnähte gehen in der Klemmung auf"]),
])
