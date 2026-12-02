"""🎨 A tall uplighter sits on a square of cardboard"""
from garden import draw

PALETTE = {
    "board": ("cardboard", "yellow-ochre-pale", .8),
    "post": ("steel-black", "neutral-tint", .8),
    "bowl": ("glass-yellowed", "yellow-ochre-pale", .8),
    "chrome": ("chrome-steel", "shadow-blue", .8),
    "flex": ("pvc-cable", "sepia", .8),
    "plug": ("pp-white", "paper", .8),
}


def scale50(p):
    p.cloud("card", "cardboard", "board", 1, (0, 0, 0, 0.225, 0.225, 16), (0, 0.007, 0, 0.225, 0.225, 16))
    p.cloud("weighted-base", "lamp", "post", 3, (0, 0.007, 0, 0.145, 0.145), (0, 0.028, 0, 0.144, 0.144), (0, 0.063, 0, 0.117, 0.117), (0, 0.077, 0, 0.036, 0.036))
    p.cloud("stem", "lamp", "post", 4, (0, 0.063, 0, 0.014, 0.014), (0, 1.636, 0, 0.014, 0.014))
    p.cloud("sleeve550", "lamp", "chrome", 5, (0, 0.55, 0, 0.017, 0.017), (0, 0.574, 0, 0.017, 0.017))
    p.cloud("sleeve976", "lamp", "chrome", 5, (0, 0.976, 0, 0.017, 0.017), (0, 1, 0, 0.017, 0.017))
    p.cloud("sleeve1300", "lamp", "chrome", 5, (0, 1.3, 0, 0.017, 0.017), (0, 1.324, 0, 0.017, 0.017))
    p.dab("adjuster", "knob", "post", 6, (0.027, 1, 0), (0.013, 0.015, 0.015))
    p.cloud("reflector", "head", "chrome", 5, (0, 1.611, 0, 0.023, 0.023), (0, 1.689, 0, 0.063, 0.063), (0, 1.742, 0, 0.081, 0.081))
    p.cloud("glass-bowl", "bowl", "bowl", 6, (0, 1.708, 0, 0.055, 0.055), (0, 1.74, 0, 0.108, 0.107), (0, 1.792, 0, 0.176, 0.178), (0, 1.806, 0, 0.178, 0.18))
    p.branch("lead", "cable", "flex", 2, (-0.139, 0.014, 0, 0.004), (-0.64, 0.004, 0, 0.004))
    p.branch("riser", "riser", "flex", 2, (-0.644, 0.004, 0, 0.003), (-0.943, 0.004, 0, 0.003))
    p.cloud("plug", "plug", "plug", 3, (-0.9655, -0.002, 0, 0.0235, 0.017, 16), (-0.9655, 0.019, 0, 0.0235, 0.017, 16))


def scale100(p):
    p.cloud("card", "cardboard", "board", 1, (0, 0, 0, 0.225, 0.225, 16), (0, 0.007, 0, 0.225, 0.225, 16))
    p.cloud("weighted-base", "lamp", "post", 3, (0, 0.007, 0, 0.145, 0.145), (0, 0.028, 0, 0.144, 0.144), (0, 0.063, 0, 0.117, 0.117), (0, 0.077, 0, 0.036, 0.036))
    p.cloud("stem", "lamp", "post", 4, (0, 0.063, 0, 0.014, 0.014), (0, 1.636, 0, 0.014, 0.014))
    p.cloud("sleeve550", "lamp", "chrome", 5, (0, 0.55, 0, 0.017, 0.017), (0, 0.574, 0, 0.017, 0.017))
    p.cloud("sleeve976", "lamp", "chrome", 5, (0, 0.976, 0, 0.017, 0.017), (0, 1, 0, 0.017, 0.017))
    p.dab("adjuster", "knob", "post", 6, (0.027, 1, 0), (0.013, 0.015, 0.015))
    p.cloud("reflector", "head", "chrome", 5, (0, 1.611, 0, 0.023, 0.023), (0, 1.689, 0, 0.063, 0.063), (0, 1.742, 0, 0.081, 0.081))
    p.cloud("glass-bowl", "bowl", "bowl", 6, (0, 1.708, 0, 0.055, 0.055), (0, 1.74, 0, 0.108, 0.107), (0, 1.792, 0, 0.176, 0.178), (0, 1.806, 0, 0.178, 0.18))
    p.branch("lead", "cable", "flex", 2, (-0.139, 0.014, 0, 0.004), (-0.64, 0.004, 0, 0.004))
    p.branch("riser", "riser", "flex", 2, (-0.644, 0.004, 0, 0.003), (-0.943, 0.004, 0, 0.003))
    p.cloud("plug", "plug", "plug", 3, (-0.9655, -0.002, 0, 0.0235, 0.017, 16), (-0.9655, 0.019, 0, 0.0235, 0.017, 16))


def scale200(p):
    p.cloud("card", "cardboard", "board", 1, (0, 0, 0, 0.225, 0.225, 16), (0, 0.007, 0, 0.225, 0.225, 16))
    p.cloud("weighted-base", "lamp", "post", 3, (0, 0.007, 0, 0.145, 0.145), (0, 0.028, 0, 0.144, 0.144), (0, 0.063, 0, 0.117, 0.117), (0, 0.077, 0, 0.036, 0.036))
    p.cloud("stem", "lamp", "post", 4, (0, 0.063, 0, 0.014, 0.014), (0, 1.636, 0, 0.014, 0.014))
    p.cloud("sleeve976", "lamp", "chrome", 5, (0, 0.976, 0, 0.017, 0.017), (0, 1, 0, 0.017, 0.017))
    p.dab("adjuster", "knob", "post", 6, (0.027, 1, 0), (0.013, 0.015, 0.015))
    p.cloud("reflector", "head", "chrome", 5, (0, 1.611, 0, 0.023, 0.023), (0, 1.689, 0, 0.063, 0.063), (0, 1.742, 0, 0.081, 0.081))
    p.cloud("glass-bowl", "bowl", "bowl", 6, (0, 1.708, 0, 0.055, 0.055), (0, 1.74, 0, 0.108, 0.107), (0, 1.792, 0, 0.176, 0.178), (0, 1.806, 0, 0.178, 0.18))
    p.branch("lead", "cable", "flex", 2, (-0.139, 0.014, 0, 0.004), (-0.64, 0.004, 0, 0.004))
    p.branch("riser", "riser", "flex", 2, (-0.644, 0.004, 0, 0.003), (-0.943, 0.004, 0, 0.003))
    p.cloud("plug", "plug", "plug", 3, (-0.9655, -0.002, 0, 0.0235, 0.017, 16), (-0.9655, 0.019, 0, 0.0235, 0.017, 16))


def scale500(p):
    p.cloud("card", "cardboard", "board", 1, (0, 0, 0, 0.225, 0.225, 16), (0, 0.007, 0, 0.225, 0.225, 16))
    p.cloud("weighted-base", "lamp", "post", 3, (0, 0.007, 0, 0.145, 0.145), (0, 0.028, 0, 0.144, 0.144), (0, 0.063, 0, 0.117, 0.117), (0, 0.077, 0, 0.036, 0.036))
    p.cloud("stem", "lamp", "post", 4, (0, 0.063, 0, 0.014, 0.014), (0, 1.636, 0, 0.014, 0.014))
    p.dab("adjuster", "knob", "post", 6, (0.027, 1, 0), (0.013, 0.015, 0.015))
    p.cloud("reflector", "head", "chrome", 5, (0, 1.611, 0, 0.023, 0.023), (0, 1.689, 0, 0.063, 0.063), (0, 1.742, 0, 0.081, 0.081))
    p.cloud("glass-bowl", "bowl", "bowl", 6, (0, 1.708, 0, 0.055, 0.055), (0, 1.74, 0, 0.108, 0.107), (0, 1.792, 0, 0.176, 0.178), (0, 1.806, 0, 0.178, 0.18))
    p.branch("lead", "cable", "flex", 2, (-0.139, 0.014, 0, 0.004), (-0.64, 0.004, 0, 0.004))
    p.branch("riser", "riser", "flex", 2, (-0.644, 0.004, 0, 0.003), (-0.943, 0.004, 0, 0.003))
    p.cloud("plug", "plug", "plug", 3, (-0.9655, -0.002, 0, 0.0235, 0.017, 16), (-0.9655, 0.019, 0, 0.0235, 0.017, 16))


draw("🔌️appliances/used-floor-lamp", "ground", PALETTE, [["A tall uplighter sits on a square of cardboard","Ein hoher Deckenfluter steht auf einem Stück Karton"],["A shallow glass bowl crowns a narrow black stem","Eine flache Glasschale krönt ein schmales schwarzes Rohr"]], [
    (50, scale50, [-0.39,0,0.61,0.23,0.004], ["Adjuster and couplers","Drehknopf und Muffen"], ["Fine cord print disappears","Die Kabelbeschriftung entfällt"]),
    (100, scale100, [-0.39,0,0.61,0.23,0.004], ["A rim above the reflector","Ein Rand über dem Reflektor"], ["Fine cord print disappears","Die Kabelbeschriftung entfällt"]),
    (200, scale200, [-0.39,0,0.61,0.23,0.004], ["A floor-level plug","Ein Stecker auf dem Boden"], ["Fine cord print disappears","Die Kabelbeschriftung entfällt"]),
    (500, scale500, [-0.39,0,0.61,0.23,0.004], ["A pole and flared bowl","Mast und ausgestellte Schale"], ["Fine cord print disappears","Die Kabelbeschriftung entfällt"]),
])
