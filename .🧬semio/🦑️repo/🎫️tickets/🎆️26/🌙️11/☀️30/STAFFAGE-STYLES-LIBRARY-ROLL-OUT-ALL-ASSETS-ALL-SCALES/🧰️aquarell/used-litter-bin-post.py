"""🎨 A zinc bin pivots under a shallow rain hood"""
from garden import draw

PALETTE = {
    "metal": ("zinc-weathered", "shadow-blue", .78),
    "rust": ("steel-rusted", "burnt-sienna-pale", .85),
    "stone": ("concrete-weathered", "neutral-tint", .63),
    "paper": ("paperboard", "yellow-ochre-pale", .74),
}


def scale50(p):
    p.cloud("concrete-socket", "footing", "stone", 2, (0, -0.6, 0, 0.15, 0.15, 16), (0, 0.015, 0, 0.15, 0.15, 16))
    p.cloud("mounting-post", "post", "metal", 3, (0, -0.52, 0, 0.037, 0.036), (0, 1.22, 0, 0.038, 0.038))
    p.cloud("liner-shell", "liner-body", "metal", 5, (0.249, 0.435, 0, 0.15, 0.152), (0.245, 0.49, 0, 0.171, 0.172), (0.242, 0.63, 0.003, 0.177, 0.178), (0.25, 1.027, 0, 0.191, 0.192), (0.25, 1.054, 0, 0.195, 0.195))
    p.cloud("rolled-rusty-heel", "liner-body", "rust", 6, (0.249, 0.428, 0, 0.148, 0.154), (0.249, 0.457, 0, 0.164, 0.165))
    p.cloud("interior-shadow", "liner-body", "rust", 6, (0.25, 1.051, 0, 0.175, 0.176), (0.25, 1.056, 0, 0.177, 0.178))
    p.cloud("shallow-conical-hood", "hood", "metal", 7, (0.25, 1.211, 0, 0.214, 0.215), (0.25, 1.224, 0, 0.215, 0.215), (0.25, 1.279, 0, 0.025, 0.026))
    p.cloud("tattered-label", "liner-body", "paper", 7, (0.416, 0.762, -0.0025, 0.005, 0.0405, 16), (0.416, 0.82, -0.0025, 0.005, 0.0405, 16))
    p.branch("dripping-rust", "liner-body", "rust", 7, (0.408, 0.502, 0.041, 0.005), (0.418, 0.579, 0.043, 0.004), (0.414, 0.616, 0.047, 0.003))


def scale100(p):
    p.cloud("concrete-socket", "footing", "stone", 2, (0, -0.6, 0, 0.15, 0.15, 16), (0, 0.015, 0, 0.15, 0.15, 16))
    p.cloud("mounting-post", "post", "metal", 3, (0, -0.52, 0, 0.037, 0.036), (0, 1.22, 0, 0.038, 0.038))
    p.cloud("liner-shell", "liner-body", "metal", 5, (0.249, 0.435, 0, 0.15, 0.152), (0.245, 0.49, 0, 0.171, 0.172), (0.242, 0.63, 0.003, 0.177, 0.178), (0.25, 1.027, 0, 0.191, 0.192), (0.25, 1.054, 0, 0.195, 0.195))
    p.cloud("rolled-rusty-heel", "liner-body", "rust", 6, (0.249, 0.428, 0, 0.148, 0.154), (0.249, 0.457, 0, 0.164, 0.165))
    p.cloud("interior-shadow", "liner-body", "rust", 6, (0.25, 1.051, 0, 0.175, 0.176), (0.25, 1.056, 0, 0.177, 0.178))
    p.cloud("shallow-conical-hood", "hood", "metal", 7, (0.25, 1.211, 0, 0.214, 0.215), (0.25, 1.224, 0, 0.215, 0.215), (0.25, 1.279, 0, 0.025, 0.026))
    p.cloud("tattered-label", "liner-body", "paper", 7, (0.416, 0.762, -0.0025, 0.005, 0.0405, 16), (0.416, 0.82, -0.0025, 0.005, 0.0405, 16))


def scale200(p):
    p.cloud("concrete-socket", "footing", "stone", 2, (0, -0.6, 0, 0.15, 0.15, 16), (0, 0.015, 0, 0.15, 0.15, 16))
    p.cloud("mounting-post", "post", "metal", 3, (0, -0.52, 0, 0.037, 0.036), (0, 1.22, 0, 0.038, 0.038))
    p.cloud("liner-shell", "liner-body", "metal", 5, (0.249, 0.435, 0, 0.15, 0.152), (0.245, 0.49, 0, 0.171, 0.172), (0.242, 0.63, 0.003, 0.177, 0.178), (0.25, 1.027, 0, 0.191, 0.192), (0.25, 1.054, 0, 0.195, 0.195))
    p.cloud("rolled-rusty-heel", "liner-body", "rust", 6, (0.249, 0.428, 0, 0.148, 0.154), (0.249, 0.457, 0, 0.164, 0.165))
    p.cloud("interior-shadow", "liner-body", "rust", 6, (0.25, 1.051, 0, 0.175, 0.176), (0.25, 1.056, 0, 0.177, 0.178))
    p.cloud("shallow-conical-hood", "hood", "metal", 7, (0.25, 1.211, 0, 0.214, 0.215), (0.25, 1.224, 0, 0.215, 0.215), (0.25, 1.279, 0, 0.025, 0.026))
    p.cloud("tattered-label", "liner-body", "paper", 7, (0.416, 0.762, -0.0025, 0.005, 0.0405, 16), (0.416, 0.82, -0.0025, 0.005, 0.0405, 16))


def scale500(p):
    p.cloud("concrete-socket", "footing", "stone", 2, (0, -0.6, 0, 0.15, 0.15, 16), (0, 0.015, 0, 0.15, 0.15, 16))
    p.cloud("mounting-post", "post", "metal", 3, (0, -0.52, 0, 0.037, 0.036), (0, 1.22, 0, 0.038, 0.038))
    p.cloud("liner-shell", "liner-body", "metal", 5, (0.249, 0.435, 0, 0.15, 0.152), (0.245, 0.49, 0, 0.171, 0.172), (0.242, 0.63, 0.003, 0.177, 0.178), (0.25, 1.027, 0, 0.191, 0.192), (0.25, 1.054, 0, 0.195, 0.195))
    p.cloud("rolled-rusty-heel", "liner-body", "rust", 6, (0.249, 0.428, 0, 0.148, 0.154), (0.249, 0.457, 0, 0.164, 0.165))
    p.cloud("interior-shadow", "liner-body", "rust", 6, (0.25, 1.051, 0, 0.175, 0.176), (0.25, 1.056, 0, 0.177, 0.178))
    p.cloud("shallow-conical-hood", "hood", "metal", 7, (0.25, 1.211, 0, 0.214, 0.215), (0.25, 1.224, 0, 0.215, 0.215), (0.25, 1.279, 0, 0.025, 0.026))


draw("🪑️objects/used-litter-bin-post", "footing", PALETTE, [["A zinc bin pivots under a shallow rain hood","Ein Zinkeimer kippt unter einem flachen Regendach"],["A rust band sits below the dented liner","Ein Rostband sitzt unter dem verbeulten Einsatz"]], [
    (50, scale50, [0.13,0,0.26,0.18,0.004], ["Rust and a paper scar break the zinc","Rost und Papierrest unterbrechen das Zink"], ["Individual pits blend into the zinc","Einzelne Narben gehen im Zink auf"]),
    (100, scale100, [0.13,0,0.26,0.18,0.004], ["An uneven ring marks the foot","Ein ungleicher Ring markiert den Fuß"], ["Individual pits blend into the zinc","Einzelne Narben gehen im Zink auf"]),
    (200, scale200, [0.13,0,0.26,0.18,0.004], ["The hood projects over the opening","Das Dach ragt über die Öffnung"], ["Individual pits blend into the zinc","Einzelne Narben gehen im Zink auf"]),
    (500, scale500, [0.13,0,0.26,0.18,0.004], ["The hood and liner remain separate","Dach und Einsatz bleiben getrennt"], ["Individual pits blend into the zinc","Einzelne Narben gehen im Zink auf"]),
])
