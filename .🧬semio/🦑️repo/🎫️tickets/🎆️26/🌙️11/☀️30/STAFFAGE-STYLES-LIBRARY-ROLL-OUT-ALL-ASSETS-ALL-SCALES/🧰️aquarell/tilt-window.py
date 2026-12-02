"""🎨 Timber tilt sash in a deep frame."""
from garden import draw

PALETTE = {
    "frame": ("timber", "yellow-ochre", .8),
    "sash": ("timber", "yellow-ochre-pale", .8),
    "glass": ("glass", "ultramarine-pale", .8),
    "metal": ("steel", "neutral-tint", .8),
    "seal": ("epdm", "graphite", .8),
}


def scale50(p):
    p.cloud("jamb-l", "sill", "frame", 3, (0, 0, 0.425, 0.15, 0.025, 16), (0, 1.324, 0.425, 0.15, 0.025, 16))
    p.cloud("jamb-r", "sill", "frame", 3, (0, 0, -0.425, 0.15, 0.025, 16), (0, 1.324, -0.425, 0.15, 0.025, 16))
    p.cloud("frame-0", "sill", "frame", 3, (0, 0, 0, 0.15, 0.4, 16), (0, 0.05, 0, 0.15, 0.4, 16))
    p.cloud("frame-1p274", "sill", "frame", 3, (0, 1.274, 0, 0.15, 0.4, 16), (0, 1.324, 0, 0.15, 0.4, 16))
    p.cloud("glass", "sash", "glass", 4, (0, 0.142, 0, 0.014, 0.318, 16), (0, 1.18, 0, 0.014, 0.318, 16))
    p.cloud("stile-minus-0p388", "sash", "sash", 5, (0, 0.062, -0.353, 0.045, 0.035, 16), (0, 1.262, -0.353, 0.045, 0.035, 16))
    p.cloud("stile-0p318", "sash", "sash", 5, (0, 0.062, 0.353, 0.045, 0.035, 16), (0, 1.262, 0.353, 0.045, 0.035, 16))
    p.cloud("rail-0p062", "sash", "sash", 5, (0, 0.062, 0, 0.045, 0.32, 16), (0, 0.142, 0, 0.045, 0.32, 16))
    p.cloud("rail-1p182", "sash", "sash", 5, (0, 1.182, 0, 0.045, 0.32, 16), (0, 1.262, 0, 0.045, 0.32, 16))
    p.cloud("lever", "sash", "metal", 7, (-0.064, 0.63, 0.335, 0.02, 0.015, 16), (-0.064, 0.77, 0.335, 0.02, 0.015, 16))
    p.cloud("hinge", "sill", "metal", 5, (-0.083, 0.05, 0, 0.03, 0.33, 16), (-0.083, 0.058, 0, 0.03, 0.33, 16))


def scale100(p):
    p.cloud("jamb-l", "sill", "frame", 3, (0, 0, 0.425, 0.15, 0.025, 16), (0, 1.324, 0.425, 0.15, 0.025, 16))
    p.cloud("jamb-r", "sill", "frame", 3, (0, 0, -0.425, 0.15, 0.025, 16), (0, 1.324, -0.425, 0.15, 0.025, 16))
    p.cloud("frame-0", "sill", "frame", 3, (0, 0, 0, 0.15, 0.4, 16), (0, 0.05, 0, 0.15, 0.4, 16))
    p.cloud("frame-1p274", "sill", "frame", 3, (0, 1.274, 0, 0.15, 0.4, 16), (0, 1.324, 0, 0.15, 0.4, 16))
    p.cloud("glass", "sash", "glass", 4, (0, 0.142, 0, 0.014, 0.318, 16), (0, 1.18, 0, 0.014, 0.318, 16))
    p.cloud("stile-minus-0p388", "sash", "sash", 5, (0, 0.062, -0.353, 0.045, 0.035, 16), (0, 1.262, -0.353, 0.045, 0.035, 16))
    p.cloud("stile-0p318", "sash", "sash", 5, (0, 0.062, 0.353, 0.045, 0.035, 16), (0, 1.262, 0.353, 0.045, 0.035, 16))
    p.cloud("rail-0p062", "sash", "sash", 5, (0, 0.062, 0, 0.045, 0.32, 16), (0, 0.142, 0, 0.045, 0.32, 16))
    p.cloud("rail-1p182", "sash", "sash", 5, (0, 1.182, 0, 0.045, 0.32, 16), (0, 1.262, 0, 0.045, 0.32, 16))
    p.cloud("lever", "sash", "metal", 7, (-0.064, 0.63, 0.335, 0.02, 0.015, 16), (-0.064, 0.77, 0.335, 0.02, 0.015, 16))
    p.cloud("hinge", "sill", "metal", 5, (-0.083, 0.05, 0, 0.03, 0.33, 16), (-0.083, 0.058, 0, 0.03, 0.33, 16))


def scale200(p):
    p.cloud("jamb-l", "sill", "frame", 3, (0, 0, 0.425, 0.15, 0.025, 16), (0, 1.324, 0.425, 0.15, 0.025, 16))
    p.cloud("jamb-r", "sill", "frame", 3, (0, 0, -0.425, 0.15, 0.025, 16), (0, 1.324, -0.425, 0.15, 0.025, 16))
    p.cloud("frame-0", "sill", "frame", 3, (0, 0, 0, 0.15, 0.4, 16), (0, 0.05, 0, 0.15, 0.4, 16))
    p.cloud("frame-1p274", "sill", "frame", 3, (0, 1.274, 0, 0.15, 0.4, 16), (0, 1.324, 0, 0.15, 0.4, 16))
    p.cloud("glass", "sash", "glass", 4, (0, 0.142, 0, 0.014, 0.318, 16), (0, 1.18, 0, 0.014, 0.318, 16))
    p.cloud("stile-minus-0p388", "sash", "sash", 5, (0, 0.062, -0.353, 0.045, 0.035, 16), (0, 1.262, -0.353, 0.045, 0.035, 16))
    p.cloud("stile-0p318", "sash", "sash", 5, (0, 0.062, 0.353, 0.045, 0.035, 16), (0, 1.262, 0.353, 0.045, 0.035, 16))
    p.cloud("rail-0p062", "sash", "sash", 5, (0, 0.062, 0, 0.045, 0.32, 16), (0, 0.142, 0, 0.045, 0.32, 16))
    p.cloud("rail-1p182", "sash", "sash", 5, (0, 1.182, 0, 0.045, 0.32, 16), (0, 1.262, 0, 0.045, 0.32, 16))
    p.cloud("lever", "sash", "metal", 7, (-0.064, 0.63, 0.335, 0.02, 0.015, 16), (-0.064, 0.77, 0.335, 0.02, 0.015, 16))


def scale500(p):
    p.cloud("jamb-l", "sill", "frame", 3, (0, 0, 0.425, 0.15, 0.025, 16), (0, 1.324, 0.425, 0.15, 0.025, 16))
    p.cloud("jamb-r", "sill", "frame", 3, (0, 0, -0.425, 0.15, 0.025, 16), (0, 1.324, -0.425, 0.15, 0.025, 16))
    p.cloud("frame-0", "sill", "frame", 3, (0, 0, 0, 0.15, 0.4, 16), (0, 0.05, 0, 0.15, 0.4, 16))
    p.cloud("frame-1p274", "sill", "frame", 3, (0, 1.274, 0, 0.15, 0.4, 16), (0, 1.324, 0, 0.15, 0.4, 16))
    p.cloud("glass", "sash", "glass", 4, (0, 0.142, 0, 0.014, 0.318, 16), (0, 1.18, 0, 0.014, 0.318, 16))
    p.cloud("stile-minus-0p388", "sash", "sash", 5, (0, 0.062, -0.353, 0.045, 0.035, 16), (0, 1.262, -0.353, 0.045, 0.035, 16))
    p.cloud("stile-0p318", "sash", "sash", 5, (0, 0.062, 0.353, 0.045, 0.035, 16), (0, 1.262, 0.353, 0.045, 0.035, 16))
    p.cloud("rail-0p062", "sash", "sash", 5, (0, 0.062, 0, 0.045, 0.32, 16), (0, 0.142, 0, 0.045, 0.32, 16))
    p.cloud("rail-1p182", "sash", "sash", 5, (0, 1.182, 0, 0.045, 0.32, 16), (0, 1.262, 0, 0.045, 0.32, 16))


draw("🧱️components/tilt-window", "sill", PALETTE, [["Timber tilt sash in a deep frame","Holzkippflügel im tiefen Blendrahmen"],["Glazing tilts on the sill hinge","Verglasung kippt am unteren Band"]], [
    (50, scale50, [0,0,0.15,0.45,0.008], ["Sash rebates and lever","Flügelfalze und Hebel"], ["Fine edge spacers","Feine Randverbinder"]),
    (100, scale100, [0,0,0.15,0.45,0.008], ["Opening leaf in outer frame","Kippflügel im Blendrahmen"], ["Fine edge spacers","Feine Randverbinder"]),
    (200, scale200, [0,0,0.15,0.45,0.008], ["Glass and rails","Glas und Riegel"], ["Fine edge spacers","Feine Randverbinder"]),
    (500, scale500, [0,0,0.15,0.45,0.008], ["Deep frame and tilting sash","Tiefer Rahmen und Kippflügel"], ["Fine edge spacers","Feine Randverbinder"]),
])
