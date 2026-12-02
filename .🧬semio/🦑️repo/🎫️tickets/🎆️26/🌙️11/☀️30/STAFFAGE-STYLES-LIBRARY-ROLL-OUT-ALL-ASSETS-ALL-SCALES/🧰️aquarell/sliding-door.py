"""🎨 Glazed sliding door in an overhead track."""
from garden import draw

PALETTE = {
    "bar": ("steel", "neutral-tint-pale", .8),
    "glass": ("glass", "ultramarine-pale", .8),
    "seal": ("seal", "graphite", .8),
}


def scale50(p):
    p.cloud("jamb-0", "track", "bar", 3, (0, 0, 0, 0.05, 0.05, 16), (0, 2.05, 0, 0.05, 0.05, 16))
    p.cloud("jamb-3", "track", "bar", 3, (3, 0, 0, 0.05, 0.05, 16), (3, 2.05, 0, 0.05, 0.05, 16))
    p.cloud("head", "track", "bar", 5, (1.5, 2.05, 0, 1.55, 0.05, 16), (1.5, 2.15, 0, 1.55, 0.05, 16))
    p.cloud("pane", "leaf", "glass", 3, (1.5, 0.13, 0, 0.45, 0.005, 16), (1.5, 1.95, 0, 0.45, 0.005, 16))
    p.cloud("stile-1", "leaf", "bar", 5, (1.025, 0.03, 0, 0.025, 0.025, 16), (1.025, 2, 0, 0.025, 0.025, 16))
    p.cloud("stile-1p95", "leaf", "bar", 5, (1.975, 0.03, 0, 0.025, 0.025, 16), (1.975, 2, 0, 0.025, 0.025, 16))
    p.cloud("top", "leaf", "bar", 5, (1.5, 1.95, 0, 0.45, 0.025, 16), (1.5, 2, 0, 0.45, 0.025, 16))
    p.cloud("kick", "leaf", "bar", 5, (1.5, 0.03, 0, 0.45, 0.025, 16), (1.5, 0.13, 0, 0.45, 0.025, 16))
    p.cloud("pull", "leaf", "bar", 6, (1.897, 0.91, 0, 0.017, 0.046, 16), (1.897, 1.08, 0, 0.017, 0.046, 16))
    p.cloud("sweep", "leaf", "seal", 5, (1.5, 0.01, 0, 0.5, 0.024, 16), (1.5, 0.03, 0, 0.5, 0.024, 16))
    p.cloud("brush", "track", "seal", 6, (1.5, 2.05, 0, 1.535, 0.01, 16), (1.5, 2.066, 0, 1.535, 0.01, 16))


def scale100(p):
    p.cloud("jamb-0", "track", "bar", 3, (0, 0, 0, 0.05, 0.05, 16), (0, 2.05, 0, 0.05, 0.05, 16))
    p.cloud("jamb-3", "track", "bar", 3, (3, 0, 0, 0.05, 0.05, 16), (3, 2.05, 0, 0.05, 0.05, 16))
    p.cloud("head", "track", "bar", 5, (1.5, 2.05, 0, 1.55, 0.05, 16), (1.5, 2.15, 0, 1.55, 0.05, 16))
    p.cloud("pane", "leaf", "glass", 3, (1.5, 0.13, 0, 0.45, 0.005, 16), (1.5, 1.95, 0, 0.45, 0.005, 16))
    p.cloud("stile-1", "leaf", "bar", 5, (1.025, 0.03, 0, 0.025, 0.025, 16), (1.025, 2, 0, 0.025, 0.025, 16))
    p.cloud("stile-1p95", "leaf", "bar", 5, (1.975, 0.03, 0, 0.025, 0.025, 16), (1.975, 2, 0, 0.025, 0.025, 16))
    p.cloud("top", "leaf", "bar", 5, (1.5, 1.95, 0, 0.45, 0.025, 16), (1.5, 2, 0, 0.45, 0.025, 16))
    p.cloud("kick", "leaf", "bar", 5, (1.5, 0.03, 0, 0.45, 0.025, 16), (1.5, 0.13, 0, 0.45, 0.025, 16))
    p.cloud("pull", "leaf", "bar", 6, (1.897, 0.91, 0, 0.017, 0.046, 16), (1.897, 1.08, 0, 0.017, 0.046, 16))
    p.cloud("sweep", "leaf", "seal", 5, (1.5, 0.01, 0, 0.5, 0.024, 16), (1.5, 0.03, 0, 0.5, 0.024, 16))
    p.cloud("brush", "track", "seal", 6, (1.5, 2.05, 0, 1.535, 0.01, 16), (1.5, 2.066, 0, 1.535, 0.01, 16))


def scale200(p):
    p.cloud("jamb-0", "track", "bar", 3, (0, 0, 0, 0.05, 0.05, 16), (0, 2.05, 0, 0.05, 0.05, 16))
    p.cloud("jamb-3", "track", "bar", 3, (3, 0, 0, 0.05, 0.05, 16), (3, 2.05, 0, 0.05, 0.05, 16))
    p.cloud("head", "track", "bar", 5, (1.5, 2.05, 0, 1.55, 0.05, 16), (1.5, 2.15, 0, 1.55, 0.05, 16))
    p.cloud("pane", "leaf", "glass", 3, (1.5, 0.13, 0, 0.45, 0.005, 16), (1.5, 1.95, 0, 0.45, 0.005, 16))
    p.cloud("stile-1", "leaf", "bar", 5, (1.025, 0.03, 0, 0.025, 0.025, 16), (1.025, 2, 0, 0.025, 0.025, 16))
    p.cloud("stile-1p95", "leaf", "bar", 5, (1.975, 0.03, 0, 0.025, 0.025, 16), (1.975, 2, 0, 0.025, 0.025, 16))
    p.cloud("top", "leaf", "bar", 5, (1.5, 1.95, 0, 0.45, 0.025, 16), (1.5, 2, 0, 0.45, 0.025, 16))
    p.cloud("kick", "leaf", "bar", 5, (1.5, 0.03, 0, 0.45, 0.025, 16), (1.5, 0.13, 0, 0.45, 0.025, 16))
    p.cloud("pull", "leaf", "bar", 6, (1.897, 0.91, 0, 0.017, 0.046, 16), (1.897, 1.08, 0, 0.017, 0.046, 16))
    p.cloud("sweep", "leaf", "seal", 5, (1.5, 0.01, 0, 0.5, 0.024, 16), (1.5, 0.03, 0, 0.5, 0.024, 16))


def scale500(p):
    p.cloud("jamb-0", "track", "bar", 3, (0, 0, 0, 0.05, 0.05, 16), (0, 2.05, 0, 0.05, 0.05, 16))
    p.cloud("jamb-3", "track", "bar", 3, (3, 0, 0, 0.05, 0.05, 16), (3, 2.05, 0, 0.05, 0.05, 16))
    p.cloud("head", "track", "bar", 5, (1.5, 2.05, 0, 1.55, 0.05, 16), (1.5, 2.15, 0, 1.55, 0.05, 16))
    p.cloud("pane", "leaf", "glass", 3, (1.5, 0.13, 0, 0.45, 0.005, 16), (1.5, 1.95, 0, 0.45, 0.005, 16))
    p.cloud("stile-1", "leaf", "bar", 5, (1.025, 0.03, 0, 0.025, 0.025, 16), (1.025, 2, 0, 0.025, 0.025, 16))
    p.cloud("stile-1p95", "leaf", "bar", 5, (1.975, 0.03, 0, 0.025, 0.025, 16), (1.975, 2, 0, 0.025, 0.025, 16))
    p.cloud("top", "leaf", "bar", 5, (1.5, 1.95, 0, 0.45, 0.025, 16), (1.5, 2, 0, 0.45, 0.025, 16))
    p.cloud("kick", "leaf", "bar", 5, (1.5, 0.03, 0, 0.45, 0.025, 16), (1.5, 0.13, 0, 0.45, 0.025, 16))
    p.cloud("pull", "leaf", "bar", 6, (1.897, 0.91, 0, 0.017, 0.046, 16), (1.897, 1.08, 0, 0.017, 0.046, 16))


draw("🧱️components/sliding-door", "track", PALETTE, [["Glazed sliding door in an overhead track","Verglaste Schiebetür in Kopfschiene"],["Single leaf framed by widely spaced posts","Einzelflügel zwischen weit gestellten Pfosten"]], [
    (50, scale50, [1.5,0,1.55,0.055,0.009], ["Glazing beads and recessed pull","Glasleisten und Griffmulde"], ["Small trolley bearings","Kleine Laufrollenlager"]),
    (100, scale100, [1.5,0,1.55,0.055,0.009], ["Bottom seal and guide","Bodendichtung und Führung"], ["Small trolley bearings","Kleine Laufrollenlager"]),
    (200, scale200, [1.5,0,1.55,0.055,0.009], ["Clear glazed rectangle","Klares Glasrechteck"], ["Small trolley bearings","Kleine Laufrollenlager"]),
    (500, scale500, [1.5,0,1.55,0.055,0.009], ["Glazed leaf beneath rail","Glasflügel unter Schiene"], ["Small trolley bearings","Kleine Laufrollenlager"]),
])
