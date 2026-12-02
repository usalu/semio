"""🎨 Long nested trapezoidal sheets."""
from garden import draw

PALETTE = {
    "tin": ("galvanised-steel-weathered", "shadow-blue", .8),
    "ridge": ("galvanised-steel-weathered", "neutral-tint-pale", .8),
    "stick": ("softwood-weathered", "yellow-ochre", .8),
    "band": ("polyester-strapping", "sap-green", .8),
    "leg": ("polyester-round-sling", "alizarin", .8),
}


def scale50(p):
    p.cloud("timber-0", "bearer-1", "stick", 1, (0.9, 0, 0, 0.05, 0.6, 16), (0.9, 0.1, 0, 0.05, 0.6, 16))
    p.cloud("timber-1", "bearer-2", "stick", 1, (2.55, 0, 0, 0.05, 0.6, 16), (2.55, 0.1, 0, 0.05, 0.6, 16))
    p.cloud("timber-2", "bearer-3", "stick", 1, (3.45, 0, 0, 0.05, 0.6, 16), (3.45, 0.1, 0, 0.05, 0.6, 16))
    p.cloud("timber-3", "bearer-4", "stick", 1, (5.1, 0, 0, 0.05, 0.6, 16), (5.1, 0.1, 0, 0.05, 0.6, 16))
    p.cloud("nest", "bundle", "tin", 2, (3, 0.1, 0, 3, 0.535, 16), (3, 0.159, 0, 3, 0.535, 16))
    p.cloud("crown-0", "sheet-30", "ridge", 4, (3, 0.144, -0.503, 3, 0.032, 16), (3, 0.179, -0.503, 3, 0.032, 16))
    p.cloud("crown-1", "sheet-30", "ridge", 4, (3, 0.144, -0.38411, 3, 0.032, 16), (3, 0.179, -0.38411, 3, 0.032, 16))
    p.cloud("crown-2", "sheet-30", "ridge", 4, (3, 0.144, -0.26522, 3, 0.032, 16), (3, 0.179, -0.26522, 3, 0.032, 16))
    p.cloud("crown-3", "sheet-30", "ridge", 4, (3, 0.144, -0.14633, 3, 0.032, 16), (3, 0.179, -0.14633, 3, 0.032, 16))
    p.cloud("crown-4", "sheet-30", "ridge", 4, (3, 0.144, -0.02744, 3, 0.032, 16), (3, 0.179, -0.02744, 3, 0.032, 16))
    p.cloud("crown-5", "sheet-30", "ridge", 4, (3, 0.144, 0.09144, 3, 0.032, 16), (3, 0.179, 0.09144, 3, 0.032, 16))
    p.cloud("crown-6", "sheet-30", "ridge", 4, (3, 0.144, 0.21033, 3, 0.032, 16), (3, 0.179, 0.21033, 3, 0.032, 16))
    p.cloud("crown-7", "sheet-30", "ridge", 4, (3, 0.144, 0.32922, 3, 0.032, 16), (3, 0.179, 0.32922, 3, 0.032, 16))
    p.cloud("crown-8", "sheet-30", "ridge", 4, (3, 0.144, 0.44811, 3, 0.032, 16), (3, 0.179, 0.44811, 3, 0.032, 16))
    p.cloud("packing-0p3", "lashing", "stick", 5, (0.3, 0.179, 0, 0.05, 0.545, 16), (0.3, 0.256, 0, 0.05, 0.545, 16))
    p.cloud("strap-0p3", "lashing", "band", 6, (0.3, 0.251, 0, 0.017, 0.545, 16), (0.3, 0.279, 0, 0.017, 0.545, 16))
    p.cloud("packing-3", "lashing", "stick", 5, (3, 0.179, 0, 0.05, 0.545, 16), (3, 0.256, 0, 0.05, 0.545, 16))
    p.cloud("strap-3", "lashing", "band", 6, (3, 0.251, 0, 0.017, 0.545, 16), (3, 0.279, 0, 0.017, 0.545, 16))
    p.cloud("packing-5p7", "lashing", "stick", 5, (5.7, 0.179, 0, 0.05, 0.545, 16), (5.7, 0.256, 0, 0.05, 0.545, 16))
    p.cloud("strap-5p7", "lashing", "band", 6, (5.7, 0.251, 0, 0.017, 0.545, 16), (5.7, 0.279, 0, 0.017, 0.545, 16))
    p.cloud("leg-a", "sling-leg-a", "leg", 6, (1.1185, 0.178, 0, 0.3685, 0.025, 16), (1.1185, 0.195, 0, 0.3685, 0.025, 16))
    p.cloud("leg-b", "sling-leg-b", "leg", 6, (4.8815, 0.178, 0, 0.3685, 0.025, 16), (4.8815, 0.195, 0, 0.3685, 0.025, 16))


def scale100(p):
    p.cloud("timber-0", "bearer-1", "stick", 1, (0.9, 0, 0, 0.05, 0.6, 16), (0.9, 0.1, 0, 0.05, 0.6, 16))
    p.cloud("timber-1", "bearer-2", "stick", 1, (2.55, 0, 0, 0.05, 0.6, 16), (2.55, 0.1, 0, 0.05, 0.6, 16))
    p.cloud("timber-2", "bearer-3", "stick", 1, (3.45, 0, 0, 0.05, 0.6, 16), (3.45, 0.1, 0, 0.05, 0.6, 16))
    p.cloud("timber-3", "bearer-4", "stick", 1, (5.1, 0, 0, 0.05, 0.6, 16), (5.1, 0.1, 0, 0.05, 0.6, 16))
    p.cloud("nest", "bundle", "tin", 2, (3, 0.1, 0, 3, 0.535, 16), (3, 0.159, 0, 3, 0.535, 16))
    p.cloud("crown-0", "sheet-30", "ridge", 4, (3, 0.144, -0.503, 3, 0.032, 16), (3, 0.179, -0.503, 3, 0.032, 16))
    p.cloud("crown-1", "sheet-30", "ridge", 4, (3, 0.144, -0.35014, 3, 0.032, 16), (3, 0.179, -0.35014, 3, 0.032, 16))
    p.cloud("crown-2", "sheet-30", "ridge", 4, (3, 0.144, -0.19729, 3, 0.032, 16), (3, 0.179, -0.19729, 3, 0.032, 16))
    p.cloud("crown-3", "sheet-30", "ridge", 4, (3, 0.144, -0.04443, 3, 0.032, 16), (3, 0.179, -0.04443, 3, 0.032, 16))
    p.cloud("crown-4", "sheet-30", "ridge", 4, (3, 0.144, 0.10843, 3, 0.032, 16), (3, 0.179, 0.10843, 3, 0.032, 16))
    p.cloud("crown-5", "sheet-30", "ridge", 4, (3, 0.144, 0.26129, 3, 0.032, 16), (3, 0.179, 0.26129, 3, 0.032, 16))
    p.cloud("crown-6", "sheet-30", "ridge", 4, (3, 0.144, 0.41414, 3, 0.032, 16), (3, 0.179, 0.41414, 3, 0.032, 16))
    p.cloud("packing-0p3", "lashing", "stick", 5, (0.3, 0.179, 0, 0.05, 0.545, 16), (0.3, 0.256, 0, 0.05, 0.545, 16))
    p.cloud("strap-0p3", "lashing", "band", 6, (0.3, 0.251, 0, 0.017, 0.545, 16), (0.3, 0.279, 0, 0.017, 0.545, 16))
    p.cloud("packing-3", "lashing", "stick", 5, (3, 0.179, 0, 0.05, 0.545, 16), (3, 0.256, 0, 0.05, 0.545, 16))
    p.cloud("strap-3", "lashing", "band", 6, (3, 0.251, 0, 0.017, 0.545, 16), (3, 0.279, 0, 0.017, 0.545, 16))
    p.cloud("packing-5p7", "lashing", "stick", 5, (5.7, 0.179, 0, 0.05, 0.545, 16), (5.7, 0.256, 0, 0.05, 0.545, 16))
    p.cloud("strap-5p7", "lashing", "band", 6, (5.7, 0.251, 0, 0.017, 0.545, 16), (5.7, 0.279, 0, 0.017, 0.545, 16))
    p.cloud("leg-a", "sling-leg-a", "leg", 6, (1.1185, 0.178, 0, 0.3685, 0.025, 16), (1.1185, 0.195, 0, 0.3685, 0.025, 16))
    p.cloud("leg-b", "sling-leg-b", "leg", 6, (4.8815, 0.178, 0, 0.3685, 0.025, 16), (4.8815, 0.195, 0, 0.3685, 0.025, 16))


def scale200(p):
    p.cloud("timber-0", "bearer-1", "stick", 1, (0.9, 0, 0, 0.05, 0.6, 16), (0.9, 0.1, 0, 0.05, 0.6, 16))
    p.cloud("timber-1", "bearer-2", "stick", 1, (2.55, 0, 0, 0.05, 0.6, 16), (2.55, 0.1, 0, 0.05, 0.6, 16))
    p.cloud("timber-2", "bearer-3", "stick", 1, (3.45, 0, 0, 0.05, 0.6, 16), (3.45, 0.1, 0, 0.05, 0.6, 16))
    p.cloud("timber-3", "bearer-4", "stick", 1, (5.1, 0, 0, 0.05, 0.6, 16), (5.1, 0.1, 0, 0.05, 0.6, 16))
    p.cloud("nest", "bundle", "tin", 2, (3, 0.1, 0, 3, 0.535, 16), (3, 0.159, 0, 3, 0.535, 16))
    p.cloud("crown-0", "sheet-30", "ridge", 4, (3, 0.144, -0.503, 3, 0.032, 16), (3, 0.179, -0.503, 3, 0.032, 16))
    p.cloud("crown-1", "sheet-30", "ridge", 4, (3, 0.144, -0.289, 3, 0.032, 16), (3, 0.179, -0.289, 3, 0.032, 16))
    p.cloud("crown-2", "sheet-30", "ridge", 4, (3, 0.144, -0.075, 3, 0.032, 16), (3, 0.179, -0.075, 3, 0.032, 16))
    p.cloud("crown-3", "sheet-30", "ridge", 4, (3, 0.144, 0.139, 3, 0.032, 16), (3, 0.179, 0.139, 3, 0.032, 16))
    p.cloud("crown-4", "sheet-30", "ridge", 4, (3, 0.144, 0.353, 3, 0.032, 16), (3, 0.179, 0.353, 3, 0.032, 16))
    p.cloud("packing-0p3", "lashing", "stick", 5, (0.3, 0.179, 0, 0.05, 0.545, 16), (0.3, 0.256, 0, 0.05, 0.545, 16))
    p.cloud("strap-0p3", "lashing", "band", 6, (0.3, 0.251, 0, 0.017, 0.545, 16), (0.3, 0.279, 0, 0.017, 0.545, 16))
    p.cloud("packing-3", "lashing", "stick", 5, (3, 0.179, 0, 0.05, 0.545, 16), (3, 0.256, 0, 0.05, 0.545, 16))
    p.cloud("strap-3", "lashing", "band", 6, (3, 0.251, 0, 0.017, 0.545, 16), (3, 0.279, 0, 0.017, 0.545, 16))
    p.cloud("packing-5p7", "lashing", "stick", 5, (5.7, 0.179, 0, 0.05, 0.545, 16), (5.7, 0.256, 0, 0.05, 0.545, 16))
    p.cloud("strap-5p7", "lashing", "band", 6, (5.7, 0.251, 0, 0.017, 0.545, 16), (5.7, 0.279, 0, 0.017, 0.545, 16))
    p.cloud("leg-a", "sling-leg-a", "leg", 6, (1.1185, 0.178, 0, 0.3685, 0.025, 16), (1.1185, 0.195, 0, 0.3685, 0.025, 16))
    p.cloud("leg-b", "sling-leg-b", "leg", 6, (4.8815, 0.178, 0, 0.3685, 0.025, 16), (4.8815, 0.195, 0, 0.3685, 0.025, 16))


def scale500(p):
    p.cloud("timber-0", "bearer-1", "stick", 1, (0.9, 0, 0, 0.05, 0.6, 16), (0.9, 0.1, 0, 0.05, 0.6, 16))
    p.cloud("timber-1", "bearer-2", "stick", 1, (2.55, 0, 0, 0.05, 0.6, 16), (2.55, 0.1, 0, 0.05, 0.6, 16))
    p.cloud("timber-2", "bearer-3", "stick", 1, (3.45, 0, 0, 0.05, 0.6, 16), (3.45, 0.1, 0, 0.05, 0.6, 16))
    p.cloud("timber-3", "bearer-4", "stick", 1, (5.1, 0, 0, 0.05, 0.6, 16), (5.1, 0.1, 0, 0.05, 0.6, 16))
    p.cloud("nest", "bundle", "tin", 2, (3, 0.1, 0, 3, 0.535, 16), (3, 0.159, 0, 3, 0.535, 16))
    p.cloud("crown-0", "sheet-30", "ridge", 4, (3, 0.144, -0.503, 3, 0.032, 16), (3, 0.179, -0.503, 3, 0.032, 16))
    p.cloud("crown-1", "sheet-30", "ridge", 4, (3, 0.144, -0.14633, 3, 0.032, 16), (3, 0.179, -0.14633, 3, 0.032, 16))
    p.cloud("crown-2", "sheet-30", "ridge", 4, (3, 0.144, 0.21033, 3, 0.032, 16), (3, 0.179, 0.21033, 3, 0.032, 16))
    p.cloud("packing-0p3", "lashing", "stick", 5, (0.3, 0.179, 0, 0.05, 0.545, 16), (0.3, 0.256, 0, 0.05, 0.545, 16))
    p.cloud("strap-0p3", "lashing", "band", 6, (0.3, 0.251, 0, 0.017, 0.545, 16), (0.3, 0.279, 0, 0.017, 0.545, 16))
    p.cloud("packing-3", "lashing", "stick", 5, (3, 0.179, 0, 0.05, 0.545, 16), (3, 0.256, 0, 0.05, 0.545, 16))
    p.cloud("strap-3", "lashing", "band", 6, (3, 0.251, 0, 0.017, 0.545, 16), (3, 0.279, 0, 0.017, 0.545, 16))
    p.cloud("packing-5p7", "lashing", "stick", 5, (5.7, 0.179, 0, 0.05, 0.545, 16), (5.7, 0.256, 0, 0.05, 0.545, 16))
    p.cloud("strap-5p7", "lashing", "band", 6, (5.7, 0.251, 0, 0.017, 0.545, 16), (5.7, 0.279, 0, 0.017, 0.545, 16))
    p.cloud("leg-a", "sling-leg-a", "leg", 6, (1.1185, 0.178, 0, 0.3685, 0.025, 16), (1.1185, 0.195, 0, 0.3685, 0.025, 16))
    p.cloud("leg-b", "sling-leg-b", "leg", 6, (4.8815, 0.178, 0, 0.3685, 0.025, 16), (4.8815, 0.195, 0, 0.3685, 0.025, 16))


draw("🧱️components/reclaimed-trapezoidal-sheet-stack", "bundle", PALETTE, [["Long nested trapezoidal sheets","Lange gestapelte Trapezbleche"],["Four bearers carry a very shallow silvery pack","Vier Unterlagen tragen ein flaches silbernes Paket"]], [
    (50, scale50, [3,0,3,0.6,0.01], ["Raised corrugations and lashings","Hochsicken und Zurrgurte"], ["Fine zinc mottling","Feine Zinkflecken"]),
    (100, scale100, [3,0,3,0.6,0.01], ["Longitudinal sheet ridges","Längssicken der Bleche"], ["Fine zinc mottling","Feine Zinkflecken"]),
    (200, scale200, [3,0,3,0.6,0.01], ["Bundled galvanized pack","Verzinktes Blechpaket"], ["Fine zinc mottling","Feine Zinkflecken"]),
    (500, scale500, [3,0,3,0.6,0.01], ["Thin load on battens","Dünne Last auf Latten"], ["Fine zinc mottling","Feine Zinkflecken"]),
])
