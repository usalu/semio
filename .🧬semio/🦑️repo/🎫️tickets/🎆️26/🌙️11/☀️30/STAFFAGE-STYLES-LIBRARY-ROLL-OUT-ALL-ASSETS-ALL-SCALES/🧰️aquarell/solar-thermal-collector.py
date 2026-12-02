"""🎨 Inclined solar thermal collector on a freestanding rack."""
from garden import draw

PALETTE = {
    "stand": ("galvanised-steel", "neutral-tint-pale", .8),
    "frame": ("anodised-aluminium", "shadow-blue", .8),
    "glass": ("solar-glass", "ultramarine-pale", .8),
    "absorber": ("selective-absorber", "neutral-tint", .8),
    "copper": ("copper", "burnt-sienna", .8),
}


def scale50(p):
    p.cloud("sleeper-minus-0p435", "stand", "stand", 1, (0, 0, -0.435, 0.75, 0.015, 16), (0, 0.025, -0.435, 0.75, 0.015, 16))
    p.cloud("post-minus-0p55-0p435", "stand", "stand", 2, (-0.55, 0.025, -0.435, 0.014, 0.014, 16), (-0.55, 1.1, -0.435, 0.014, 0.014, 16))
    p.cloud("post-0p495-0p435", "stand", "stand", 2, (0.495, 0.025, -0.435, 0.014, 0.014, 16), (0.495, 0.365, -0.435, 0.014, 0.014, 16))
    p.cloud("sleeper-0p435", "stand", "stand", 1, (0, 0, 0.435, 0.75, 0.015, 16), (0, 0.025, 0.435, 0.75, 0.015, 16))
    p.cloud("post-minus-0p550p435", "stand", "stand", 2, (-0.55, 0.025, 0.435, 0.014, 0.014, 16), (-0.55, 1.1, 0.435, 0.014, 0.014, 16))
    p.cloud("post-0p4950p435", "stand", "stand", 2, (0.495, 0.025, 0.435, 0.014, 0.014, 16), (0.495, 0.365, 0.435, 0.014, 0.014, 16))
    p.cloud("housing", "housing", "frame", 3, (0.802, 0.181, 0, 0.043, 0.5, 16), (-0.802, 1.338, 0, 0.043, 0.5, 16))
    p.cloud("absorber", "absorber", "absorber", 4, (0.768, 0.251, 0, 0.025, 0.455, 16), (-0.755, 1.362, 0, 0.025, 0.455, 16))
    p.cloud("glazing", "glass", "glass", 5, (0.823, 0.262, 0, 0.018, 0.495, 16), (-0.775, 1.406, 0, 0.018, 0.495, 16))
    p.branch("header-minus-0p775", "headers", "copper", 6, (-0.775, 1.355, -0.5, 0.014), (-0.775, 1.355, 0.5, 0.014))
    p.branch("header-0p792", "headers", "copper", 6, (0.792, 0.257, -0.5, 0.014), (0.792, 0.257, 0.5, 0.014))
    p.branch("riser-0", "absorber", "copper", 4, (0.769, 0.257, -0.41, 0.006), (-0.763, 1.36, -0.41, 0.006))
    p.branch("riser-1", "absorber", "copper", 4, (0.769, 0.257, -0.27333, 0.006), (-0.763, 1.36, -0.27333, 0.006))
    p.branch("riser-2", "absorber", "copper", 4, (0.769, 0.257, -0.13667, 0.006), (-0.763, 1.36, -0.13667, 0.006))
    p.branch("riser-3", "absorber", "copper", 4, (0.769, 0.257, 0, 0.006), (-0.763, 1.36, 0, 0.006))
    p.branch("riser-4", "absorber", "copper", 4, (0.769, 0.257, 0.13667, 0.006), (-0.763, 1.36, 0.13667, 0.006))
    p.branch("riser-5", "absorber", "copper", 4, (0.769, 0.257, 0.27333, 0.006), (-0.763, 1.36, 0.27333, 0.006))
    p.branch("riser-6", "absorber", "copper", 4, (0.769, 0.257, 0.41, 0.006), (-0.763, 1.36, 0.41, 0.006))


def scale100(p):
    p.cloud("sleeper-minus-0p435", "stand", "stand", 1, (0, 0, -0.435, 0.75, 0.015, 16), (0, 0.025, -0.435, 0.75, 0.015, 16))
    p.cloud("post-minus-0p55-0p435", "stand", "stand", 2, (-0.55, 0.025, -0.435, 0.014, 0.014, 16), (-0.55, 1.1, -0.435, 0.014, 0.014, 16))
    p.cloud("post-0p495-0p435", "stand", "stand", 2, (0.495, 0.025, -0.435, 0.014, 0.014, 16), (0.495, 0.365, -0.435, 0.014, 0.014, 16))
    p.cloud("sleeper-0p435", "stand", "stand", 1, (0, 0, 0.435, 0.75, 0.015, 16), (0, 0.025, 0.435, 0.75, 0.015, 16))
    p.cloud("post-minus-0p550p435", "stand", "stand", 2, (-0.55, 0.025, 0.435, 0.014, 0.014, 16), (-0.55, 1.1, 0.435, 0.014, 0.014, 16))
    p.cloud("post-0p4950p435", "stand", "stand", 2, (0.495, 0.025, 0.435, 0.014, 0.014, 16), (0.495, 0.365, 0.435, 0.014, 0.014, 16))
    p.cloud("housing", "housing", "frame", 3, (0.802, 0.181, 0, 0.043, 0.5, 16), (-0.802, 1.338, 0, 0.043, 0.5, 16))
    p.cloud("absorber", "absorber", "absorber", 4, (0.768, 0.251, 0, 0.025, 0.455, 16), (-0.755, 1.362, 0, 0.025, 0.455, 16))
    p.cloud("glazing", "glass", "glass", 5, (0.823, 0.262, 0, 0.018, 0.495, 16), (-0.775, 1.406, 0, 0.018, 0.495, 16))
    p.branch("header-minus-0p775", "headers", "copper", 6, (-0.775, 1.355, -0.5, 0.014), (-0.775, 1.355, 0.5, 0.014))
    p.branch("header-0p792", "headers", "copper", 6, (0.792, 0.257, -0.5, 0.014), (0.792, 0.257, 0.5, 0.014))
    p.branch("riser-0", "absorber", "copper", 4, (0.769, 0.257, -0.41, 0.006), (-0.763, 1.36, -0.41, 0.006))
    p.branch("riser-1", "absorber", "copper", 4, (0.769, 0.257, -0.205, 0.006), (-0.763, 1.36, -0.205, 0.006))
    p.branch("riser-2", "absorber", "copper", 4, (0.769, 0.257, 0, 0.006), (-0.763, 1.36, 0, 0.006))
    p.branch("riser-3", "absorber", "copper", 4, (0.769, 0.257, 0.205, 0.006), (-0.763, 1.36, 0.205, 0.006))
    p.branch("riser-4", "absorber", "copper", 4, (0.769, 0.257, 0.41, 0.006), (-0.763, 1.36, 0.41, 0.006))


def scale200(p):
    p.cloud("sleeper-minus-0p435", "stand", "stand", 1, (0, 0, -0.435, 0.75, 0.015, 16), (0, 0.025, -0.435, 0.75, 0.015, 16))
    p.cloud("post-minus-0p55-0p435", "stand", "stand", 2, (-0.55, 0.025, -0.435, 0.014, 0.014, 16), (-0.55, 1.1, -0.435, 0.014, 0.014, 16))
    p.cloud("post-0p495-0p435", "stand", "stand", 2, (0.495, 0.025, -0.435, 0.014, 0.014, 16), (0.495, 0.365, -0.435, 0.014, 0.014, 16))
    p.cloud("sleeper-0p435", "stand", "stand", 1, (0, 0, 0.435, 0.75, 0.015, 16), (0, 0.025, 0.435, 0.75, 0.015, 16))
    p.cloud("post-minus-0p550p435", "stand", "stand", 2, (-0.55, 0.025, 0.435, 0.014, 0.014, 16), (-0.55, 1.1, 0.435, 0.014, 0.014, 16))
    p.cloud("post-0p4950p435", "stand", "stand", 2, (0.495, 0.025, 0.435, 0.014, 0.014, 16), (0.495, 0.365, 0.435, 0.014, 0.014, 16))
    p.cloud("housing", "housing", "frame", 3, (0.802, 0.181, 0, 0.043, 0.5, 16), (-0.802, 1.338, 0, 0.043, 0.5, 16))
    p.cloud("absorber", "absorber", "absorber", 4, (0.768, 0.251, 0, 0.025, 0.455, 16), (-0.755, 1.362, 0, 0.025, 0.455, 16))
    p.cloud("glazing", "glass", "glass", 5, (0.823, 0.262, 0, 0.018, 0.495, 16), (-0.775, 1.406, 0, 0.018, 0.495, 16))
    p.branch("header-minus-0p775", "headers", "copper", 6, (-0.775, 1.355, -0.5, 0.014), (-0.775, 1.355, 0.5, 0.014))
    p.branch("header-0p792", "headers", "copper", 6, (0.792, 0.257, -0.5, 0.014), (0.792, 0.257, 0.5, 0.014))
    p.branch("riser-0", "absorber", "copper", 4, (0.769, 0.257, -0.41, 0.006), (-0.763, 1.36, -0.41, 0.006))
    p.branch("riser-1", "absorber", "copper", 4, (0.769, 0.257, 0, 0.006), (-0.763, 1.36, 0, 0.006))
    p.branch("riser-2", "absorber", "copper", 4, (0.769, 0.257, 0.41, 0.006), (-0.763, 1.36, 0.41, 0.006))


def scale500(p):
    p.cloud("sleeper-minus-0p435", "stand", "stand", 1, (0, 0, -0.435, 0.75, 0.015, 16), (0, 0.025, -0.435, 0.75, 0.015, 16))
    p.cloud("post-minus-0p55-0p435", "stand", "stand", 2, (-0.55, 0.025, -0.435, 0.014, 0.014, 16), (-0.55, 1.1, -0.435, 0.014, 0.014, 16))
    p.cloud("post-0p495-0p435", "stand", "stand", 2, (0.495, 0.025, -0.435, 0.014, 0.014, 16), (0.495, 0.365, -0.435, 0.014, 0.014, 16))
    p.cloud("sleeper-0p435", "stand", "stand", 1, (0, 0, 0.435, 0.75, 0.015, 16), (0, 0.025, 0.435, 0.75, 0.015, 16))
    p.cloud("post-minus-0p550p435", "stand", "stand", 2, (-0.55, 0.025, 0.435, 0.014, 0.014, 16), (-0.55, 1.1, 0.435, 0.014, 0.014, 16))
    p.cloud("post-0p4950p435", "stand", "stand", 2, (0.495, 0.025, 0.435, 0.014, 0.014, 16), (0.495, 0.365, 0.435, 0.014, 0.014, 16))
    p.cloud("housing", "housing", "frame", 3, (0.802, 0.181, 0, 0.043, 0.5, 16), (-0.802, 1.338, 0, 0.043, 0.5, 16))
    p.cloud("absorber", "absorber", "absorber", 4, (0.768, 0.251, 0, 0.025, 0.455, 16), (-0.755, 1.362, 0, 0.025, 0.455, 16))
    p.cloud("glazing", "glass", "glass", 5, (0.823, 0.262, 0, 0.018, 0.495, 16), (-0.775, 1.406, 0, 0.018, 0.495, 16))
    p.branch("header-minus-0p775", "headers", "copper", 6, (-0.775, 1.355, -0.5, 0.014), (-0.775, 1.355, 0.5, 0.014))
    p.branch("header-0p792", "headers", "copper", 6, (0.792, 0.257, -0.5, 0.014), (0.792, 0.257, 0.5, 0.014))
    p.branch("riser-0", "absorber", "copper", 4, (0.769, 0.257, -0.41, 0.006), (-0.763, 1.36, -0.41, 0.006))
    p.branch("riser-1", "absorber", "copper", 4, (0.769, 0.257, 0.41, 0.006), (-0.763, 1.36, 0.41, 0.006))


draw("🏗️machinery/solar-thermal-collector", "stand", PALETTE, [["Inclined solar thermal collector on a freestanding rack","Geneigter Solarthermiekollektor auf freiem Gestell"],["Glazed absorber leans over two long foot rails","Verglaster Absorber über zwei langen Fußschienen"]], [
    (50, scale50, [0,0,0.85,0.5,0.009], ["Separate glazing and copper headers","Getrennte Verglasung und Kupfersammler"], ["Fine riser welds","Feine Rohrschweißnähte"]),
    (100, scale100, [0,0,0.85,0.5,0.009], ["Slim casing above the stand","Schlankes Gehäuse über dem Gestell"], ["Fine riser welds","Feine Rohrschweißnähte"]),
    (200, scale200, [0,0,0.85,0.5,0.009], ["Inclined panel on open legs","Geneigte Tafel auf offenen Beinen"], ["Fine riser welds","Feine Rohrschweißnähte"]),
    (500, scale500, [0,0,0.85,0.5,0.009], ["Tilted glazed collector","Geneigter Glaskollektor"], ["Fine riser welds","Feine Rohrschweißnähte"]),
])
