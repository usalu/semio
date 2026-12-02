"""🎨 A glazed curtain-wall bay rises above an opaque spandrel."""
from garden import draw

PALETTE = {
    "al": ("aluminium", "neutral-tint-pale", .8),
    "glass": ("glass", "shadow-blue", .8),
    "pan": ("spandrel-glass", "ultramarine-pale", .8),
    "wool": ("wool", "yellow-ochre-pale", .8),
    "seal": ("epdm", "neutral-tint", .8),
}


def scale50(p):
    p.cloud("mullion-l", "frame", "al", 6, (0.025, 0, 0.0005, 0.025, 0.0995, 16), (0.025, 3.3, 0.0005, 0.025, 0.0995, 16))
    p.cloud("cap-l", "frame", "seal", 7, (0.025, 0, -0.0995, 0.012, 0.0015, 16), (0.025, 3.3, -0.0995, 0.012, 0.0015, 16))
    p.cloud("mullion-r", "frame", "al", 6, (1.375, 0, 0.0005, 0.025, 0.0995, 16), (1.375, 3.3, 0.0005, 0.025, 0.0995, 16))
    p.cloud("cap-r", "frame", "seal", 7, (1.375, 0, -0.0995, 0.012, 0.0015, 16), (1.375, 3.3, -0.0995, 0.012, 0.0015, 16))
    p.cloud("sill", "frame", "al", 6, (0.7, 0, -0.024, 0.65, 0.076, 16), (0.7, 0.05, -0.024, 0.65, 0.076, 16))
    p.cloud("rail", "frame", "al", 6, (0.7, 0.85, -0.024, 0.65, 0.076, 16), (0.7, 0.9, -0.024, 0.65, 0.076, 16))
    p.cloud("head", "frame", "al", 6, (0.7, 3.25, -0.024, 0.65, 0.076, 16), (0.7, 3.3, -0.024, 0.65, 0.076, 16))
    p.cloud("external-lite", "igu", "glass", 5, (0.7, 0.885, -0.0805, 0.665, 0.0035, 16), (0.7, 3.265, -0.0805, 0.665, 0.0035, 16))
    p.cloud("internal-lite", "igu", "glass", 4, (0.7, 0.885, -0.059, 0.665, 0.003, 16), (0.7, 3.265, -0.059, 0.665, 0.003, 16))
    p.cloud("spandrel-enamel", "spandrel", "pan", 5, (0.7, 0.035, -0.078, 0.664, 0.006, 16), (0.7, 0.865, -0.078, 0.664, 0.006, 16))
    p.cloud("back-pan", "spandrel", "al", 4, (0.7, 0.05, 0.043, 0.65, 0.001, 16), (0.7, 0.85, 0.043, 0.65, 0.001, 16))
    p.cloud("wool", "spandrel", "wool", 3, (0.7, 0.051, -0.007, 0.649, 0.049, 16), (0.7, 0.849, -0.007, 0.649, 0.049, 16))
    p.cloud("packer18", "igu", "seal", 7, (0.18, 0.876, -0.0695, 0.025, 0.0135, 16), (0.18, 0.886, -0.0695, 0.025, 0.0135, 16))
    p.cloud("packer118", "igu", "seal", 7, (1.18, 0.876, -0.0695, 0.025, 0.0135, 16), (1.18, 0.886, -0.0695, 0.025, 0.0135, 16))


def scale100(p):
    p.cloud("mullion-l", "frame", "al", 6, (0.025, 0, 0.0005, 0.025, 0.0995, 16), (0.025, 3.3, 0.0005, 0.025, 0.0995, 16))
    p.cloud("cap-l", "frame", "seal", 7, (0.025, 0, -0.0995, 0.012, 0.0015, 16), (0.025, 3.3, -0.0995, 0.012, 0.0015, 16))
    p.cloud("mullion-r", "frame", "al", 6, (1.375, 0, 0.0005, 0.025, 0.0995, 16), (1.375, 3.3, 0.0005, 0.025, 0.0995, 16))
    p.cloud("cap-r", "frame", "seal", 7, (1.375, 0, -0.0995, 0.012, 0.0015, 16), (1.375, 3.3, -0.0995, 0.012, 0.0015, 16))
    p.cloud("sill", "frame", "al", 6, (0.7, 0, -0.024, 0.65, 0.076, 16), (0.7, 0.05, -0.024, 0.65, 0.076, 16))
    p.cloud("rail", "frame", "al", 6, (0.7, 0.85, -0.024, 0.65, 0.076, 16), (0.7, 0.9, -0.024, 0.65, 0.076, 16))
    p.cloud("head", "frame", "al", 6, (0.7, 3.25, -0.024, 0.65, 0.076, 16), (0.7, 3.3, -0.024, 0.65, 0.076, 16))
    p.cloud("external-lite", "igu", "glass", 5, (0.7, 0.885, -0.0805, 0.665, 0.0035, 16), (0.7, 3.265, -0.0805, 0.665, 0.0035, 16))
    p.cloud("internal-lite", "igu", "glass", 4, (0.7, 0.885, -0.059, 0.665, 0.003, 16), (0.7, 3.265, -0.059, 0.665, 0.003, 16))
    p.cloud("spandrel-enamel", "spandrel", "pan", 5, (0.7, 0.035, -0.078, 0.664, 0.006, 16), (0.7, 0.865, -0.078, 0.664, 0.006, 16))
    p.cloud("back-pan", "spandrel", "al", 4, (0.7, 0.05, 0.043, 0.65, 0.001, 16), (0.7, 0.85, 0.043, 0.65, 0.001, 16))
    p.cloud("wool", "spandrel", "wool", 3, (0.7, 0.051, -0.007, 0.649, 0.049, 16), (0.7, 0.849, -0.007, 0.649, 0.049, 16))


def scale200(p):
    p.cloud("mullion-l", "frame", "al", 6, (0.025, 0, 0.0005, 0.025, 0.0995, 16), (0.025, 3.3, 0.0005, 0.025, 0.0995, 16))
    p.cloud("mullion-r", "frame", "al", 6, (1.375, 0, 0.0005, 0.025, 0.0995, 16), (1.375, 3.3, 0.0005, 0.025, 0.0995, 16))
    p.cloud("sill", "frame", "al", 6, (0.7, 0, -0.024, 0.65, 0.076, 16), (0.7, 0.05, -0.024, 0.65, 0.076, 16))
    p.cloud("rail", "frame", "al", 6, (0.7, 0.85, -0.024, 0.65, 0.076, 16), (0.7, 0.9, -0.024, 0.65, 0.076, 16))
    p.cloud("head", "frame", "al", 6, (0.7, 3.25, -0.024, 0.65, 0.076, 16), (0.7, 3.3, -0.024, 0.65, 0.076, 16))
    p.cloud("external-lite", "igu", "glass", 5, (0.7, 0.885, -0.0805, 0.665, 0.0035, 16), (0.7, 3.265, -0.0805, 0.665, 0.0035, 16))
    p.cloud("internal-lite", "igu", "glass", 4, (0.7, 0.885, -0.059, 0.665, 0.003, 16), (0.7, 3.265, -0.059, 0.665, 0.003, 16))
    p.cloud("spandrel-enamel", "spandrel", "pan", 5, (0.7, 0.035, -0.078, 0.664, 0.006, 16), (0.7, 0.865, -0.078, 0.664, 0.006, 16))
    p.cloud("back-pan", "spandrel", "al", 4, (0.7, 0.05, 0.043, 0.65, 0.001, 16), (0.7, 0.85, 0.043, 0.65, 0.001, 16))
    p.cloud("wool", "spandrel", "wool", 3, (0.7, 0.051, -0.007, 0.649, 0.049, 16), (0.7, 0.849, -0.007, 0.649, 0.049, 16))


def scale500(p):
    p.cloud("mullion-l", "frame", "al", 6, (0.025, 0, 0.0005, 0.025, 0.0995, 16), (0.025, 3.3, 0.0005, 0.025, 0.0995, 16))
    p.cloud("mullion-r", "frame", "al", 6, (1.375, 0, 0.0005, 0.025, 0.0995, 16), (1.375, 3.3, 0.0005, 0.025, 0.0995, 16))
    p.cloud("sill", "frame", "al", 6, (0.7, 0, -0.024, 0.65, 0.076, 16), (0.7, 0.05, -0.024, 0.65, 0.076, 16))
    p.cloud("rail", "frame", "al", 6, (0.7, 0.85, -0.024, 0.65, 0.076, 16), (0.7, 0.9, -0.024, 0.65, 0.076, 16))
    p.cloud("head", "frame", "al", 6, (0.7, 3.25, -0.024, 0.65, 0.076, 16), (0.7, 3.3, -0.024, 0.65, 0.076, 16))
    p.cloud("external-lite", "igu", "glass", 5, (0.7, 0.885, -0.0805, 0.665, 0.0035, 16), (0.7, 3.265, -0.0805, 0.665, 0.0035, 16))
    p.cloud("spandrel-enamel", "spandrel", "pan", 5, (0.7, 0.035, -0.078, 0.664, 0.006, 16), (0.7, 0.865, -0.078, 0.664, 0.006, 16))
    p.cloud("back-pan", "spandrel", "al", 4, (0.7, 0.05, 0.043, 0.65, 0.001, 16), (0.7, 0.85, 0.043, 0.65, 0.001, 16))
    p.cloud("wool", "spandrel", "wool", 3, (0.7, 0.051, -0.007, 0.649, 0.049, 16), (0.7, 0.849, -0.007, 0.649, 0.049, 16))


draw("🧱️components/curtain-wall-bay", "frame", PALETTE, [["A glazed curtain-wall bay rises above an opaque spandrel","Ein verglastes Fassadenfeld steht über einer opaken Brüstung"],["Two full-height mullions enclose three transoms","Zwei geschosshohe Pfosten fassen drei Riegel ein"]], [
    (50, scale50, [0.7,0,0.7,0.1,0.005], ["Glazing supports and caps","Glasauflager und Deckleisten"], ["Fasteners merge with the mullions","Schrauben gehen in den Pfosten auf"]),
    (100, scale100, [0.7,0,0.7,0.1,0.005], ["Two glazing layers","Zwei Glasebenen"], ["Fasteners merge with the mullions","Schrauben gehen in den Pfosten auf"]),
    (200, scale200, [0.7,0,0.7,0.1,0.005], ["Opaque lower panel","Opakes Brüstungsfeld"], ["Fasteners merge with the mullions","Schrauben gehen in den Pfosten auf"]),
    (500, scale500, [0.7,0,0.7,0.1,0.005], ["A thin blue pane","Eine dünne blaue Scheibe"], ["Fasteners merge with the mullions","Schrauben gehen in den Pfosten auf"]),
])
