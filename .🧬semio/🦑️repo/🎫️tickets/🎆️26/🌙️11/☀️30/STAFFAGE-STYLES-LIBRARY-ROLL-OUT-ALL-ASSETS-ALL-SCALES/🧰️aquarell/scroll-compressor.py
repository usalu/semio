"""🎨 Scroll compressor with a removable dome."""
from garden import draw

PALETTE = {
    "body": ("steel-shell", "neutral-tint", .8),
    "cap": ("steel-shell", "shadow-blue", .8),
    "tube": ("copper", "burnt-sienna", .8),
    "box": ("pa-plastic", "graphite", .8),
    "scroll": ("cast-aluminium", "neutral-tint-pale", .8),
    "rotor": ("electrical-steel", "ultramarine-pale", .8),
}


def scale50(p):
    p.cloud("can", "shell", "body", 3, (0, 0, 0, 0.089, 0.092), (0, 0.025, 0, 0.119, 0.119), (0, 0.3, 0, 0.119, 0.119), (0, 0.318, 0, 0.116, 0.116))
    p.branch("bezel", "shell", "cap", 6, (0, .26, -.145, .053), (0, .26, -.112, .053))
    p.branch("window", "shell", "rotor", 7, (0, .26, -.146, .040), (0, .26, -.14, .040))
    p.cloud("dome", "dome", "cap", 4, (0, 0.318, 0, 0.124, 0.123), (0, 0.348, 0, 0.117, 0.117), (0, 0.383, 0, 0.092, 0.092), (0, 0.399, 0, 0.04, 0.04))
    p.branch("discharge", "dome", "tube", 6, (0.02, 0.392, 0, 0.009), (0.025, 0.43, 0, 0.009))
    p.branch("suction", "shell", "tube", 5, (-0.185, 0.27, -0.015, 0.014), (-0.103, 0.27, -0.015, 0.014))
    p.cloud("terminal", "terminal", "box", 5, (0.136, 0.204, 0, 0.024, 0.036, 16), (0.136, 0.298, 0, 0.024, 0.036, 16))
    p.cloud("shaft", "crank", "rotor", 3, (0, 0.04, 0, 0.046, 0.046), (0, 0.22, 0, 0.051, 0.051), (0, 0.242, 0, 0.02, 0.02))
    p.cloud("orbit", "orbiter", "scroll", 4, (0, 0.217, 0, 0.071, 0.071), (0, 0.243, 0, 0.071, 0.071))
    p.branch("wrap-0", "orbiter", "scroll", 5, (0.024, 0.265, 0, 0.009), (0.02571, 0.265, 0.01065, 0.009))
    p.branch("wrap-1", "orbiter", "scroll", 5, (0.02571, 0.265, 0.01065, 0.009), (0.02239, 0.265, 0.02239, 0.009))
    p.branch("wrap-2", "orbiter", "scroll", 5, (0.02239, 0.265, 0.02239, 0.009), (0.01359, 0.265, 0.0328, 0.009))
    p.branch("wrap-3", "orbiter", "scroll", 5, (0.01359, 0.265, 0.0328, 0.009), (0, 0.265, 0.03933, 0.009))
    p.branch("wrap-4", "orbiter", "scroll", 5, (0, 0.265, 0.03933, 0.009), (-0.01652, 0.265, 0.03988, 0.009))
    p.branch("wrap-5", "orbiter", "scroll", 5, (-0.01652, 0.265, 0.03988, 0.009), (-0.03323, 0.265, 0.03323, 0.009))
    p.branch("wrap-6", "orbiter", "scroll", 5, (-0.03323, 0.265, 0.03323, 0.009), (-0.04696, 0.265, 0.01945, 0.009))
    p.branch("wrap-7", "orbiter", "scroll", 5, (-0.04696, 0.265, 0.01945, 0.009), (-0.05467, 0.265, 0, 0.009))
    p.branch("wrap-8", "orbiter", "scroll", 5, (-0.05467, 0.265, 0, 0.009), (-0.05405, 0.265, -0.02239, 0.009))
    p.branch("wrap-9", "orbiter", "scroll", 5, (-0.05405, 0.265, -0.02239, 0.009), (-0.04408, 0.265, -0.04408, 0.009))
    p.branch("wrap-10", "orbiter", "scroll", 5, (-0.04408, 0.265, -0.04408, 0.009), (-0.02532, 0.265, -0.06113, 0.009))
    p.branch("wrap-11", "orbiter", "scroll", 5, (-0.02532, 0.265, -0.06113, 0.009), (0, 0.265, -0.07, 0.009))


def scale100(p):
    p.cloud("can", "shell", "body", 3, (0, 0, 0, 0.089, 0.092), (0, 0.025, 0, 0.119, 0.119), (0, 0.3, 0, 0.119, 0.119), (0, 0.318, 0, 0.116, 0.116))
    p.branch("bezel", "shell", "cap", 6, (0, .26, -.145, .053), (0, .26, -.112, .053))
    p.branch("window", "shell", "rotor", 7, (0, .26, -.146, .040), (0, .26, -.14, .040))
    p.cloud("dome", "dome", "cap", 4, (0, 0.318, 0, 0.124, 0.123), (0, 0.348, 0, 0.117, 0.117), (0, 0.383, 0, 0.092, 0.092), (0, 0.399, 0, 0.04, 0.04))
    p.branch("discharge", "dome", "tube", 6, (0.02, 0.392, 0, 0.009), (0.025, 0.43, 0, 0.009))
    p.branch("suction", "shell", "tube", 5, (-0.185, 0.27, -0.015, 0.014), (-0.103, 0.27, -0.015, 0.014))
    p.cloud("terminal", "terminal", "box", 5, (0.136, 0.204, 0, 0.024, 0.036, 16), (0.136, 0.298, 0, 0.024, 0.036, 16))
    p.cloud("shaft", "crank", "rotor", 3, (0, 0.04, 0, 0.046, 0.046), (0, 0.22, 0, 0.051, 0.051), (0, 0.242, 0, 0.02, 0.02))
    p.cloud("orbit", "orbiter", "scroll", 4, (0, 0.217, 0, 0.071, 0.071), (0, 0.243, 0, 0.071, 0.071))
    p.branch("wrap-0", "orbiter", "scroll", 5, (0.024, 0.265, 0, 0.009), (0.02548, 0.265, 0.01298, 0.009))
    p.branch("wrap-1", "orbiter", "scroll", 5, (0.02548, 0.265, 0.01298, 0.009), (0.01951, 0.265, 0.02686, 0.009))
    p.branch("wrap-2", "orbiter", "scroll", 5, (0.01951, 0.265, 0.02686, 0.009), (0.00591, 0.265, 0.03733, 0.009))
    p.branch("wrap-3", "orbiter", "scroll", 5, (0.00591, 0.265, 0.03733, 0.009), (-0.0131, 0.265, 0.04032, 0.009))
    p.branch("wrap-4", "orbiter", "scroll", 5, (-0.0131, 0.265, 0.04032, 0.009), (-0.03323, 0.265, 0.03323, 0.009))
    p.branch("wrap-5", "orbiter", "scroll", 5, (-0.03323, 0.265, 0.03323, 0.009), (-0.04907, 0.265, 0.01595, 0.009))
    p.branch("wrap-6", "orbiter", "scroll", 5, (-0.04907, 0.265, 0.01595, 0.009), (-0.05551, 0.265, -0.00879, 0.009))
    p.branch("wrap-7", "orbiter", "scroll", 5, (-0.05551, 0.265, -0.00879, 0.009), (-0.04919, 0.265, -0.03574, 0.009))
    p.branch("wrap-8", "orbiter", "scroll", 5, (-0.04919, 0.265, -0.03574, 0.009), (-0.02969, 0.265, -0.05827, 0.009))
    p.branch("wrap-9", "orbiter", "scroll", 5, (-0.02969, 0.265, -0.05827, 0.009), (0, 0.265, -0.07, 0.009))


def scale200(p):
    p.cloud("can", "shell", "body", 3, (0, 0, 0, 0.089, 0.092), (0, 0.025, 0, 0.119, 0.119), (0, 0.3, 0, 0.119, 0.119), (0, 0.318, 0, 0.116, 0.116))
    p.branch("bezel", "shell", "cap", 6, (0, .26, -.145, .053), (0, .26, -.112, .053))
    p.branch("window", "shell", "rotor", 7, (0, .26, -.146, .040), (0, .26, -.14, .040))
    p.cloud("dome", "dome", "cap", 4, (0, 0.318, 0, 0.124, 0.123), (0, 0.348, 0, 0.117, 0.117), (0, 0.383, 0, 0.092, 0.092), (0, 0.399, 0, 0.04, 0.04))
    p.branch("discharge", "dome", "tube", 6, (0.02, 0.392, 0, 0.009), (0.025, 0.43, 0, 0.009))
    p.branch("suction", "shell", "tube", 5, (-0.185, 0.27, -0.015, 0.014), (-0.103, 0.27, -0.015, 0.014))
    p.cloud("terminal", "terminal", "box", 5, (0.136, 0.204, 0, 0.024, 0.036, 16), (0.136, 0.298, 0, 0.024, 0.036, 16))
    p.cloud("shaft", "crank", "rotor", 3, (0, 0.04, 0, 0.046, 0.046), (0, 0.22, 0, 0.051, 0.051), (0, 0.242, 0, 0.02, 0.02))
    p.cloud("orbit", "orbiter", "scroll", 4, (0, 0.217, 0, 0.071, 0.071), (0, 0.243, 0, 0.071, 0.071))
    p.branch("wrap-0", "orbiter", "scroll", 5, (0.024, 0.265, 0, 0.009), (0.02474, 0.265, 0.01653, 0.009))
    p.branch("wrap-1", "orbiter", "scroll", 5, (0.02474, 0.265, 0.01653, 0.009), (0.01359, 0.265, 0.0328, 0.009))
    p.branch("wrap-2", "orbiter", "scroll", 5, (0.01359, 0.265, 0.0328, 0.009), (-0.00805, 0.265, 0.04046, 0.009))
    p.branch("wrap-3", "orbiter", "scroll", 5, (-0.00805, 0.265, 0.04046, 0.009), (-0.03323, 0.265, 0.03323, 0.009))
    p.branch("wrap-4", "orbiter", "scroll", 5, (-0.03323, 0.265, 0.03323, 0.009), (-0.05174, 0.265, 0.01029, 0.009))
    p.branch("wrap-5", "orbiter", "scroll", 5, (-0.05174, 0.265, 0.01029, 0.009), (-0.05405, 0.265, -0.02239, 0.009))
    p.branch("wrap-6", "orbiter", "scroll", 5, (-0.05405, 0.265, -0.02239, 0.009), (-0.0357, 0.265, -0.05342, 0.009))
    p.branch("wrap-7", "orbiter", "scroll", 5, (-0.0357, 0.265, -0.05342, 0.009), (0, 0.265, -0.07, 0.009))


def scale500(p):
    p.cloud("can", "shell", "body", 3, (0, 0, 0, 0.089, 0.092), (0, 0.025, 0, 0.119, 0.119), (0, 0.3, 0, 0.119, 0.119), (0, 0.318, 0, 0.116, 0.116))
    p.branch("bezel", "shell", "cap", 6, (0, .26, -.145, .053), (0, .26, -.112, .053))
    p.branch("window", "shell", "rotor", 7, (0, .26, -.146, .040), (0, .26, -.14, .040))
    p.cloud("dome", "dome", "cap", 4, (0, 0.318, 0, 0.124, 0.123), (0, 0.348, 0, 0.117, 0.117), (0, 0.383, 0, 0.092, 0.092), (0, 0.399, 0, 0.04, 0.04))
    p.branch("discharge", "dome", "tube", 6, (0.02, 0.392, 0, 0.009), (0.025, 0.43, 0, 0.009))
    p.branch("suction", "shell", "tube", 5, (-0.185, 0.27, -0.015, 0.014), (-0.103, 0.27, -0.015, 0.014))
    p.cloud("terminal", "terminal", "box", 5, (0.136, 0.204, 0, 0.024, 0.036, 16), (0.136, 0.298, 0, 0.024, 0.036, 16))
    p.cloud("shaft", "crank", "rotor", 3, (0, 0.04, 0, 0.046, 0.046), (0, 0.22, 0, 0.051, 0.051), (0, 0.242, 0, 0.02, 0.02))
    p.cloud("orbit", "orbiter", "scroll", 4, (0, 0.217, 0, 0.071, 0.071), (0, 0.243, 0, 0.071, 0.071))
    p.branch("wrap-0", "orbiter", "scroll", 5, (0.024, 0.265, 0, 0.009), (0.02239, 0.265, 0.02239, 0.009))
    p.branch("wrap-1", "orbiter", "scroll", 5, (0.02239, 0.265, 0.02239, 0.009), (0, 0.265, 0.03933, 0.009))
    p.branch("wrap-2", "orbiter", "scroll", 5, (0, 0.265, 0.03933, 0.009), (-0.03323, 0.265, 0.03323, 0.009))
    p.branch("wrap-3", "orbiter", "scroll", 5, (-0.03323, 0.265, 0.03323, 0.009), (-0.05467, 0.265, 0, 0.009))
    p.branch("wrap-4", "orbiter", "scroll", 5, (-0.05467, 0.265, 0, 0.009), (-0.04408, 0.265, -0.04408, 0.009))
    p.branch("wrap-5", "orbiter", "scroll", 5, (-0.04408, 0.265, -0.04408, 0.009), (0, 0.265, -0.07, 0.009))


draw("🏗️machinery/scroll-compressor", "shell", PALETTE, [["Scroll compressor with a removable dome","Scrollverdichter mit abnehmbarem Dom"],["Rounded upright can with side terminal cover","Runder stehender Topf mit seitlichem Klemmenkasten"]], [
    (50, scale50, [0,-0.013,0.16,0.13,0.004], ["Internal scroll and crank","Innere Spirale und Kurbel"], ["Small electrical terminals","Kleine Anschlussstifte"]),
    (100, scale100, [0,-0.013,0.16,0.13,0.004], ["Dome above the motor shell","Dom über Motortopf"], ["Small electrical terminals","Kleine Anschlussstifte"]),
    (200, scale200, [0,-0.013,0.16,0.13,0.004], ["Shell and projecting pipes","Mantel und Rohrstutzen"], ["Small electrical terminals","Kleine Anschlussstifte"]),
    (500, scale500, [0,-0.013,0.16,0.13,0.004], ["Compact vertical compressor","Kompakter stehender Verdichter"], ["Small electrical terminals","Kleine Anschlussstifte"]),
])
