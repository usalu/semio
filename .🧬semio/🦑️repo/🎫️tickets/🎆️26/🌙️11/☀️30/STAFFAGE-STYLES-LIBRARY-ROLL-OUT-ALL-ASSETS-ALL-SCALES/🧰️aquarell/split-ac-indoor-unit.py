"""🎨 A white indoor air conditioner opens a long discharge flap"""
from garden import draw

PALETTE = {
    "case": ("abs-white", "paper", .92),
    "lip": ("abs-grey", "shadow-blue", .77),
    "display": ("display", "ultramarine-pale", .75),
    "coil": ("aluminium-fin", "neutral-tint", .74),
}


def scale50(p):
    p.cloud("indoor-enclosure", "unit", "case", 4, (0.086, 0.004, 0, 0.084, 0.398, 11), (0.099, 0.028, 0, 0.098, 0.417, 12), (0.107, 0.171, 0, 0.103, 0.425, 12), (0.103, 0.252, 0, 0.103, 0.422, 12), (0.093, 0.29, 0, 0.091, 0.403, 10))
    p.cloud("intake", "unit", "lip", 5, (0.1065, 0.285, 0, 0.0465, 0.365, 16), (0.1065, 0.289, 0, 0.0465, 0.365, 16))
    p.cloud("intake-rib-0", "unit", "case", 6, (0.107, 0.288, -0.35, 0.045, 0.005, 16), (0.107, 0.29, -0.35, 0.045, 0.005, 16))
    p.cloud("intake-rib-1", "unit", "case", 6, (0.107, 0.288, -0.29615, 0.045, 0.005, 16), (0.107, 0.29, -0.29615, 0.045, 0.005, 16))
    p.cloud("intake-rib-2", "unit", "case", 6, (0.107, 0.288, -0.24231, 0.045, 0.005, 16), (0.107, 0.29, -0.24231, 0.045, 0.005, 16))
    p.cloud("intake-rib-3", "unit", "case", 6, (0.107, 0.288, -0.18846, 0.045, 0.005, 16), (0.107, 0.29, -0.18846, 0.045, 0.005, 16))
    p.cloud("intake-rib-4", "unit", "case", 6, (0.107, 0.288, -0.13462, 0.045, 0.005, 16), (0.107, 0.29, -0.13462, 0.045, 0.005, 16))
    p.cloud("intake-rib-5", "unit", "case", 6, (0.107, 0.288, -0.08077, 0.045, 0.005, 16), (0.107, 0.29, -0.08077, 0.045, 0.005, 16))
    p.cloud("intake-rib-6", "unit", "case", 6, (0.107, 0.288, -0.02692, 0.045, 0.005, 16), (0.107, 0.29, -0.02692, 0.045, 0.005, 16))
    p.cloud("intake-rib-7", "unit", "case", 6, (0.107, 0.288, 0.02692, 0.045, 0.005, 16), (0.107, 0.29, 0.02692, 0.045, 0.005, 16))
    p.cloud("intake-rib-8", "unit", "case", 6, (0.107, 0.288, 0.08077, 0.045, 0.005, 16), (0.107, 0.29, 0.08077, 0.045, 0.005, 16))
    p.cloud("intake-rib-9", "unit", "case", 6, (0.107, 0.288, 0.13462, 0.045, 0.005, 16), (0.107, 0.29, 0.13462, 0.045, 0.005, 16))
    p.cloud("intake-rib-10", "unit", "case", 6, (0.107, 0.288, 0.18846, 0.045, 0.005, 16), (0.107, 0.29, 0.18846, 0.045, 0.005, 16))
    p.cloud("intake-rib-11", "unit", "case", 6, (0.107, 0.288, 0.24231, 0.045, 0.005, 16), (0.107, 0.29, 0.24231, 0.045, 0.005, 16))
    p.cloud("intake-rib-12", "unit", "case", 6, (0.107, 0.288, 0.29615, 0.045, 0.005, 16), (0.107, 0.29, 0.29615, 0.045, 0.005, 16))
    p.cloud("intake-rib-13", "unit", "case", 6, (0.107, 0.288, 0.35, 0.045, 0.005, 16), (0.107, 0.29, 0.35, 0.045, 0.005, 16))
    p.cloud("rotating-vane", "vane", "lip", 6, (0.148, 0, 0, 0.035, 0.387, 13), (0.163, 0.015, 0, 0.039, 0.391, 13), (0.181, 0.036, 0, 0.021, 0.387, 13))
    p.dab("status-window", "unit", "display", 7, (0.207, 0.085, 0.272), (0.003, 0.007, 0.024))


def scale100(p):
    p.cloud("indoor-enclosure", "unit", "case", 4, (0.086, 0.004, 0, 0.084, 0.398, 11), (0.099, 0.028, 0, 0.098, 0.417, 12), (0.107, 0.171, 0, 0.103, 0.425, 12), (0.103, 0.252, 0, 0.103, 0.422, 12), (0.093, 0.29, 0, 0.091, 0.403, 10))
    p.cloud("intake", "unit", "lip", 5, (0.1065, 0.285, 0, 0.0465, 0.365, 16), (0.1065, 0.289, 0, 0.0465, 0.365, 16))
    p.cloud("intake-rib-0", "unit", "case", 6, (0.107, 0.288, -0.35, 0.045, 0.005, 16), (0.107, 0.29, -0.35, 0.045, 0.005, 16))
    p.cloud("intake-rib-1", "unit", "case", 6, (0.107, 0.288, -0.27222, 0.045, 0.005, 16), (0.107, 0.29, -0.27222, 0.045, 0.005, 16))
    p.cloud("intake-rib-2", "unit", "case", 6, (0.107, 0.288, -0.19444, 0.045, 0.005, 16), (0.107, 0.29, -0.19444, 0.045, 0.005, 16))
    p.cloud("intake-rib-3", "unit", "case", 6, (0.107, 0.288, -0.11667, 0.045, 0.005, 16), (0.107, 0.29, -0.11667, 0.045, 0.005, 16))
    p.cloud("intake-rib-4", "unit", "case", 6, (0.107, 0.288, -0.03889, 0.045, 0.005, 16), (0.107, 0.29, -0.03889, 0.045, 0.005, 16))
    p.cloud("intake-rib-5", "unit", "case", 6, (0.107, 0.288, 0.03889, 0.045, 0.005, 16), (0.107, 0.29, 0.03889, 0.045, 0.005, 16))
    p.cloud("intake-rib-6", "unit", "case", 6, (0.107, 0.288, 0.11667, 0.045, 0.005, 16), (0.107, 0.29, 0.11667, 0.045, 0.005, 16))
    p.cloud("intake-rib-7", "unit", "case", 6, (0.107, 0.288, 0.19444, 0.045, 0.005, 16), (0.107, 0.29, 0.19444, 0.045, 0.005, 16))
    p.cloud("intake-rib-8", "unit", "case", 6, (0.107, 0.288, 0.27222, 0.045, 0.005, 16), (0.107, 0.29, 0.27222, 0.045, 0.005, 16))
    p.cloud("intake-rib-9", "unit", "case", 6, (0.107, 0.288, 0.35, 0.045, 0.005, 16), (0.107, 0.29, 0.35, 0.045, 0.005, 16))
    p.cloud("rotating-vane", "vane", "lip", 6, (0.148, 0, 0, 0.035, 0.387, 13), (0.163, 0.015, 0, 0.039, 0.391, 13), (0.181, 0.036, 0, 0.021, 0.387, 13))
    p.dab("status-window", "unit", "display", 7, (0.207, 0.085, 0.272), (0.003, 0.007, 0.024))


def scale200(p):
    p.cloud("indoor-enclosure", "unit", "case", 4, (0.086, 0.004, 0, 0.084, 0.398, 11), (0.099, 0.028, 0, 0.098, 0.417, 12), (0.107, 0.171, 0, 0.103, 0.425, 12), (0.103, 0.252, 0, 0.103, 0.422, 12), (0.093, 0.29, 0, 0.091, 0.403, 10))
    p.cloud("intake", "unit", "lip", 5, (0.1065, 0.285, 0, 0.0465, 0.365, 16), (0.1065, 0.289, 0, 0.0465, 0.365, 16))
    p.cloud("intake-rib-0", "unit", "case", 6, (0.107, 0.288, -0.35, 0.045, 0.005, 16), (0.107, 0.29, -0.35, 0.045, 0.005, 16))
    p.cloud("intake-rib-1", "unit", "case", 6, (0.107, 0.288, -0.23333, 0.045, 0.005, 16), (0.107, 0.29, -0.23333, 0.045, 0.005, 16))
    p.cloud("intake-rib-2", "unit", "case", 6, (0.107, 0.288, -0.11667, 0.045, 0.005, 16), (0.107, 0.29, -0.11667, 0.045, 0.005, 16))
    p.cloud("intake-rib-3", "unit", "case", 6, (0.107, 0.288, 0, 0.045, 0.005, 16), (0.107, 0.29, 0, 0.045, 0.005, 16))
    p.cloud("intake-rib-4", "unit", "case", 6, (0.107, 0.288, 0.11667, 0.045, 0.005, 16), (0.107, 0.29, 0.11667, 0.045, 0.005, 16))
    p.cloud("intake-rib-5", "unit", "case", 6, (0.107, 0.288, 0.23333, 0.045, 0.005, 16), (0.107, 0.29, 0.23333, 0.045, 0.005, 16))
    p.cloud("intake-rib-6", "unit", "case", 6, (0.107, 0.288, 0.35, 0.045, 0.005, 16), (0.107, 0.29, 0.35, 0.045, 0.005, 16))
    p.cloud("rotating-vane", "vane", "lip", 6, (0.148, 0, 0, 0.035, 0.387, 13), (0.163, 0.015, 0, 0.039, 0.391, 13), (0.181, 0.036, 0, 0.021, 0.387, 13))
    p.dab("status-window", "unit", "display", 7, (0.207, 0.085, 0.272), (0.003, 0.007, 0.024))


def scale500(p):
    p.cloud("indoor-enclosure", "unit", "case", 4, (0.086, 0.004, 0, 0.084, 0.398, 11), (0.099, 0.028, 0, 0.098, 0.417, 12), (0.107, 0.171, 0, 0.103, 0.425, 12), (0.103, 0.252, 0, 0.103, 0.422, 12), (0.093, 0.29, 0, 0.091, 0.403, 10))
    p.cloud("intake", "unit", "lip", 5, (0.1065, 0.285, 0, 0.0465, 0.365, 16), (0.1065, 0.289, 0, 0.0465, 0.365, 16))
    p.cloud("intake-rib-0", "unit", "case", 6, (0.107, 0.288, -0.35, 0.045, 0.005, 16), (0.107, 0.29, -0.35, 0.045, 0.005, 16))
    p.cloud("intake-rib-1", "unit", "case", 6, (0.107, 0.288, -0.11667, 0.045, 0.005, 16), (0.107, 0.29, -0.11667, 0.045, 0.005, 16))
    p.cloud("intake-rib-2", "unit", "case", 6, (0.107, 0.288, 0.11667, 0.045, 0.005, 16), (0.107, 0.29, 0.11667, 0.045, 0.005, 16))
    p.cloud("intake-rib-3", "unit", "case", 6, (0.107, 0.288, 0.35, 0.045, 0.005, 16), (0.107, 0.29, 0.35, 0.045, 0.005, 16))
    p.cloud("rotating-vane", "vane", "lip", 6, (0.148, 0, 0, 0.035, 0.387, 13), (0.163, 0.015, 0, 0.039, 0.391, 13), (0.181, 0.036, 0, 0.021, 0.387, 13))
    p.dab("status-window", "unit", "display", 7, (0.207, 0.085, 0.272), (0.003, 0.007, 0.024))


draw("🔌️appliances/split-ac-indoor-unit", "unit", PALETTE, [["A white indoor air conditioner opens a long discharge flap","Ein weißes Klimainnengerät öffnet eine lange Ausblaslamelle"],["The curved front panel covers the fan and intake","Die gewölbte Front verdeckt Ventilator und Einlass"]], [
    (50, scale50, [0.105,0,0.098,0.403,0.003], ["Upper vents follow the intake edge","Obere Schlitze folgen der Ansaugkante"], ["Fine coil fins fade inside the shell","Feine Lamellen gehen im Gehäuse auf"]),
    (100, scale100, [0.105,0,0.098,0.403,0.003], ["The narrow discharge lip pivots below","Die schmale Auslasslippe dreht sich unten"], ["Fine coil fins fade inside the shell","Feine Lamellen gehen im Gehäuse auf"]),
    (200, scale200, [0.105,0,0.098,0.403,0.003], ["The curved front panel covers the fan and intake","Die gewölbte Front verdeckt Ventilator und Einlass"], ["Fine coil fins fade inside the shell","Feine Lamellen gehen im Gehäuse auf"]),
    (500, scale500, [0.105,0,0.098,0.403,0.003], ["A white indoor air conditioner opens a long discharge flap","Ein weißes Klimainnengerät öffnet eine lange Ausblaslamelle"], ["Fine coil fins fade inside the shell","Feine Lamellen gehen im Gehäuse auf"]),
])
