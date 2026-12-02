"""🎨 Rolled steel column on timber bearers."""
from garden import draw

PALETTE = {
    "paint": ("steel-painted", "shadow-blue", .8),
    "flange": ("steel-painted", "ultramarine-pale", .8),
    "rust": ("steel-rusted", "burnt-sienna", .8),
    "timber": ("softwood-weathered", "yellow-ochre", .8),
    "sling": ("polyester-sling", "alizarin", .8),
}


def scale50(p):
    p.cloud("bearer-a", "bearer-a", "timber", 1, (0.7, 0, 0, 0.08, 0.5, 16), (0.7, 0.16, 0, 0.08, 0.5, 16))
    p.cloud("bearer-b", "bearer-b", "timber", 1, (2.9, 0, 0, 0.08, 0.5, 16), (2.9, 0.16, 0, 0.08, 0.5, 16))
    p.cloud("web", "column", "paint", 3, (1.8025, 0.17, 0, 1.7775, 0.014, 16), (1.8025, 0.35, 0, 1.7775, 0.014, 16))
    p.cloud("flange-0p16", "column", "flange", 4, (1.8025, 0.16, 0, 1.7775, 0.125, 16), (1.8025, 0.178, 0, 1.7775, 0.125, 16))
    p.cloud("flange-0p344", "column", "flange", 4, (1.8025, 0.344, 0, 1.7775, 0.125, 16), (1.8025, 0.362, 0, 1.7775, 0.125, 16))
    p.cloud("base", "base-plate", "rust", 5, (0.0145, 0.06, 0, 0.0145, 0.15, 16), (0.0145, 0.46, 0, 0.0145, 0.15, 16))
    p.cloud("cap", "head-plate", "paint", 5, (3.59, 0.14, 0, 0.01, 0.11, 16), (3.59, 0.38, 0, 0.01, 0.11, 16))
    p.cloud("free-strap", "sling", "sling", 6, (2.17, 0.36, 0, 0.513, 0.013, 16), (2.17, 0.385, 0, 0.513, 0.013, 16))
    p.cloud("stiffener-minus-0p087", "base-plate", "rust", 5, (0.102, 0.185, -0.087, 0.073, 0.004, 16), (0.102, 0.338, -0.087, 0.073, 0.004, 16))
    p.cloud("stiffener-minus-0p044", "base-plate", "rust", 5, (0.102, 0.185, -0.044, 0.073, 0.004, 16), (0.102, 0.338, -0.044, 0.073, 0.004, 16))
    p.cloud("stiffener-0p044", "base-plate", "rust", 5, (0.102, 0.185, 0.044, 0.073, 0.004, 16), (0.102, 0.338, 0.044, 0.073, 0.004, 16))
    p.cloud("stiffener-0p087", "base-plate", "rust", 5, (0.102, 0.185, 0.087, 0.073, 0.004, 16), (0.102, 0.338, 0.087, 0.073, 0.004, 16))


def scale100(p):
    p.cloud("bearer-a", "bearer-a", "timber", 1, (0.7, 0, 0, 0.08, 0.5, 16), (0.7, 0.16, 0, 0.08, 0.5, 16))
    p.cloud("bearer-b", "bearer-b", "timber", 1, (2.9, 0, 0, 0.08, 0.5, 16), (2.9, 0.16, 0, 0.08, 0.5, 16))
    p.cloud("web", "column", "paint", 3, (1.8025, 0.17, 0, 1.7775, 0.014, 16), (1.8025, 0.35, 0, 1.7775, 0.014, 16))
    p.cloud("flange-0p16", "column", "flange", 4, (1.8025, 0.16, 0, 1.7775, 0.125, 16), (1.8025, 0.178, 0, 1.7775, 0.125, 16))
    p.cloud("flange-0p344", "column", "flange", 4, (1.8025, 0.344, 0, 1.7775, 0.125, 16), (1.8025, 0.362, 0, 1.7775, 0.125, 16))
    p.cloud("base", "base-plate", "rust", 5, (0.0145, 0.06, 0, 0.0145, 0.15, 16), (0.0145, 0.46, 0, 0.0145, 0.15, 16))
    p.cloud("cap", "head-plate", "paint", 5, (3.59, 0.14, 0, 0.01, 0.11, 16), (3.59, 0.38, 0, 0.01, 0.11, 16))
    p.cloud("free-strap", "sling", "sling", 6, (2.17, 0.36, 0, 0.513, 0.013, 16), (2.17, 0.385, 0, 0.513, 0.013, 16))
    p.cloud("stiffener-minus-0p08", "base-plate", "rust", 5, (0.102, 0.185, -0.08, 0.073, 0.004, 16), (0.102, 0.338, -0.08, 0.073, 0.004, 16))
    p.cloud("stiffener-0p08", "base-plate", "rust", 5, (0.102, 0.185, 0.08, 0.073, 0.004, 16), (0.102, 0.338, 0.08, 0.073, 0.004, 16))


def scale200(p):
    p.cloud("bearer-a", "bearer-a", "timber", 1, (0.7, 0, 0, 0.08, 0.5, 16), (0.7, 0.16, 0, 0.08, 0.5, 16))
    p.cloud("bearer-b", "bearer-b", "timber", 1, (2.9, 0, 0, 0.08, 0.5, 16), (2.9, 0.16, 0, 0.08, 0.5, 16))
    p.cloud("web", "column", "paint", 3, (1.8025, 0.17, 0, 1.7775, 0.014, 16), (1.8025, 0.35, 0, 1.7775, 0.014, 16))
    p.cloud("flange-0p16", "column", "flange", 4, (1.8025, 0.16, 0, 1.7775, 0.125, 16), (1.8025, 0.178, 0, 1.7775, 0.125, 16))
    p.cloud("flange-0p344", "column", "flange", 4, (1.8025, 0.344, 0, 1.7775, 0.125, 16), (1.8025, 0.362, 0, 1.7775, 0.125, 16))
    p.cloud("base", "base-plate", "rust", 5, (0.0145, 0.06, 0, 0.0145, 0.15, 16), (0.0145, 0.46, 0, 0.0145, 0.15, 16))
    p.cloud("cap", "head-plate", "paint", 5, (3.59, 0.14, 0, 0.01, 0.11, 16), (3.59, 0.38, 0, 0.01, 0.11, 16))
    p.cloud("free-strap", "sling", "sling", 6, (2.17, 0.36, 0, 0.513, 0.013, 16), (2.17, 0.385, 0, 0.513, 0.013, 16))
    p.cloud("stiffener-minus-0p06", "base-plate", "rust", 5, (0.102, 0.185, -0.06, 0.073, 0.004, 16), (0.102, 0.338, -0.06, 0.073, 0.004, 16))
    p.cloud("stiffener-0p06", "base-plate", "rust", 5, (0.102, 0.185, 0.06, 0.073, 0.004, 16), (0.102, 0.338, 0.06, 0.073, 0.004, 16))


def scale500(p):
    p.cloud("bearer-a", "bearer-a", "timber", 1, (0.7, 0, 0, 0.08, 0.5, 16), (0.7, 0.16, 0, 0.08, 0.5, 16))
    p.cloud("bearer-b", "bearer-b", "timber", 1, (2.9, 0, 0, 0.08, 0.5, 16), (2.9, 0.16, 0, 0.08, 0.5, 16))
    p.cloud("web", "column", "paint", 3, (1.8025, 0.17, 0, 1.7775, 0.014, 16), (1.8025, 0.35, 0, 1.7775, 0.014, 16))
    p.cloud("flange-0p16", "column", "flange", 4, (1.8025, 0.16, 0, 1.7775, 0.125, 16), (1.8025, 0.178, 0, 1.7775, 0.125, 16))
    p.cloud("flange-0p344", "column", "flange", 4, (1.8025, 0.344, 0, 1.7775, 0.125, 16), (1.8025, 0.362, 0, 1.7775, 0.125, 16))
    p.cloud("base", "base-plate", "rust", 5, (0.0145, 0.06, 0, 0.0145, 0.15, 16), (0.0145, 0.46, 0, 0.0145, 0.15, 16))
    p.cloud("cap", "head-plate", "paint", 5, (3.59, 0.14, 0, 0.01, 0.11, 16), (3.59, 0.38, 0, 0.01, 0.11, 16))
    p.cloud("free-strap", "sling", "sling", 6, (2.17, 0.36, 0, 0.513, 0.013, 16), (2.17, 0.385, 0, 0.513, 0.013, 16))
    p.cloud("stiffener-0", "base-plate", "rust", 5, (0.102, 0.185, 0, 0.073, 0.004, 16), (0.102, 0.338, 0, 0.073, 0.004, 16))


draw("🧱️components/reclaimed-steel-column", "column", PALETTE, [["Rolled steel column on timber bearers","Walzstahlstütze auf Lagerhölzern"],["Square baseplate opposite a small cap","Quadratischer Fuß gegenüber kleiner Kopfplatte"]], [
    (50, scale50, [1.8,0,1.8,0.5,0.012], ["Stiffeners and sling loops","Rippen und Gurtschlaufen"], ["Fine paint loss","Feine Lackschäden"]),
    (100, scale100, [1.8,0,1.8,0.5,0.012], ["Bolted end and exposed web","Verschraubtes Ende und freier Steg"], ["Fine paint loss","Feine Lackschäden"]),
    (200, scale200, [1.8,0,1.8,0.5,0.012], ["Broad flanges","Breite Flansche"], ["Fine paint loss","Feine Lackschäden"]),
    (500, scale500, [1.8,0,1.8,0.5,0.012], ["Column between end plates","Stütze zwischen Endplatten"], ["Fine paint loss","Feine Lackschäden"]),
])
