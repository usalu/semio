"""🎨 A green cast post carries a golden lantern"""
from garden import draw

PALETTE = {
    "base": ("concrete-weathered", "neutral-tint", .64),
    "pole": ("cast-aluminium-painted", "sap-green", .79),
    "glass": ("polycarbonate-yellowed", "yellow-ochre-pale", .69),
    "clear": ("polycarbonate-new", "paper", .82),
    "cap": ("aluminium-6060-painted", "sap-green", .88),
    "door": ("aluminium-bare-oxidised", "shadow-blue", .78),
}


def scale50(p):
    p.cloud("foundation", "foundation", "base", 1, (0, 0, 0, 0.235, 0.235), (0, 0.091, 0, 0.222, 0.222))
    p.cloud("hinged-column", "column", "pole", 3, (0, 0.09, 0, 0.16, 0.16), (0, 0.167, 0, 0.156, 0.156), (0, 0.27, 0, 0.11, 0.11), (0, 0.89, 0, 0.096, 0.096), (0, 1.052, 0, 0.069, 0.069), (0, 3.54, 0, 0.048, 0.048), (0, 3.65, 0, 0.076, 0.076))
    p.cloud("lantern-basket", "lantern", "cap", 4, (0, 3.635, 0, 0.068, 0.068), (0, 3.77, 0, 0.125, 0.125), (0, 3.826, 0, 0.155, 0.155))
    p.cloud("honey-glazing", "lantern", "glass", 5, (0, 3.811, 0, 0.129, 0.129, 3), (0, 4.274, 0, 0.219, 0.219, 3))
    p.branch("mullion-0", "lantern", "pole", 6, (0.129, 3.817, 0, 0.007), (0.219, 4.278, 0, 0.008))
    p.branch("mullion-1", "lantern", "pole", 6, (0.09122, 3.817, 0.09122, 0.007), (0.15486, 4.278, 0.15486, 0.008))
    p.branch("mullion-2", "lantern", "pole", 6, (0, 3.817, 0.129, 0.007), (0, 4.278, 0.219, 0.008))
    p.branch("mullion-3", "lantern", "pole", 6, (-0.09122, 3.817, 0.09122, 0.007), (-0.15486, 4.278, 0.15486, 0.008))
    p.branch("mullion-4", "lantern", "pole", 6, (-0.129, 3.817, 0, 0.007), (-0.219, 4.278, 0, 0.008))
    p.branch("mullion-5", "lantern", "pole", 6, (-0.09122, 3.817, -0.09122, 0.007), (-0.15486, 4.278, -0.15486, 0.008))
    p.branch("mullion-6", "lantern", "pole", 6, (0, 3.817, -0.129, 0.007), (0, 4.278, -0.219, 0.008))
    p.branch("mullion-7", "lantern", "pole", 6, (0.09122, 3.817, -0.09122, 0.007), (0.15486, 4.278, -0.15486, 0.008))
    p.cloud("umbrella-cap", "lantern", "cap", 7, (0, 4.271, 0, 0.23, 0.23), (0, 4.303, 0, 0.245, 0.245), (0, 4.43, 0, 0.154, 0.154), (0, 4.507, 0, 0.05, 0.05), (0, 4.53, 0, 0.038, 0.038))
    p.dab("finial", "lantern", "cap", 8, (0, 4.575, 0), (0.045, 0.065, 0.045))
    p.cloud("access-door", "door", "door", 4, (-0.112, 0.32, 0, 0.003, 0.052, 16), (-0.112, 0.659, 0, 0.003, 0.052, 16))


def scale100(p):
    p.cloud("foundation", "foundation", "base", 1, (0, 0, 0, 0.235, 0.235), (0, 0.091, 0, 0.222, 0.222))
    p.cloud("hinged-column", "column", "pole", 3, (0, 0.09, 0, 0.16, 0.16), (0, 0.167, 0, 0.156, 0.156), (0, 0.27, 0, 0.11, 0.11), (0, 0.89, 0, 0.096, 0.096), (0, 1.052, 0, 0.069, 0.069), (0, 3.54, 0, 0.048, 0.048), (0, 3.65, 0, 0.076, 0.076))
    p.cloud("lantern-basket", "lantern", "cap", 4, (0, 3.635, 0, 0.068, 0.068), (0, 3.77, 0, 0.125, 0.125), (0, 3.826, 0, 0.155, 0.155))
    p.cloud("honey-glazing", "lantern", "glass", 5, (0, 3.811, 0, 0.129, 0.129, 3), (0, 4.274, 0, 0.219, 0.219, 3))
    p.branch("mullion-0", "lantern", "pole", 6, (0.129, 3.817, 0, 0.007), (0.219, 4.278, 0, 0.008))
    p.branch("mullion-1", "lantern", "pole", 6, (0.0645, 3.817, 0.11172, 0.007), (0.1095, 4.278, 0.18966, 0.008))
    p.branch("mullion-2", "lantern", "pole", 6, (-0.0645, 3.817, 0.11172, 0.007), (-0.1095, 4.278, 0.18966, 0.008))
    p.branch("mullion-3", "lantern", "pole", 6, (-0.129, 3.817, 0, 0.007), (-0.219, 4.278, 0, 0.008))
    p.branch("mullion-4", "lantern", "pole", 6, (-0.0645, 3.817, -0.11172, 0.007), (-0.1095, 4.278, -0.18966, 0.008))
    p.branch("mullion-5", "lantern", "pole", 6, (0.0645, 3.817, -0.11172, 0.007), (0.1095, 4.278, -0.18966, 0.008))
    p.cloud("umbrella-cap", "lantern", "cap", 7, (0, 4.271, 0, 0.23, 0.23), (0, 4.303, 0, 0.245, 0.245), (0, 4.43, 0, 0.154, 0.154), (0, 4.507, 0, 0.05, 0.05), (0, 4.53, 0, 0.038, 0.038))
    p.dab("finial", "lantern", "cap", 8, (0, 4.575, 0), (0.045, 0.065, 0.045))
    p.cloud("access-door", "door", "door", 4, (-0.112, 0.32, 0, 0.003, 0.052, 16), (-0.112, 0.659, 0, 0.003, 0.052, 16))


def scale200(p):
    p.cloud("foundation", "foundation", "base", 1, (0, 0, 0, 0.235, 0.235), (0, 0.091, 0, 0.222, 0.222))
    p.cloud("hinged-column", "column", "pole", 3, (0, 0.09, 0, 0.16, 0.16), (0, 0.167, 0, 0.156, 0.156), (0, 0.27, 0, 0.11, 0.11), (0, 0.89, 0, 0.096, 0.096), (0, 1.052, 0, 0.069, 0.069), (0, 3.54, 0, 0.048, 0.048), (0, 3.65, 0, 0.076, 0.076))
    p.cloud("lantern-basket", "lantern", "cap", 4, (0, 3.635, 0, 0.068, 0.068), (0, 3.77, 0, 0.125, 0.125), (0, 3.826, 0, 0.155, 0.155))
    p.cloud("honey-glazing", "lantern", "glass", 5, (0, 3.811, 0, 0.129, 0.129, 3), (0, 4.274, 0, 0.219, 0.219, 3))
    p.branch("mullion-0", "lantern", "pole", 6, (0.129, 3.817, 0, 0.007), (0.219, 4.278, 0, 0.008))
    p.branch("mullion-1", "lantern", "pole", 6, (0, 3.817, 0.129, 0.007), (0, 4.278, 0.219, 0.008))
    p.branch("mullion-2", "lantern", "pole", 6, (-0.129, 3.817, 0, 0.007), (-0.219, 4.278, 0, 0.008))
    p.branch("mullion-3", "lantern", "pole", 6, (0, 3.817, -0.129, 0.007), (0, 4.278, -0.219, 0.008))
    p.cloud("umbrella-cap", "lantern", "cap", 7, (0, 4.271, 0, 0.23, 0.23), (0, 4.303, 0, 0.245, 0.245), (0, 4.43, 0, 0.154, 0.154), (0, 4.507, 0, 0.05, 0.05), (0, 4.53, 0, 0.038, 0.038))
    p.dab("finial", "lantern", "cap", 8, (0, 4.575, 0), (0.045, 0.065, 0.045))


def scale500(p):
    p.cloud("foundation", "foundation", "base", 1, (0, 0, 0, 0.235, 0.235), (0, 0.091, 0, 0.222, 0.222))
    p.cloud("hinged-column", "column", "pole", 3, (0, 0.09, 0, 0.16, 0.16), (0, 0.167, 0, 0.156, 0.156), (0, 0.27, 0, 0.11, 0.11), (0, 0.89, 0, 0.096, 0.096), (0, 1.052, 0, 0.069, 0.069), (0, 3.54, 0, 0.048, 0.048), (0, 3.65, 0, 0.076, 0.076))
    p.cloud("lantern-basket", "lantern", "cap", 4, (0, 3.635, 0, 0.068, 0.068), (0, 3.77, 0, 0.125, 0.125), (0, 3.826, 0, 0.155, 0.155))
    p.cloud("honey-glazing", "lantern", "glass", 5, (0, 3.811, 0, 0.129, 0.129, 3), (0, 4.274, 0, 0.219, 0.219, 3))
    p.branch("mullion-0", "lantern", "pole", 6, (0.129, 3.817, 0, 0.007), (0.219, 4.278, 0, 0.008))
    p.branch("mullion-1", "lantern", "pole", 6, (0, 3.817, 0.129, 0.007), (0, 4.278, 0.219, 0.008))
    p.branch("mullion-2", "lantern", "pole", 6, (-0.129, 3.817, 0, 0.007), (-0.219, 4.278, 0, 0.008))
    p.branch("mullion-3", "lantern", "pole", 6, (0, 3.817, -0.129, 0.007), (0, 4.278, -0.219, 0.008))
    p.cloud("umbrella-cap", "lantern", "cap", 7, (0, 4.271, 0, 0.23, 0.23), (0, 4.303, 0, 0.245, 0.245), (0, 4.43, 0, 0.154, 0.154), (0, 4.507, 0, 0.05, 0.05), (0, 4.53, 0, 0.038, 0.038))
    p.dab("finial", "lantern", "cap", 8, (0, 4.575, 0), (0.045, 0.065, 0.045))


draw("🪑️objects/used-park-lantern", "foundation", PALETTE, [["A green cast post carries a golden lantern","Ein grüner Gussmast trägt eine goldene Laterne"],["The flared glass tapers into a finial","Das ausgestellte Glas läuft in einer Spitze aus"]], [
    (50, scale50, [0,0,0.225,0.22,0.006], ["Dark ribs divide the glazing","Dunkle Rippen gliedern die Verglasung"], ["Tiny chips merge into green pigment","Kleine Abplatzer gehen im grünen Pigment auf"]),
    (100, scale100, [0,0,0.225,0.22,0.006], ["A pale pane marks the replacement","Eine helle Scheibe markiert den Ersatz"], ["Tiny chips merge into green pigment","Kleine Abplatzer gehen im grünen Pigment auf"]),
    (200, scale200, [0,0,0.225,0.22,0.006], ["The flared glass tapers into a finial","Das ausgestellte Glas läuft in einer Spitze aus"], ["Tiny chips merge into green pigment","Kleine Abplatzer gehen im grünen Pigment auf"]),
    (500, scale500, [0,0,0.225,0.22,0.006], ["A green cast post carries a golden lantern","Ein grüner Gussmast trägt eine goldene Laterne"], ["Tiny chips merge into green pigment","Kleine Abplatzer gehen im grünen Pigment auf"]),
])
