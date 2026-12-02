"""🎨 Rust-coloured I beam with a bolted end cleat."""
from garden import draw

PALETTE = {
    "rust": ("steel-rusted", "burnt-sienna", .8),
    "web": ("steel-rusted", "burnt-sienna-pale", .8),
    "patina": ("steel-rusted", "sepia", .8),
    "timber": ("softwood-weathered", "yellow-ochre", .8),
}


def scale50(p):
    p.cloud("bearer-a", "bearer-a", "timber", 1, (1.25, 0, 0, 0.05, 0.3, 16), (1.25, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("bearer-b", "bearer-b", "timber", 1, (4.75, 0, 0, 0.05, 0.3, 16), (4.75, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("web", "beam", "web", 3, (3, 0.11, 0, 3, 0.006, 16), (3, 0.33, 0, 3, 0.006, 16))
    p.cloud("flange-0p1", "beam", "rust", 4, (3, 0.1, 0, 3, 0.053, 16), (3, 0.112, 0, 3, 0.053, 16))
    p.cloud("flange-0p328", "beam", "rust", 4, (3, 0.328, 0, 3, 0.053, 16), (3, 0.34, 0, 3, 0.053, 16))
    p.cloud("end-angle", "cleat", "patina", 5, (5.9925, 0.14, 0, 0.0155, 0.084, 16), (5.9925, 0.3, 0, 0.0155, 0.084, 16))
    p.cloud("oxidation-0", "beam", "patina", 5, (0.415, 0.145, -0.007, 0.045, 0.001, 16), (0.415, 0.162, -0.007, 0.045, 0.001, 16))
    p.cloud("oxidation-1", "beam", "patina", 5, (1.956, 0.159, -0.007, 0.056, 0.001, 16), (1.956, 0.181, -0.007, 0.056, 0.001, 16))
    p.cloud("oxidation-2", "beam", "patina", 5, (3.867, 0.173, -0.007, 0.067, 0.001, 16), (3.867, 0.2, -0.007, 0.067, 0.001, 16))
    p.cloud("oxidation-3", "beam", "patina", 5, (5.528, 0.187, -0.007, 0.078, 0.001, 16), (5.528, 0.219, -0.007, 0.078, 0.001, 16))


def scale100(p):
    p.cloud("bearer-a", "bearer-a", "timber", 1, (1.25, 0, 0, 0.05, 0.3, 16), (1.25, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("bearer-b", "bearer-b", "timber", 1, (4.75, 0, 0, 0.05, 0.3, 16), (4.75, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("web", "beam", "web", 3, (3, 0.11, 0, 3, 0.006, 16), (3, 0.33, 0, 3, 0.006, 16))
    p.cloud("flange-0p1", "beam", "rust", 4, (3, 0.1, 0, 3, 0.053, 16), (3, 0.112, 0, 3, 0.053, 16))
    p.cloud("flange-0p328", "beam", "rust", 4, (3, 0.328, 0, 3, 0.053, 16), (3, 0.34, 0, 3, 0.053, 16))
    p.cloud("end-angle", "cleat", "patina", 5, (5.9925, 0.14, 0, 0.0155, 0.084, 16), (5.9925, 0.3, 0, 0.0155, 0.084, 16))
    p.cloud("oxidation-0", "beam", "patina", 5, (0.415, 0.145, -0.007, 0.045, 0.001, 16), (0.415, 0.162, -0.007, 0.045, 0.001, 16))
    p.cloud("oxidation-1", "beam", "patina", 5, (1.956, 0.159, -0.007, 0.056, 0.001, 16), (1.956, 0.181, -0.007, 0.056, 0.001, 16))
    p.cloud("oxidation-2", "beam", "patina", 5, (3.867, 0.173, -0.007, 0.067, 0.001, 16), (3.867, 0.2, -0.007, 0.067, 0.001, 16))


def scale200(p):
    p.cloud("bearer-a", "bearer-a", "timber", 1, (1.25, 0, 0, 0.05, 0.3, 16), (1.25, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("bearer-b", "bearer-b", "timber", 1, (4.75, 0, 0, 0.05, 0.3, 16), (4.75, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("web", "beam", "web", 3, (3, 0.11, 0, 3, 0.006, 16), (3, 0.33, 0, 3, 0.006, 16))
    p.cloud("flange-0p1", "beam", "rust", 4, (3, 0.1, 0, 3, 0.053, 16), (3, 0.112, 0, 3, 0.053, 16))
    p.cloud("flange-0p328", "beam", "rust", 4, (3, 0.328, 0, 3, 0.053, 16), (3, 0.34, 0, 3, 0.053, 16))
    p.cloud("end-angle", "cleat", "patina", 5, (5.9925, 0.14, 0, 0.0155, 0.084, 16), (5.9925, 0.3, 0, 0.0155, 0.084, 16))
    p.cloud("oxidation-0", "beam", "patina", 5, (0.415, 0.145, -0.007, 0.045, 0.001, 16), (0.415, 0.162, -0.007, 0.045, 0.001, 16))
    p.cloud("oxidation-1", "beam", "patina", 5, (1.956, 0.159, -0.007, 0.056, 0.001, 16), (1.956, 0.181, -0.007, 0.056, 0.001, 16))


def scale500(p):
    p.cloud("bearer-a", "bearer-a", "timber", 1, (1.25, 0, 0, 0.05, 0.3, 16), (1.25, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("bearer-b", "bearer-b", "timber", 1, (4.75, 0, 0, 0.05, 0.3, 16), (4.75, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("web", "beam", "web", 3, (3, 0.11, 0, 3, 0.006, 16), (3, 0.33, 0, 3, 0.006, 16))
    p.cloud("flange-0p1", "beam", "rust", 4, (3, 0.1, 0, 3, 0.053, 16), (3, 0.112, 0, 3, 0.053, 16))
    p.cloud("flange-0p328", "beam", "rust", 4, (3, 0.328, 0, 3, 0.053, 16), (3, 0.34, 0, 3, 0.053, 16))
    p.cloud("end-angle", "cleat", "patina", 5, (5.9925, 0.14, 0, 0.0155, 0.084, 16), (5.9925, 0.3, 0, 0.0155, 0.084, 16))
    p.cloud("oxidation-0", "beam", "patina", 5, (0.415, 0.145, -0.007, 0.045, 0.001, 16), (0.415, 0.162, -0.007, 0.045, 0.001, 16))


draw("🧱️components/reclaimed-steel-i-beam", "beam", PALETTE, [["Rust-coloured I beam with a bolted end cleat","Rostroter I-Träger mit Anschlusswinkel"],["Slender web between two flanges","Schlanker Steg zwischen zwei Flanschen"]], [
    (50, scale50, [3,0,3,0.3,0.008], ["Ragged oxidation marks","Unregelmäßige Roststellen"], ["Individual bolt threads","Einzelne Gewindegänge"]),
    (100, scale100, [3,0,3,0.3,0.008], ["Flanges and doubled end angle","Flansche und doppelter Endwinkel"], ["Individual bolt threads","Einzelne Gewindegänge"]),
    (200, scale200, [3,0,3,0.3,0.008], ["Shoe and web","Winkel und Steg"], ["Individual bolt threads","Einzelne Gewindegänge"]),
    (500, scale500, [3,0,3,0.3,0.008], ["Long narrow section","Langes schlankes Profil"], ["Individual bolt threads","Einzelne Gewindegänge"]),
])
