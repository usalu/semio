"""🎨 Inline pump with a tall finned motor."""
from garden import draw

PALETTE = {
    "foot": ("softwood", "yellow-ochre-pale", .8),
    "iron": ("cast-iron", "ultramarine-pale", .8),
    "motor": ("painted-aluminium", "shadow-blue", .8),
    "cover": ("steel-sheet", "neutral-tint-pale", .8),
    "disk": ("steel", "neutral-tint", .8),
}


def scale50(p):
    p.cloud("sleeper-0p05", "pallet", "foot", 1, (0.05, 0, 0, 0.05, 0.3, 16), (0.05, 0.105, 0, 0.05, 0.3, 16))
    p.cloud("sleeper-0p4", "pallet", "foot", 1, (0.4, 0, 0, 0.05, 0.3, 16), (0.4, 0.105, 0, 0.05, 0.3, 16))
    p.cloud("sleeper-0p75", "pallet", "foot", 1, (0.75, 0, 0, 0.05, 0.3, 16), (0.75, 0.105, 0, 0.05, 0.3, 16))
    p.cloud("boards", "pallet", "foot", 2, (0.4, 0.105, 0, 0.4, 0.3, 16), (0.4, 0.144, 0, 0.4, 0.3, 16))
    p.cloud("base", "pump", "iron", 3, (0.4, 0.144, 0, 0.11, 0.09, 16), (0.4, 0.214, 0, 0.11, 0.09, 16))
    p.dab("volute", "pump", "iron", 4, (0.4, 0.304, 0), (0.14, 0.097, 0.142))
    p.branch("flange-suction", "pump", "iron", 5, (0.22, 0.304, 0, 0.1), (0.242, 0.304, 0, 0.1))
    p.branch("blank-suction", "blanks", "disk", 6, (0.198, 0.304, 0, 0.097), (0.22, 0.304, 0, 0.097))
    p.branch("flange-delivery", "pump", "iron", 5, (0.558, 0.304, 0, 0.1), (0.58, 0.304, 0, 0.1))
    p.branch("blank-delivery", "blanks", "disk", 6, (0.58, 0.304, 0, 0.097), (0.602, 0.304, 0, 0.097))
    p.cloud("lantern", "pump", "iron", 4, (0.4, 0.38, 0, 0.11, 0.11), (0.4, 0.45, 0, 0.08, 0.08), (0.4, 0.52, 0, 0.125, 0.125))
    p.cloud("motor", "pump", "motor", 5, (0.4, 0.52, 0, 0.12, 0.12), (0.4, 0.55, 0, 0.1, 0.1), (0.4, 0.8, 0, 0.1, 0.1))
    p.cloud("cowl", "pump", "cover", 6, (0.4, 0.8, 0, 0.104, 0.104), (0.4, 0.9, 0, 0.104, 0.104), (0.4, 0.92, 0, 0.084, 0.084))
    p.cloud("terminal", "pump", "motor", 6, (0.4, 0.6, -0.125, 0.06, 0.04, 16), (0.4, 0.72, -0.125, 0.06, 0.04, 16))
    p.branch("rib-0", "pump", "motor", 6, (0.498, 0.548, 0, 0.008), (0.498, 0.79, 0, 0.008))
    p.branch("rib-1", "pump", "motor", 6, (0.48487, 0.548, 0.049, 0.008), (0.48487, 0.79, 0.049, 0.008))
    p.branch("rib-2", "pump", "motor", 6, (0.449, 0.548, 0.08487, 0.008), (0.449, 0.79, 0.08487, 0.008))
    p.branch("rib-3", "pump", "motor", 6, (0.4, 0.548, 0.098, 0.008), (0.4, 0.79, 0.098, 0.008))
    p.branch("rib-4", "pump", "motor", 6, (0.351, 0.548, 0.08487, 0.008), (0.351, 0.79, 0.08487, 0.008))
    p.branch("rib-5", "pump", "motor", 6, (0.31513, 0.548, 0.049, 0.008), (0.31513, 0.79, 0.049, 0.008))
    p.branch("rib-6", "pump", "motor", 6, (0.302, 0.548, 0, 0.008), (0.302, 0.79, 0, 0.008))
    p.branch("rib-7", "pump", "motor", 6, (0.31513, 0.548, -0.049, 0.008), (0.31513, 0.79, -0.049, 0.008))
    p.branch("rib-8", "pump", "motor", 6, (0.351, 0.548, -0.08487, 0.008), (0.351, 0.79, -0.08487, 0.008))
    p.branch("rib-9", "pump", "motor", 6, (0.4, 0.548, -0.098, 0.008), (0.4, 0.79, -0.098, 0.008))
    p.branch("rib-10", "pump", "motor", 6, (0.449, 0.548, -0.08487, 0.008), (0.449, 0.79, -0.08487, 0.008))
    p.branch("rib-11", "pump", "motor", 6, (0.48487, 0.548, -0.049, 0.008), (0.48487, 0.79, -0.049, 0.008))


def scale100(p):
    p.cloud("sleeper-0p05", "pallet", "foot", 1, (0.05, 0, 0, 0.05, 0.3, 16), (0.05, 0.105, 0, 0.05, 0.3, 16))
    p.cloud("sleeper-0p4", "pallet", "foot", 1, (0.4, 0, 0, 0.05, 0.3, 16), (0.4, 0.105, 0, 0.05, 0.3, 16))
    p.cloud("sleeper-0p75", "pallet", "foot", 1, (0.75, 0, 0, 0.05, 0.3, 16), (0.75, 0.105, 0, 0.05, 0.3, 16))
    p.cloud("boards", "pallet", "foot", 2, (0.4, 0.105, 0, 0.4, 0.3, 16), (0.4, 0.144, 0, 0.4, 0.3, 16))
    p.cloud("base", "pump", "iron", 3, (0.4, 0.144, 0, 0.11, 0.09, 16), (0.4, 0.214, 0, 0.11, 0.09, 16))
    p.dab("volute", "pump", "iron", 4, (0.4, 0.304, 0), (0.14, 0.097, 0.142))
    p.branch("flange-suction", "pump", "iron", 5, (0.22, 0.304, 0, 0.1), (0.242, 0.304, 0, 0.1))
    p.branch("blank-suction", "blanks", "disk", 6, (0.198, 0.304, 0, 0.097), (0.22, 0.304, 0, 0.097))
    p.branch("flange-delivery", "pump", "iron", 5, (0.558, 0.304, 0, 0.1), (0.58, 0.304, 0, 0.1))
    p.branch("blank-delivery", "blanks", "disk", 6, (0.58, 0.304, 0, 0.097), (0.602, 0.304, 0, 0.097))
    p.cloud("lantern", "pump", "iron", 4, (0.4, 0.38, 0, 0.11, 0.11), (0.4, 0.45, 0, 0.08, 0.08), (0.4, 0.52, 0, 0.125, 0.125))
    p.cloud("motor", "pump", "motor", 5, (0.4, 0.52, 0, 0.12, 0.12), (0.4, 0.55, 0, 0.1, 0.1), (0.4, 0.8, 0, 0.1, 0.1))
    p.cloud("cowl", "pump", "cover", 6, (0.4, 0.8, 0, 0.104, 0.104), (0.4, 0.9, 0, 0.104, 0.104), (0.4, 0.92, 0, 0.084, 0.084))
    p.cloud("terminal", "pump", "motor", 6, (0.4, 0.6, -0.125, 0.06, 0.04, 16), (0.4, 0.72, -0.125, 0.06, 0.04, 16))
    p.branch("rib-0", "pump", "motor", 6, (0.498, 0.548, 0, 0.008), (0.498, 0.79, 0, 0.008))
    p.branch("rib-1", "pump", "motor", 6, (0.4693, 0.548, 0.0693, 0.008), (0.4693, 0.79, 0.0693, 0.008))
    p.branch("rib-2", "pump", "motor", 6, (0.4, 0.548, 0.098, 0.008), (0.4, 0.79, 0.098, 0.008))
    p.branch("rib-3", "pump", "motor", 6, (0.3307, 0.548, 0.0693, 0.008), (0.3307, 0.79, 0.0693, 0.008))
    p.branch("rib-4", "pump", "motor", 6, (0.302, 0.548, 0, 0.008), (0.302, 0.79, 0, 0.008))
    p.branch("rib-5", "pump", "motor", 6, (0.3307, 0.548, -0.0693, 0.008), (0.3307, 0.79, -0.0693, 0.008))
    p.branch("rib-6", "pump", "motor", 6, (0.4, 0.548, -0.098, 0.008), (0.4, 0.79, -0.098, 0.008))
    p.branch("rib-7", "pump", "motor", 6, (0.4693, 0.548, -0.0693, 0.008), (0.4693, 0.79, -0.0693, 0.008))


def scale200(p):
    p.cloud("sleeper-0p05", "pallet", "foot", 1, (0.05, 0, 0, 0.05, 0.3, 16), (0.05, 0.105, 0, 0.05, 0.3, 16))
    p.cloud("sleeper-0p4", "pallet", "foot", 1, (0.4, 0, 0, 0.05, 0.3, 16), (0.4, 0.105, 0, 0.05, 0.3, 16))
    p.cloud("sleeper-0p75", "pallet", "foot", 1, (0.75, 0, 0, 0.05, 0.3, 16), (0.75, 0.105, 0, 0.05, 0.3, 16))
    p.cloud("boards", "pallet", "foot", 2, (0.4, 0.105, 0, 0.4, 0.3, 16), (0.4, 0.144, 0, 0.4, 0.3, 16))
    p.cloud("base", "pump", "iron", 3, (0.4, 0.144, 0, 0.11, 0.09, 16), (0.4, 0.214, 0, 0.11, 0.09, 16))
    p.dab("volute", "pump", "iron", 4, (0.4, 0.304, 0), (0.14, 0.097, 0.142))
    p.branch("flange-suction", "pump", "iron", 5, (0.22, 0.304, 0, 0.1), (0.242, 0.304, 0, 0.1))
    p.branch("blank-suction", "blanks", "disk", 6, (0.198, 0.304, 0, 0.097), (0.22, 0.304, 0, 0.097))
    p.branch("flange-delivery", "pump", "iron", 5, (0.558, 0.304, 0, 0.1), (0.58, 0.304, 0, 0.1))
    p.branch("blank-delivery", "blanks", "disk", 6, (0.58, 0.304, 0, 0.097), (0.602, 0.304, 0, 0.097))
    p.cloud("lantern", "pump", "iron", 4, (0.4, 0.38, 0, 0.11, 0.11), (0.4, 0.45, 0, 0.08, 0.08), (0.4, 0.52, 0, 0.125, 0.125))
    p.cloud("motor", "pump", "motor", 5, (0.4, 0.52, 0, 0.12, 0.12), (0.4, 0.55, 0, 0.1, 0.1), (0.4, 0.8, 0, 0.1, 0.1))
    p.cloud("cowl", "pump", "cover", 6, (0.4, 0.8, 0, 0.104, 0.104), (0.4, 0.9, 0, 0.104, 0.104), (0.4, 0.92, 0, 0.084, 0.084))
    p.cloud("terminal", "pump", "motor", 6, (0.4, 0.6, -0.125, 0.06, 0.04, 16), (0.4, 0.72, -0.125, 0.06, 0.04, 16))
    p.branch("rib-0", "pump", "motor", 6, (0.498, 0.548, 0, 0.008), (0.498, 0.79, 0, 0.008))
    p.branch("rib-1", "pump", "motor", 6, (0.449, 0.548, 0.08487, 0.008), (0.449, 0.79, 0.08487, 0.008))
    p.branch("rib-2", "pump", "motor", 6, (0.351, 0.548, 0.08487, 0.008), (0.351, 0.79, 0.08487, 0.008))
    p.branch("rib-3", "pump", "motor", 6, (0.302, 0.548, 0, 0.008), (0.302, 0.79, 0, 0.008))
    p.branch("rib-4", "pump", "motor", 6, (0.351, 0.548, -0.08487, 0.008), (0.351, 0.79, -0.08487, 0.008))
    p.branch("rib-5", "pump", "motor", 6, (0.449, 0.548, -0.08487, 0.008), (0.449, 0.79, -0.08487, 0.008))


def scale500(p):
    p.cloud("sleeper-0p05", "pallet", "foot", 1, (0.05, 0, 0, 0.05, 0.3, 16), (0.05, 0.105, 0, 0.05, 0.3, 16))
    p.cloud("sleeper-0p4", "pallet", "foot", 1, (0.4, 0, 0, 0.05, 0.3, 16), (0.4, 0.105, 0, 0.05, 0.3, 16))
    p.cloud("sleeper-0p75", "pallet", "foot", 1, (0.75, 0, 0, 0.05, 0.3, 16), (0.75, 0.105, 0, 0.05, 0.3, 16))
    p.cloud("boards", "pallet", "foot", 2, (0.4, 0.105, 0, 0.4, 0.3, 16), (0.4, 0.144, 0, 0.4, 0.3, 16))
    p.cloud("base", "pump", "iron", 3, (0.4, 0.144, 0, 0.11, 0.09, 16), (0.4, 0.214, 0, 0.11, 0.09, 16))
    p.dab("volute", "pump", "iron", 4, (0.4, 0.304, 0), (0.14, 0.097, 0.142))
    p.branch("flange-suction", "pump", "iron", 5, (0.22, 0.304, 0, 0.1), (0.242, 0.304, 0, 0.1))
    p.branch("blank-suction", "blanks", "disk", 6, (0.198, 0.304, 0, 0.097), (0.22, 0.304, 0, 0.097))
    p.branch("flange-delivery", "pump", "iron", 5, (0.558, 0.304, 0, 0.1), (0.58, 0.304, 0, 0.1))
    p.branch("blank-delivery", "blanks", "disk", 6, (0.58, 0.304, 0, 0.097), (0.602, 0.304, 0, 0.097))
    p.cloud("lantern", "pump", "iron", 4, (0.4, 0.38, 0, 0.11, 0.11), (0.4, 0.45, 0, 0.08, 0.08), (0.4, 0.52, 0, 0.125, 0.125))
    p.cloud("motor", "pump", "motor", 5, (0.4, 0.52, 0, 0.12, 0.12), (0.4, 0.55, 0, 0.1, 0.1), (0.4, 0.8, 0, 0.1, 0.1))
    p.cloud("cowl", "pump", "cover", 6, (0.4, 0.8, 0, 0.104, 0.104), (0.4, 0.9, 0, 0.104, 0.104), (0.4, 0.92, 0, 0.084, 0.084))
    p.cloud("terminal", "pump", "motor", 6, (0.4, 0.6, -0.125, 0.06, 0.04, 16), (0.4, 0.72, -0.125, 0.06, 0.04, 16))
    p.branch("rib-0", "pump", "motor", 6, (0.498, 0.548, 0, 0.008), (0.498, 0.79, 0, 0.008))
    p.branch("rib-1", "pump", "motor", 6, (0.4, 0.548, 0.098, 0.008), (0.4, 0.79, 0.098, 0.008))
    p.branch("rib-2", "pump", "motor", 6, (0.302, 0.548, 0, 0.008), (0.302, 0.79, 0, 0.008))
    p.branch("rib-3", "pump", "motor", 6, (0.4, 0.548, -0.098, 0.008), (0.4, 0.79, -0.098, 0.008))


draw("🧱️components/used-dry-rotor-inline-pump", "pallet", PALETTE, [["Inline pump with a tall finned motor","Inlinepumpe mit hohem Rippenmotor"],["Blanks close the opposing horizontal flanges","Blinddeckel schließen die gegenüberliegenden Flansche"]], [
    (50, scale50, [0.4,0,0.4,0.3,0.008], ["Volute, lantern and cooling ribs","Spirale, Laterne und Kühlrippen"], ["Tiny cap screws","Kleine Deckelschrauben"]),
    (100, scale100, [0.4,0,0.4,0.3,0.008], ["Motor and side terminal box","Motor und seitlicher Klemmenkasten"], ["Tiny cap screws","Kleine Deckelschrauben"]),
    (200, scale200, [0.4,0,0.4,0.3,0.008], ["Two blank flanges","Zwei Blindflansche"], ["Tiny cap screws","Kleine Deckelschrauben"]),
    (500, scale500, [0.4,0,0.4,0.3,0.008], ["Vertical motor above volute","Stehender Motor über Spirale"], ["Tiny cap screws","Kleine Deckelschrauben"]),
])
