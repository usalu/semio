"""🎨 Steel H column with welded base and cap."""
from garden import draw

PALETTE = {
    "steel": ("steel", "shadow-blue", .8),
    "face": ("steel", "neutral-tint-pale", .8),
    "bolt": ("steel", "graphite", .8),
}


def scale50(p):
    p.cloud("sole", "column", "face", 2, (0, 0, 0, 0.15, 0.13, 16), (0, 0.02, 0, 0.15, 0.13, 16))
    p.cloud("head", "column", "face", 5, (0, 2.98, 0, 0.15, 0.13, 16), (0, 3, 0, 0.15, 0.13, 16))
    p.cloud("flange-minus-0p1", "column", "steel", 4, (-0.092, 0.02, 0, 0.008, 0.1, 16), (-0.092, 2.98, 0, 0.008, 0.1, 16))
    p.cloud("flange-0p084", "column", "steel", 4, (0.092, 0.02, 0, 0.008, 0.1, 16), (0.092, 2.98, 0, 0.008, 0.1, 16))
    p.cloud("web", "column", "face", 3, (0, 0.02, 0, 0.084, 0.008, 16), (0, 2.98, 0, 0.084, 0.008, 16))
    p.cloud("rib-minus-0p132", "column", "steel", 5, (-0.132, 0.02, 0, 0.017, 0.008, 16), (-0.132, 0.1, 0, 0.017, 0.008, 16))
    p.cloud("rib-0p132", "column", "steel", 5, (0.132, 0.02, 0, 0.017, 0.008, 16), (0.132, 0.1, 0, 0.017, 0.008, 16))
    p.cloud("stud-minus-0p128-0p098", "column", "bolt", 6, (-0.128, 0.02, -0.098, 0.008, 0.008, 16), (-0.128, 0.034, -0.098, 0.008, 0.008, 16))
    p.cloud("stud-minus-0p1280p098", "column", "bolt", 6, (-0.128, 0.02, 0.098, 0.008, 0.008, 16), (-0.128, 0.034, 0.098, 0.008, 0.008, 16))
    p.cloud("stud-0p128-0p098", "column", "bolt", 6, (0.128, 0.02, -0.098, 0.008, 0.008, 16), (0.128, 0.034, -0.098, 0.008, 0.008, 16))
    p.cloud("stud-0p1280p098", "column", "bolt", 6, (0.128, 0.02, 0.098, 0.008, 0.008, 16), (0.128, 0.034, 0.098, 0.008, 0.008, 16))


def scale100(p):
    p.cloud("sole", "column", "face", 2, (0, 0, 0, 0.15, 0.13, 16), (0, 0.02, 0, 0.15, 0.13, 16))
    p.cloud("head", "column", "face", 5, (0, 2.98, 0, 0.15, 0.13, 16), (0, 3, 0, 0.15, 0.13, 16))
    p.cloud("flange-minus-0p1", "column", "steel", 4, (-0.092, 0.02, 0, 0.008, 0.1, 16), (-0.092, 2.98, 0, 0.008, 0.1, 16))
    p.cloud("flange-0p084", "column", "steel", 4, (0.092, 0.02, 0, 0.008, 0.1, 16), (0.092, 2.98, 0, 0.008, 0.1, 16))
    p.cloud("web", "column", "face", 3, (0, 0.02, 0, 0.084, 0.008, 16), (0, 2.98, 0, 0.084, 0.008, 16))
    p.cloud("rib-minus-0p132", "column", "steel", 5, (-0.132, 0.02, 0, 0.017, 0.008, 16), (-0.132, 0.1, 0, 0.017, 0.008, 16))
    p.cloud("rib-0p132", "column", "steel", 5, (0.132, 0.02, 0, 0.017, 0.008, 16), (0.132, 0.1, 0, 0.017, 0.008, 16))
    p.cloud("stud-minus-0p128-0p098", "column", "bolt", 6, (-0.128, 0.02, -0.098, 0.008, 0.008, 16), (-0.128, 0.034, -0.098, 0.008, 0.008, 16))
    p.cloud("stud-minus-0p1280p098", "column", "bolt", 6, (-0.128, 0.02, 0.098, 0.008, 0.008, 16), (-0.128, 0.034, 0.098, 0.008, 0.008, 16))
    p.cloud("stud-0p128-0p098", "column", "bolt", 6, (0.128, 0.02, -0.098, 0.008, 0.008, 16), (0.128, 0.034, -0.098, 0.008, 0.008, 16))
    p.cloud("stud-0p1280p098", "column", "bolt", 6, (0.128, 0.02, 0.098, 0.008, 0.008, 16), (0.128, 0.034, 0.098, 0.008, 0.008, 16))


def scale200(p):
    p.cloud("sole", "column", "face", 2, (0, 0, 0, 0.15, 0.13, 16), (0, 0.02, 0, 0.15, 0.13, 16))
    p.cloud("head", "column", "face", 5, (0, 2.98, 0, 0.15, 0.13, 16), (0, 3, 0, 0.15, 0.13, 16))
    p.cloud("flange-minus-0p1", "column", "steel", 4, (-0.092, 0.02, 0, 0.008, 0.1, 16), (-0.092, 2.98, 0, 0.008, 0.1, 16))
    p.cloud("flange-0p084", "column", "steel", 4, (0.092, 0.02, 0, 0.008, 0.1, 16), (0.092, 2.98, 0, 0.008, 0.1, 16))
    p.cloud("web", "column", "face", 3, (0, 0.02, 0, 0.084, 0.008, 16), (0, 2.98, 0, 0.084, 0.008, 16))
    p.cloud("rib-minus-0p132", "column", "steel", 5, (-0.132, 0.02, 0, 0.017, 0.008, 16), (-0.132, 0.1, 0, 0.017, 0.008, 16))
    p.cloud("rib-0p132", "column", "steel", 5, (0.132, 0.02, 0, 0.017, 0.008, 16), (0.132, 0.1, 0, 0.017, 0.008, 16))


def scale500(p):
    p.cloud("sole", "column", "face", 2, (0, 0, 0, 0.15, 0.13, 16), (0, 0.02, 0, 0.15, 0.13, 16))
    p.cloud("head", "column", "face", 5, (0, 2.98, 0, 0.15, 0.13, 16), (0, 3, 0, 0.15, 0.13, 16))
    p.cloud("flange-minus-0p1", "column", "steel", 4, (-0.092, 0.02, 0, 0.008, 0.1, 16), (-0.092, 2.98, 0, 0.008, 0.1, 16))
    p.cloud("flange-0p084", "column", "steel", 4, (0.092, 0.02, 0, 0.008, 0.1, 16), (0.092, 2.98, 0, 0.008, 0.1, 16))
    p.cloud("web", "column", "face", 3, (0, 0.02, 0, 0.084, 0.008, 16), (0, 2.98, 0, 0.084, 0.008, 16))


draw("🧱️components/steel-column", "column", PALETTE, [["Steel H column with welded base and cap","Stählerne H-Stütze mit Fuß- und Kopfplatte"],["Tall paired flanges enclose the web","Hohe parallele Flansche fassen den Steg"]], [
    (50, scale50, [0,0,0.15,0.13,0.005], ["Stiffeners and anchor heads","Rippen und Ankerköpfe"], ["Fine weld beads","Feine Schweißraupen"]),
    (100, scale100, [0,0,0.15,0.13,0.005], ["Paired flanges and end plates","Flansche und Endplatten"], ["Fine weld beads","Feine Schweißraupen"]),
    (200, scale200, [0,0,0.15,0.13,0.005], ["Open H section","Offenes H-Profil"], ["Fine weld beads","Feine Schweißraupen"]),
    (500, scale500, [0,0,0.15,0.13,0.005], ["Long slender post","Lange schlanke Stütze"], ["Fine weld beads","Feine Schweißraupen"]),
])
