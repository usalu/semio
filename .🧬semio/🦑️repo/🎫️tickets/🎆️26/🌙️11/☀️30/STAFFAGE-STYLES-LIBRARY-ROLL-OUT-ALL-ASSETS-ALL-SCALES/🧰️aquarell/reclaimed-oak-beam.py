"""🎨 Hewn oak with a half-lap end."""
from garden import draw

PALETTE = {
    "oak": ("oak-weathered", "burnt-sienna", .8),
    "grain": ("oak-weathered", "sepia", .8),
    "ray": ("oak-weathered", "yellow-ochre-pale", .8),
    "bear": ("softwood", "yellow-ochre", .8),
}


def scale50(p):
    p.cloud("beam", "beam", "oak", 4, (2.45, 0.1, 0, 2.45, 0.1, 16), (2.45, 0.34, 0, 2.45, 0.1, 16))
    p.cloud("tenon", "beam", "ray", 4, (5.05, 0.1, 0, 0.15, 0.1, 16), (5.05, 0.22, 0, 0.15, 0.1, 16))
    p.cloud("bearer-left", "bearer-left", "bear", 1, (1.05, 0, 0, 0.05, 0.3, 16), (1.05, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("bearer-right", "bearer-right", "bear", 1, (4.15, 0, 0, 0.05, 0.3, 16), (4.15, 0.1, 0, 0.05, 0.3, 16))
    p.branch("check-0", "beam", "grain", 6, (0.23, 0.157, -0.101, 0.004), (0.77, 0.171, -0.101, 0.006))
    p.branch("check-1", "beam", "grain", 6, (1.3, 0.191, -0.101, 0.004), (1.84, 0.205, -0.101, 0.006))
    p.branch("check-2", "beam", "grain", 6, (2.12, 0.225, -0.101, 0.004), (2.66, 0.239, -0.101, 0.006))
    p.branch("check-3", "beam", "grain", 6, (3.54, 0.157, -0.101, 0.004), (4.08, 0.171, -0.101, 0.006))


def scale100(p):
    p.cloud("beam", "beam", "oak", 4, (2.45, 0.1, 0, 2.45, 0.1, 16), (2.45, 0.34, 0, 2.45, 0.1, 16))
    p.cloud("tenon", "beam", "ray", 4, (5.05, 0.1, 0, 0.15, 0.1, 16), (5.05, 0.22, 0, 0.15, 0.1, 16))
    p.cloud("bearer-left", "bearer-left", "bear", 1, (1.05, 0, 0, 0.05, 0.3, 16), (1.05, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("bearer-right", "bearer-right", "bear", 1, (4.15, 0, 0, 0.05, 0.3, 16), (4.15, 0.1, 0, 0.05, 0.3, 16))
    p.branch("check-0", "beam", "grain", 6, (0.23, 0.157, -0.101, 0.004), (0.77, 0.171, -0.101, 0.006))
    p.branch("check-1", "beam", "grain", 6, (1.3, 0.191, -0.101, 0.004), (1.84, 0.205, -0.101, 0.006))
    p.branch("check-2", "beam", "grain", 6, (2.12, 0.225, -0.101, 0.004), (2.66, 0.239, -0.101, 0.006))


def scale200(p):
    p.cloud("beam", "beam", "oak", 4, (2.45, 0.1, 0, 2.45, 0.1, 16), (2.45, 0.34, 0, 2.45, 0.1, 16))
    p.cloud("tenon", "beam", "ray", 4, (5.05, 0.1, 0, 0.15, 0.1, 16), (5.05, 0.22, 0, 0.15, 0.1, 16))
    p.cloud("bearer-left", "bearer-left", "bear", 1, (1.05, 0, 0, 0.05, 0.3, 16), (1.05, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("bearer-right", "bearer-right", "bear", 1, (4.15, 0, 0, 0.05, 0.3, 16), (4.15, 0.1, 0, 0.05, 0.3, 16))
    p.branch("check-0", "beam", "grain", 6, (0.23, 0.157, -0.101, 0.004), (0.77, 0.171, -0.101, 0.006))
    p.branch("check-1", "beam", "grain", 6, (1.3, 0.191, -0.101, 0.004), (1.84, 0.205, -0.101, 0.006))


def scale500(p):
    p.cloud("beam", "beam", "oak", 4, (2.45, 0.1, 0, 2.45, 0.1, 16), (2.45, 0.34, 0, 2.45, 0.1, 16))
    p.cloud("tenon", "beam", "ray", 4, (5.05, 0.1, 0, 0.15, 0.1, 16), (5.05, 0.22, 0, 0.15, 0.1, 16))
    p.cloud("bearer-left", "bearer-left", "bear", 1, (1.05, 0, 0, 0.05, 0.3, 16), (1.05, 0.1, 0, 0.05, 0.3, 16))
    p.cloud("bearer-right", "bearer-right", "bear", 1, (4.15, 0, 0, 0.05, 0.3, 16), (4.15, 0.1, 0, 0.05, 0.3, 16))
    p.branch("check-0", "beam", "grain", 6, (0.23, 0.157, -0.101, 0.004), (0.77, 0.171, -0.101, 0.006))


draw("🧱️components/reclaimed-oak-beam", "beam", PALETTE, [["Hewn oak with a half-lap end","Behauene Eiche mit abgesetztem Blatt"],["Brown timber balanced on two crosspieces","Braunes Holz auf zwei Querunterlagen"]], [
    (50, scale50, [2.6,0,2.6,0.31,0.009], ["Rays and weather checks","Spiegel und Trockenrisse"], ["Fine saw kerfs","Feine Sägespuren"]),
    (100, scale100, [2.6,0,2.6,0.31,0.009], ["Dark grain streaks","Dunkle Maserung"], ["Fine saw kerfs","Feine Sägespuren"]),
    (200, scale200, [2.6,0,2.6,0.31,0.009], ["Pale half-lap tongue","Helles Blattende"], ["Fine saw kerfs","Feine Sägespuren"]),
    (500, scale500, [2.6,0,2.6,0.31,0.009], ["Single stepped end","Ein abgesetztes Ende"], ["Fine saw kerfs","Feine Sägespuren"]),
])
