"""🌿 A low three-way fork supports a compact maple crown speckled with ochre"""
from garden import draw

PALETTE = {
    "wood": ("maple-bark", "sepia", .66),
    "twig": ("maple-bark-young", "burnt-sienna", .73),
    "green": ("maple-leaf-shade", "sap-green", .72),
    "sun": ("maple-leaf-sun", "sap-green-pale", .83),
    "pale": ("maple-leaf-sun", "yellow-ochre-pale", .83),
    "gold": ("maple-leaf-sun", "yellow-ochre", .77),
    "cool": ("maple-leaf-shade", "shadow-blue", .75),
}


def scale50(p):
    p.branch("corky-stem", "stem", "wood", 1, (0, 0, 0, 0.31), (-0.02, 0.62, 0.03, 0.22), (0.04, 1.94, 0.01, 0.18))
    p.branch("fork-a", "stem-a", "twig", 2, (0.04, 1.8, 0.01, 0.17), (0.49, 3.3, 0.33, 0.14), (0.89, 4.99, 0.61, 0.09), (1.48, 6.79, 0.98, 0.045))
    p.branch("fork-b", "stem-b", "wood", 2, (0.04, 1.8, 0.01, 0.18), (-0.52, 3.1, 0.16, 0.14), (-1.07, 4.82, 0.31, 0.095), (-1.68, 6.53, 0.48, 0.05))
    p.branch("fork-c", "stem-c", "twig", 2, (0.04, 1.8, 0.01, 0.17), (0.1, 3.7, -0.23, 0.14), (0.17, 5.92, -0.46, 0.1), (0.2, 8.95, -0.59, 0.04))
    p.dab("lower-heart", "fol-core-low", "cool", 3, (0.06, 4.77, -0.11), (2.12, 2.06, 1.99))
    p.dab("upper-heart", "fol-core-high", "green", 3, (0.13, 6.69, -0.39), (2.22, 2.36, 2.12))
    p.dab("top", "fol-top", "gold", 4.9, (0.18, 8.93, -0.47), (1.36, 1.3, 1.32))
    p.branch("twig-low", "limb-low", "twig", 2, (0.03, 1.55, 0.01, 0.12), (-0.27, 2.26, 1.2, 0.074), (-0.56, 2.7, 2.39, 0.036))
    p.dab("leaf-low", "fol-limb-low", "green", 3.6, (-0.56, 3.15, 2.39), (1.48, 1.31, 1.32))
    p.dab("dapple-low", "fol-limb-low", "gold", 5.2, (-0.47, 3.82, 2.48), (0.71, 0.52, 0.62))
    p.branch("twig-a1", "limb-a1", "twig", 2, (0.49, 3.3, 0.33, 0.12), (1.72, 3.96, 0.5, 0.074), (2.95, 4.51, 0.67, 0.036))
    p.dab("leaf-a1", "fol-limb-a1", "sun", 3.7, (2.95, 4.96, 0.67), (1.28, 1.61, 1.51))
    p.branch("twig-a2", "limb-a2", "twig", 2, (0.9, 5, 0.61, 0.12), (1.08, 5.68, 1.5, 0.074), (1.26, 6.38, 2.39, 0.036))
    p.dab("leaf-a2", "fol-limb-a2", "pale", 3.8000000000000003, (1.26, 6.83, 2.39), (1.55, 1.55, 1.33))
    p.dab("dapple-a2", "fol-limb-a2", "gold", 5.2, (1.35, 7.62, 2.48), (0.74, 0.62, 0.63))
    p.branch("twig-b1", "limb-b1", "twig", 2, (-0.52, 3.1, 0.16, 0.12), (-1.62, 3.79, -0.37, 0.074), (-2.72, 4.34, -0.9, 0.036))
    p.dab("leaf-b1", "fol-limb-b1", "green", 3.9000000000000004, (-2.72, 4.79, -0.9), (1.24, 1.57, 1.46))
    p.branch("twig-b2", "limb-b2", "twig", 2, (-1.06, 4.8, 0.3, 0.12), (-1.52, 5.46, 1, 0.074), (-1.98, 6.12, 1.71, 0.036))
    p.dab("leaf-b2", "fol-limb-b2", "gold", 4, (-1.98, 6.57, 1.71), (1.59, 1.59, 1.45))
    p.branch("twig-c1", "limb-c1", "twig", 2, (0.1, 3.7, -0.23, 0.12), (-0.48, 4.4, -1.29, 0.074), (-1.05, 5.02, -2.36, 0.036))
    p.dab("leaf-c1", "fol-limb-c1", "cool", 4.1, (-1.05, 5.47, -2.36), (1.51, 1.55, 1.55))
    p.branch("twig-c2", "limb-c2", "twig", 2, (0.17, 5.9, -0.46, 0.12), (0.79, 6.45, -0.96, 0.074), (1.42, 7.08, -1.47, 0.036))
    p.dab("leaf-c2", "fol-limb-c2", "sun", 4.2, (1.42, 7.53, -1.47), (1.68, 1.64, 1.48))
    p.dab("dapple-c2", "fol-limb-c2", "gold", 5.2, (1.51, 8.37, -1.38), (0.81, 0.66, 0.7))
    p.branch("twig-c3", "limb-c3", "twig", 2, (0.19, 7.3, -0.54, 0.12), (-0.35, 7.59, -0.46, 0.074), (-0.9, 8.07, -0.38, 0.036))
    p.dab("leaf-c3", "fol-limb-c3", "pale", 4.3, (-0.9, 8.52, -0.38), (1.51, 1.26, 1.39))


def scale100(p):
    p.branch("corky-stem", "stem", "wood", 1, (0, 0, 0, 0.33), (-0.02, 0.62, 0.03, 0.22), (0.04, 1.94, 0.01, 0.18))
    p.branch("fork-a", "stem-a", "twig", 2, (0.04, 1.8, 0.01, 0.17), (0.49, 3.3, 0.33, 0.14), (0.89, 4.99, 0.61, 0.09), (1.48, 6.79, 0.98, 0.045))
    p.branch("fork-b", "stem-b", "wood", 2, (0.04, 1.8, 0.01, 0.18), (-0.52, 3.1, 0.16, 0.14), (-1.07, 4.82, 0.31, 0.095), (-1.68, 6.53, 0.48, 0.05))
    p.branch("fork-c", "stem-c", "twig", 2, (0.04, 1.8, 0.01, 0.17), (0.1, 3.7, -0.23, 0.14), (0.17, 5.92, -0.46, 0.1), (0.2, 8.95, -0.59, 0.04))
    p.dab("lower-heart", "fol-core-low", "cool", 3, (0.06, 4.77, -0.11), (2.19, 2.06, 2.05))
    p.dab("upper-heart", "fol-core-high", "green", 3, (0.13, 6.69, -0.39), (2.31, 2.36, 2.19))
    p.dab("top", "fol-top", "gold", 4.9, (0.18, 8.93, -0.47), (1.41, 1.3, 1.39))
    p.branch("twig-low", "limb-low", "twig", 2, (0.03, 1.55, 0.01, 0.13), (-0.26, 2.27, 1.18, 0.074), (-0.55, 2.72, 2.35, 0.036))
    p.dab("leaf-low", "fol-limb-low", "green", 3.6, (-0.55, 3.17, 2.35), (1.53, 1.35, 1.38))
    p.dab("dapple-low", "fol-limb-low", "gold", 5.2, (-0.46, 3.86, 2.44), (0.73, 0.54, 0.65))
    p.branch("twig-a1", "limb-a1", "twig", 2, (0.49, 3.3, 0.33, 0.13), (1.69, 3.97, 0.49, 0.074), (2.9, 4.53, 0.65, 0.036))
    p.dab("leaf-a1", "fol-limb-a1", "sun", 3.7, (2.9, 4.98, 0.65), (1.34, 1.66, 1.56))
    p.branch("twig-a2", "limb-a2", "twig", 2, (0.9, 5, 0.61, 0.13), (1.07, 5.68, 1.48, 0.074), (1.24, 6.39, 2.35, 0.036))
    p.dab("leaf-a2", "fol-limb-a2", "pale", 3.8000000000000003, (1.24, 6.84, 2.35), (1.6, 1.61, 1.39))
    p.dab("dapple-a2", "fol-limb-a2", "gold", 5.2, (1.33, 7.66, 2.44), (0.77, 0.64, 0.65))
    p.branch("twig-b1", "limb-b1", "twig", 2, (-0.52, 3.1, 0.16, 0.13), (-1.59, 3.8, -0.35, 0.074), (-2.67, 4.36, -0.87, 0.036))
    p.dab("leaf-b1", "fol-limb-b1", "green", 3.9000000000000004, (-2.67, 4.81, -0.87), (1.29, 1.62, 1.51))
    p.branch("twig-b2", "limb-b2", "twig", 2, (-1.06, 4.8, 0.3, 0.13), (-1.5, 5.46, 0.99, 0.074), (-1.95, 6.13, 1.68, 0.036))
    p.dab("leaf-b2", "fol-limb-b2", "gold", 4, (-1.95, 6.58, 1.68), (1.65, 1.65, 1.5))
    p.branch("twig-c1", "limb-c1", "twig", 2, (0.1, 3.7, -0.23, 0.13), (-0.46, 4.41, -1.27, 0.074), (-1.02, 5.03, -2.32, 0.036))
    p.dab("leaf-c1", "fol-limb-c1", "cool", 4.1, (-1.02, 5.48, -2.32), (1.56, 1.61, 1.6))
    p.branch("twig-c2", "limb-c2", "twig", 2, (0.17, 5.9, -0.46, 0.13), (0.78, 6.45, -0.95, 0.074), (1.39, 7.09, -1.44, 0.036))
    p.dab("leaf-c2", "fol-limb-c2", "sun", 4.2, (1.39, 7.54, -1.44), (1.74, 1.7, 1.53))
    p.dab("dapple-c2", "fol-limb-c2", "gold", 5.2, (1.48, 8.41, -1.35), (0.84, 0.68, 0.72))
    p.branch("twig-c3", "limb-c3", "twig", 2, (0.19, 7.3, -0.54, 0.13), (-0.34, 7.6, -0.46, 0.074), (-0.87, 8.08, -0.37, 0.036))
    p.dab("leaf-c3", "fol-limb-c3", "pale", 4.3, (-0.87, 8.53, -0.37), (1.56, 1.31, 1.44))


def scale200(p):
    p.branch("corky-stem", "stem", "wood", 1, (0, 0, 0, 0.36), (-0.02, 0.62, 0.03, 0.22), (0.04, 1.94, 0.01, 0.18))
    p.branch("fork-a", "stem-a", "twig", 2, (0.04, 1.8, 0.01, 0.17), (0.49, 3.3, 0.33, 0.14), (0.89, 4.99, 0.61, 0.09), (1.48, 6.79, 0.98, 0.045))
    p.branch("fork-b", "stem-b", "wood", 2, (0.04, 1.8, 0.01, 0.18), (-0.52, 3.1, 0.16, 0.14), (-1.07, 4.82, 0.31, 0.095), (-1.68, 6.53, 0.48, 0.05))
    p.branch("fork-c", "stem-c", "twig", 2, (0.04, 1.8, 0.01, 0.17), (0.1, 3.7, -0.23, 0.14), (0.17, 5.92, -0.46, 0.1), (0.2, 8.95, -0.59, 0.04))
    p.dab("lower-heart", "fol-core-low", "cool", 3, (0.06, 4.77, -0.11), (2.3, 2.06, 2.16))
    p.dab("upper-heart", "fol-core-high", "green", 3, (0.13, 6.69, -0.39), (2.42, 2.36, 2.3))
    p.dab("top", "fol-top", "gold", 4.9, (0.18, 8.93, -0.47), (1.49, 1.3, 1.48))
    p.branch("twig-low", "limb-low", "twig", 2, (0.03, 1.55, 0.01, 0.15), (-0.25, 2.28, 1.14, 0.074), (-0.53, 2.74, 2.28, 0.036))
    p.dab("leaf-low", "fol-limb-low", "green", 3.6, (-0.53, 3.19, 2.28), (1.61, 1.44, 1.45))
    p.branch("twig-a1", "limb-a1", "twig", 2, (0.49, 3.3, 0.33, 0.15), (1.65, 3.98, 0.47, 0.074), (2.82, 4.55, 0.62, 0.036))
    p.dab("leaf-a1", "fol-limb-a1", "sun", 3.7, (2.82, 5, 0.62), (1.42, 1.74, 1.64))
    p.branch("twig-a2", "limb-a2", "twig", 2, (0.9, 5, 0.61, 0.15), (1.05, 5.7, 1.44, 0.074), (1.2, 6.42, 2.28, 0.036))
    p.dab("leaf-a2", "fol-limb-a2", "pale", 3.8000000000000003, (1.2, 6.87, 2.28), (1.68, 1.67, 1.47))
    p.branch("twig-b1", "limb-b1", "twig", 2, (-0.52, 3.1, 0.16, 0.15), (-1.55, 3.81, -0.33, 0.074), (-2.59, 4.39, -0.83, 0.036))
    p.dab("leaf-b1", "fol-limb-b1", "green", 3.9000000000000004, (-2.59, 4.84, -0.83), (1.38, 1.71, 1.6))
    p.branch("twig-b2", "limb-b2", "twig", 2, (-1.06, 4.8, 0.3, 0.15), (-1.48, 5.48, 0.96, 0.074), (-1.9, 6.16, 1.63, 0.036))
    p.dab("leaf-b2", "fol-limb-b2", "gold", 4, (-1.9, 6.61, 1.63), (1.72, 1.74, 1.58))
    p.branch("twig-c1", "limb-c1", "twig", 2, (0.1, 3.7, -0.23, 0.15), (-0.44, 4.43, -1.24, 0.074), (-0.98, 5.07, -2.25, 0.036))
    p.dab("leaf-c1", "fol-limb-c1", "cool", 4.1, (-0.98, 5.52, -2.25), (1.64, 1.71, 1.68))
    p.branch("twig-c2", "limb-c2", "twig", 2, (0.17, 5.9, -0.46, 0.15), (0.76, 6.48, -0.93, 0.074), (1.35, 7.14, -1.4, 0.036))
    p.dab("leaf-c2", "fol-limb-c2", "sun", 4.2, (1.35, 7.59, -1.4), (1.81, 1.77, 1.61))
    p.branch("twig-c3", "limb-c3", "twig", 2, (0.19, 7.3, -0.54, 0.15), (-0.32, 7.61, -0.44, 0.074), (-0.83, 8.11, -0.34, 0.036))
    p.dab("leaf-c3", "fol-limb-c3", "pale", 4.3, (-0.83, 8.56, -0.34), (1.64, 1.37, 1.51))


def scale500(p):
    p.branch("corky-stem", "stem", "wood", 1, (0, 0, 0, 0.4), (-0.02, 0.62, 0.03, 0.22), (0.04, 1.94, 0.01, 0.18))
    p.branch("fork-a", "stem-a", "twig", 2, (0.04, 1.8, 0.01, 0.17), (0.49, 3.3, 0.33, 0.14), (0.89, 4.99, 0.61, 0.09), (1.48, 6.79, 0.98, 0.045))
    p.branch("fork-b", "stem-b", "wood", 2, (0.04, 1.8, 0.01, 0.18), (-0.52, 3.1, 0.16, 0.14), (-1.07, 4.82, 0.31, 0.095), (-1.68, 6.53, 0.48, 0.05))
    p.branch("fork-c", "stem-c", "twig", 2, (0.04, 1.8, 0.01, 0.17), (0.1, 3.7, -0.23, 0.14), (0.17, 5.92, -0.46, 0.1), (0.2, 8.95, -0.59, 0.04))
    p.dab("lower-heart", "fol-core-low", "cool", 3, (0.06, 4.77, -0.11), (2.43, 2.06, 2.3))
    p.dab("upper-heart", "fol-core-high", "green", 3, (0.13, 6.69, -0.39), (2.55, 2.36, 2.44))
    p.dab("top", "fol-top", "gold", 4.9, (0.18, 8.93, -0.47), (1.59, 1.3, 1.59))
    p.branch("twig-low", "limb-low", "twig", 2, (0.03, 1.55, 0.01, 0.16), (-0.23, 2.29, 1.1, 0.074), (-0.5, 2.78, 2.19, 0.036))
    p.dab("leaf-low", "fol-limb-low", "green", 3.6, (-0.5, 3.23, 2.19), (1.71, 1.55, 1.55))
    p.branch("twig-a1", "limb-a1", "twig", 2, (0.49, 3.3, 0.33, 0.16), (1.6, 4.01, 0.45, 0.074), (2.72, 4.6, 0.57, 0.036))
    p.dab("leaf-a1", "fol-limb-a1", "sun", 3.7, (2.72, 5.05, 0.57), (1.52, 1.84, 1.73))
    p.branch("twig-a2", "limb-a2", "twig", 2, (0.9, 5, 0.61, 0.16), (1.02, 5.71, 1.41, 0.074), (1.15, 6.45, 2.2, 0.036))
    p.dab("leaf-a2", "fol-limb-a2", "pale", 3.8000000000000003, (1.15, 6.9, 2.2), (1.78, 1.79, 1.55))
    p.branch("twig-b1", "limb-b1", "twig", 2, (-0.52, 3.1, 0.16, 0.16), (-1.51, 3.84, -0.3, 0.074), (-2.5, 4.44, -0.77, 0.036))
    p.dab("leaf-b1", "fol-limb-b1", "green", 3.9000000000000004, (-2.5, 4.89, -0.77), (1.47, 1.81, 1.69))
    p.branch("twig-b2", "limb-b2", "twig", 2, (-1.06, 4.8, 0.3, 0.16), (-1.44, 5.5, 0.92, 0.074), (-1.82, 6.2, 1.54, 0.036))
    p.dab("leaf-b2", "fol-limb-b2", "gold", 4, (-1.82, 6.65, 1.54), (1.83, 1.83, 1.69))
    p.branch("twig-c1", "limb-c1", "twig", 2, (0.1, 3.7, -0.23, 0.16), (-0.41, 4.45, -1.2, 0.074), (-0.92, 5.12, -2.16, 0.036))
    p.dab("leaf-c1", "fol-limb-c1", "cool", 4.1, (-0.92, 5.57, -2.16), (1.75, 1.81, 1.76))
    p.branch("twig-c2", "limb-c2", "twig", 2, (0.17, 5.9, -0.46, 0.16), (0.72, 6.49, -0.9, 0.074), (1.27, 7.18, -1.34, 0.036))
    p.dab("leaf-c2", "fol-limb-c2", "sun", 4.2, (1.27, 7.63, -1.34), (1.91, 1.86, 1.71))


draw("field-maple", "root-plate", PALETTE, [["A low three-way fork supports a compact maple crown speckled with ochre","Eine tiefe dreifache Gabel trägt eine kompakte ockergetupfte Ahornkrone"],["The lowest branch reaches forward from the short corky stem","Der niedrigste Ast greift vom kurzen korkigen Stamm nach vorn"]], [
    (50, scale50, [0,0,2.71,2.51,0.028], ["Ochre flecks break the forward sprays","Ockerflecken gliedern die vorderen Zweige"], ["Leaf teeth dissolve in the blunt-edged washes","Blattzähne gehen in stumpfkantigen Lasuren auf"]),
    (100, scale100, [0,0,2.64,2.45,0.028], ["A forward limb interrupts the three-part crown","Ein vorstehender Ast unterbricht die dreiteilige Krone"], ["Leaf teeth dissolve in the blunt-edged washes","Blattzähne gehen in stumpfkantigen Lasuren auf"]),
    (200, scale200, [0,0,2.55,2.38,0.028], ["The fork is nested under rounded autumn washes","Die Gabel liegt unter gerundeten Herbstlasuren"], ["Leaf teeth dissolve in the blunt-edged washes","Blattzähne gehen in stumpfkantigen Lasuren auf"]),
    (500, scale500, [0,0,2.46,2.3,0.028], ["A short cork stem supports blunt crown lobes","Ein kurzer Korkstamm trägt stumpfe Kronenlappen"], ["Leaf teeth dissolve in the blunt-edged washes","Blattzähne gehen in stumpfkantigen Lasuren auf"]),
])
