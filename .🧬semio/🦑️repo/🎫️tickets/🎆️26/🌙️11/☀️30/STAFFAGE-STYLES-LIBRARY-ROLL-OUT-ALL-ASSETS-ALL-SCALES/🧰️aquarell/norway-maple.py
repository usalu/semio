"""🌿 Large overlapping leaf washes form the broad ovoid of a Norway maple"""
from garden import draw

PALETTE = {
    "bark": ("maple-bark", "sepia", .67),
    "twig": ("maple-bark-young", "burnt-sienna", .73),
    "green": ("maple-leaf-shade", "sap-green", .72),
    "shade": ("maple-leaf-shade", "shadow-blue", .75),
    "sun": ("maple-leaf-sun", "sap-green-pale", .84),
    "bright": ("maple-leaf-sun", "yellow-ochre-pale", .85),
    "light": ("maple-leaf-sun", "sap-green", .78),
}


def scale50(p):
    p.cloud("bole", "stem", "bark", 1, (-0.03, 0, 0.01, 0.64, 0.6), (0.025, 0.69, 0.01, 0.46, 0.43), (0.03, 2.77, 0.005, 0.35, 0.33), (0.03, 4.32, 0, 0.298, 0.281))
    p.cloud("leader", "leader-1", "bark", 2, (0.03, 3.04, 0, 0.329, 0.312), (0.04, 6.42, -0.01, 0.26, 0.24), (0.01, 9.12, 0.02, 0.2, 0.18), (-0.02, 13.2, -0.02, 0.148, 0.135), (0.02, 17.72, 0.02, 0.069, 0.062))
    p.cloud("deep-oval", "fol-core-high", "shade", 3, (0, 4.74, 0.01, 1.37, 1.25), (0.21, 6.92, -0.13, 3.99, 3.77), (-0.16, 10.36, 0.27, 5.43, 5.07), (0.18, 14.04, -0.17, 4.85, 4.61), (-0.13, 17.29, 0.13, 3.32, 3.09), (0.12, 19.04, 0.04, 1.65, 1.52), (0.03, 19.77, 0, 0.39, 0.33))
    p.dab("apex", "fol-top", "sun", 5, (0.06, 18.42, 0.02), (2.45, 1.61, 2.31))
    p.dab("tip-west", "fol-limb-5b", "bright", 5, (-1.32, 17.78, -0.59), (1.87, 1.5, 1.71))
    p.dab("amber-east", "fol-limb-4c", "light", 4.7, (1.58, 15.95, -1.92), (2.83, 2.54, 2.61))
    p.dab("high-front", "fol-limb-4a", "green", 4.3, (0.73, 15.76, 2.34), (2.85, 2.57, 2.52))
    p.dab("high-west", "fol-limb-4b", "sun", 4.4, (-2.37, 16.09, -0.24), (2.82, 2.76, 2.57))
    p.branch("ascending-1a", "limb-1a", "twig", 2, (0.03, 3.45, 0, 0.24), (2.35, 5.4, 0.76, 0.17), (3.83, 6.29, 1.25, 0.115), (4.61, 6.81, 1.56, 0.069))
    p.dab("spread-1a", "fol-limb-1a", "sun", 3.9, (4.61, 7.27, 1.56), (2.85, 2.13, 2.7))
    p.dab("dapple-1a", "fol-limb-1a", "bright", 5.3, (4.88, 8.46, 1.83), (1.25, 0.79, 1.11))
    p.branch("ascending-1b", "limb-1b", "twig", 2, (0.03, 3.6, 0, 0.24), (-0.5, 5.37, 2.15, 0.17), (-0.82, 6.1, 3.5, 0.115), (-0.99, 6.62, 4.38, 0.069))
    p.dab("spread-1b", "fol-limb-1b", "green", 3.95, (-0.99, 7.08, 4.38), (2.71, 2.08, 2.7))
    p.branch("ascending-1c", "limb-1c", "twig", 2, (0.03, 3.5, 0, 0.24), (-2.26, 5.47, -0.77, 0.17), (-3.68, 6.38, -1.26, 0.115), (-4.43, 6.9, -1.58, 0.069))
    p.dab("spread-1c", "fol-limb-1c", "light", 4, (-4.43, 7.36, -1.58), (2.9, 2.21, 2.65))
    p.dab("dapple-1c", "fol-limb-1c", "bright", 5.3, (-4.16, 8.6, -1.31), (1.28, 0.82, 1.09))
    p.branch("ascending-1d", "limb-1d", "twig", 2, (0.03, 3.7, 0, 0.24), (0.53, 5.53, -2.1, 0.17), (0.86, 6.31, -3.42, 0.115), (1.04, 6.83, -4.28, 0.069))
    p.dab("spread-1d", "fol-limb-1d", "shade", 4.05, (1.04, 7.29, -4.28), (2.83, 2.08, 2.74))
    p.dab("spread-2a", "fol-limb-2a", "bright", 4.1, (1.98, 9.76, 4.06), (2.96, 2.66, 2.69))
    p.dab("spread-2b", "fol-limb-2b", "green", 4.15, (-3.76, 10.02, 2.29), (3.08, 2.63, 2.85))
    p.dab("dapple-2b", "fol-limb-2b", "bright", 5.3, (-3.49, 11.49, 2.56), (1.36, 0.97, 1.17))
    p.dab("spread-2c", "fol-limb-2c", "sun", 4.2, (-1.81, 10.04, -4.22), (2.81, 2.67, 2.64))
    p.dab("spread-2d", "fol-limb-2d", "green", 4.25, (3.81, 10.15, -2.16), (3.04, 2.72, 2.71))
    p.dab("spread-3a", "fol-limb-3a", "sun", 4.3, (3.57, 13.57, 0.48), (2.88, 2.53, 2.69))
    p.dab("dapple-3a", "fol-limb-3a", "bright", 5.3, (3.84, 14.99, 0.75), (1.27, 0.94, 1.1))
    p.dab("spread-3c", "fol-limb-3c", "light", 4.35, (-1.4, 13.73, -3.18), (2.69, 2.53, 2.61))


def scale100(p):
    p.cloud("bole", "stem", "bark", 1, (-0.03, 0, 0.01, 0.68, 0.64), (0.025, 0.69, 0.01, 0.46, 0.43), (0.03, 2.77, 0.005, 0.35, 0.33), (0.03, 4.32, 0, 0.298, 0.281))
    p.cloud("leader", "leader-1", "bark", 2, (0.03, 3.04, 0, 0.329, 0.312), (0.04, 6.42, -0.01, 0.26, 0.24), (0.01, 9.12, 0.02, 0.2, 0.18), (-0.02, 13.2, -0.02, 0.148, 0.135), (0.02, 17.72, 0.02, 0.069, 0.062))
    p.cloud("deep-oval", "fol-core-high", "shade", 3, (0, 4.74, 0.01, 1.37, 1.25), (0.21, 6.92, -0.13, 4.08, 3.86), (-0.16, 10.36, 0.27, 5.53, 5.19), (0.18, 14.04, -0.17, 4.85, 4.61), (-0.13, 17.29, 0.13, 3.32, 3.09), (0.12, 19.04, 0.04, 1.65, 1.52), (0.03, 19.77, 0, 0.39, 0.33))
    p.dab("apex", "fol-top", "sun", 5, (0.06, 18.42, 0.02), (2.54, 1.61, 2.4))
    p.dab("tip-west", "fol-limb-5b", "bright", 5, (-1.32, 17.78, -0.59), (1.94, 1.5, 1.79))
    p.dab("amber-east", "fol-limb-4c", "light", 4.7, (1.58, 15.95, -1.92), (2.92, 2.54, 2.71))
    p.dab("high-front", "fol-limb-4a", "green", 4.3, (0.73, 15.76, 2.34), (2.93, 2.57, 2.62))
    p.dab("high-west", "fol-limb-4b", "sun", 4.4, (-2.37, 16.09, -0.24), (2.9, 2.76, 2.65))
    p.branch("ascending-1a", "limb-1a", "twig", 2, (0.03, 3.45, 0, 0.27), (2.35, 5.4, 0.76, 0.17), (3.83, 6.29, 1.25, 0.115), (4.61, 6.81, 1.56, 0.069))
    p.dab("spread-1a", "fol-limb-1a", "sun", 3.9, (4.61, 7.27, 1.56), (2.87, 2.19, 2.72))
    p.dab("dapple-1a", "fol-limb-1a", "bright", 5.3, (4.88, 8.46, 1.83), (1.25, 0.79, 1.11))
    p.branch("ascending-1b", "limb-1b", "twig", 2, (0.03, 3.6, 0, 0.27), (-0.5, 5.37, 2.15, 0.17), (-0.82, 6.1, 3.5, 0.115), (-0.99, 6.62, 4.38, 0.069))
    p.dab("spread-1b", "fol-limb-1b", "green", 3.95, (-0.99, 7.08, 4.38), (2.73, 2.14, 2.72))
    p.branch("ascending-1c", "limb-1c", "twig", 2, (0.03, 3.5, 0, 0.27), (-2.26, 5.47, -0.77, 0.17), (-3.68, 6.38, -1.26, 0.115), (-4.43, 6.9, -1.58, 0.069))
    p.dab("spread-1c", "fol-limb-1c", "light", 4, (-4.43, 7.36, -1.58), (2.92, 2.27, 2.67))
    p.dab("dapple-1c", "fol-limb-1c", "bright", 5.3, (-4.16, 8.6, -1.31), (1.28, 0.82, 1.09))
    p.branch("ascending-1d", "limb-1d", "twig", 2, (0.03, 3.7, 0, 0.27), (0.53, 5.53, -2.1, 0.17), (0.86, 6.31, -3.42, 0.115), (1.04, 6.83, -4.28, 0.069))
    p.dab("spread-1d", "fol-limb-1d", "shade", 4.05, (1.04, 7.29, -4.28), (2.85, 2.14, 2.76))
    p.dab("spread-2a", "fol-limb-2a", "bright", 4.1, (1.98, 9.76, 4.06), (2.98, 2.72, 2.71))
    p.dab("spread-2b", "fol-limb-2b", "green", 4.15, (-3.76, 10.02, 2.29), (3.1, 2.69, 2.87))
    p.dab("dapple-2b", "fol-limb-2b", "bright", 5.3, (-3.49, 11.49, 2.56), (1.36, 0.97, 1.17))
    p.dab("spread-2c", "fol-limb-2c", "sun", 4.2, (-1.81, 10.04, -4.22), (2.83, 2.73, 2.66))
    p.dab("spread-2d", "fol-limb-2d", "green", 4.25, (3.81, 10.15, -2.16), (3.06, 2.78, 2.73))
    p.dab("spread-3a", "fol-limb-3a", "sun", 4.3, (3.57, 13.57, 0.48), (2.9, 2.59, 2.71))
    p.dab("dapple-3a", "fol-limb-3a", "bright", 5.3, (3.84, 14.99, 0.75), (1.27, 0.94, 1.1))
    p.dab("spread-3c", "fol-limb-3c", "light", 4.35, (-1.4, 13.73, -3.18), (2.71, 2.59, 2.63))


def scale200(p):
    p.cloud("bole", "stem", "bark", 1, (-0.03, 0, 0.01, 0.72, 0.69), (0.025, 0.69, 0.01, 0.46, 0.43), (0.03, 2.77, 0.005, 0.35, 0.33), (0.03, 4.32, 0, 0.298, 0.281))
    p.cloud("leader", "leader-1", "bark", 2, (0.03, 3.04, 0, 0.329, 0.312), (0.04, 6.42, -0.01, 0.26, 0.24), (0.01, 9.12, 0.02, 0.2, 0.18), (-0.02, 13.2, -0.02, 0.148, 0.135), (0.02, 17.72, 0.02, 0.069, 0.062))
    p.cloud("deep-oval", "fol-core-high", "shade", 3, (0, 4.74, 0.01, 1.37, 1.25), (0.21, 6.92, -0.13, 4.18, 3.96), (-0.16, 10.36, 0.27, 5.65, 5.31), (0.18, 14.04, -0.17, 4.85, 4.61), (-0.13, 17.29, 0.13, 3.32, 3.09), (0.12, 19.04, 0.04, 1.65, 1.52), (0.03, 19.77, 0, 0.39, 0.33))
    p.dab("apex", "fol-top", "sun", 5, (0.06, 18.42, 0.02), (2.65, 1.61, 2.52))
    p.dab("tip-west", "fol-limb-5b", "bright", 5, (-1.32, 17.78, -0.59), (2.05, 1.5, 1.88))
    p.dab("amber-east", "fol-limb-4c", "light", 4.7, (1.58, 15.95, -1.92), (3.03, 2.54, 2.82))
    p.dab("high-front", "fol-limb-4a", "green", 4.3, (0.73, 15.76, 2.34), (3.04, 2.57, 2.73))
    p.dab("high-west", "fol-limb-4b", "sun", 4.4, (-2.37, 16.09, -0.24), (3.02, 2.76, 2.77))
    p.branch("ascending-1a", "limb-1a", "twig", 2, (0.03, 3.45, 0, 0.3), (2.35, 5.4, 0.76, 0.17), (3.83, 6.29, 1.25, 0.115), (4.61, 6.81, 1.56, 0.069))
    p.dab("spread-1a", "fol-limb-1a", "sun", 3.9, (4.61, 7.27, 1.56), (2.89, 2.24, 2.74))
    p.branch("ascending-1b", "limb-1b", "twig", 2, (0.03, 3.6, 0, 0.3), (-0.5, 5.37, 2.15, 0.17), (-0.82, 6.1, 3.5, 0.115), (-0.99, 6.62, 4.38, 0.069))
    p.dab("spread-1b", "fol-limb-1b", "green", 3.95, (-0.99, 7.08, 4.38), (2.75, 2.19, 2.74))
    p.branch("ascending-1c", "limb-1c", "twig", 2, (0.03, 3.5, 0, 0.3), (-2.26, 5.47, -0.77, 0.17), (-3.68, 6.38, -1.26, 0.115), (-4.43, 6.9, -1.58, 0.069))
    p.dab("spread-1c", "fol-limb-1c", "light", 4, (-4.43, 7.36, -1.58), (2.94, 2.32, 2.69))
    p.branch("ascending-1d", "limb-1d", "twig", 2, (0.03, 3.7, 0, 0.3), (0.53, 5.53, -2.1, 0.17), (0.86, 6.31, -3.42, 0.115), (1.04, 6.83, -4.28, 0.069))
    p.dab("spread-1d", "fol-limb-1d", "shade", 4.05, (1.04, 7.29, -4.28), (2.87, 2.19, 2.78))
    p.dab("spread-2a", "fol-limb-2a", "bright", 4.1, (1.98, 9.76, 4.06), (3, 2.77, 2.73))
    p.dab("spread-2b", "fol-limb-2b", "green", 4.15, (-3.76, 10.02, 2.29), (3.12, 2.74, 2.89))
    p.dab("spread-2c", "fol-limb-2c", "sun", 4.2, (-1.81, 10.04, -4.22), (2.85, 2.78, 2.68))
    p.dab("spread-2d", "fol-limb-2d", "green", 4.25, (3.81, 10.15, -2.16), (3.08, 2.83, 2.75))
    p.dab("spread-3a", "fol-limb-3a", "sun", 4.3, (3.57, 13.57, 0.48), (2.92, 2.64, 2.73))
    p.dab("spread-3c", "fol-limb-3c", "light", 4.35, (-1.4, 13.73, -3.18), (2.73, 2.64, 2.65))


def scale500(p):
    p.cloud("bole", "stem", "bark", 1, (-0.03, 0, 0.01, 0.79, 0.75), (0.025, 0.69, 0.01, 0.46, 0.43), (0.03, 2.77, 0.005, 0.35, 0.33), (0.03, 4.32, 0, 0.298, 0.281))
    p.cloud("leader", "leader-1", "bark", 2, (0.03, 3.04, 0, 0.329, 0.312), (0.04, 6.42, -0.01, 0.26, 0.24), (0.01, 9.12, 0.02, 0.2, 0.18), (-0.02, 13.2, -0.02, 0.148, 0.135), (0.02, 17.72, 0.02, 0.069, 0.062))
    p.cloud("deep-oval", "fol-core-high", "shade", 3, (0, 4.74, 0.01, 1.37, 1.25), (0.21, 6.92, -0.13, 4.31, 4.1), (-0.16, 10.36, 0.27, 5.8, 5.45), (0.18, 14.04, -0.17, 4.85, 4.61), (-0.13, 17.29, 0.13, 3.32, 3.09), (0.12, 19.04, 0.04, 1.65, 1.52), (0.03, 19.77, 0, 0.39, 0.33))
    p.dab("apex", "fol-top", "sun", 5, (0.06, 18.42, 0.02), (2.79, 1.61, 2.66))
    p.dab("tip-west", "fol-limb-5b", "bright", 5, (-1.32, 17.78, -0.59), (2.17, 1.5, 2))
    p.dab("amber-east", "fol-limb-4c", "light", 4.7, (1.58, 15.95, -1.92), (3.16, 2.54, 2.96))
    p.dab("high-front", "fol-limb-4a", "green", 4.3, (0.73, 15.76, 2.34), (3.17, 2.57, 2.86))
    p.dab("high-west", "fol-limb-4b", "sun", 4.4, (-2.37, 16.09, -0.24), (3.16, 2.76, 2.91))
    p.branch("ascending-1a", "limb-1a", "twig", 2, (0.03, 3.45, 0, 0.34), (2.35, 5.4, 0.76, 0.17), (3.83, 6.29, 1.25, 0.115), (4.61, 6.81, 1.56, 0.069))
    p.dab("spread-1a", "fol-limb-1a", "sun", 3.9, (4.61, 7.27, 1.56), (2.9, 2.3, 2.75))
    p.branch("ascending-1b", "limb-1b", "twig", 2, (0.03, 3.6, 0, 0.34), (-0.5, 5.37, 2.15, 0.17), (-0.82, 6.1, 3.5, 0.115), (-0.99, 6.62, 4.38, 0.069))
    p.dab("spread-1b", "fol-limb-1b", "green", 3.95, (-0.99, 7.08, 4.38), (2.76, 2.25, 2.75))
    p.branch("ascending-1c", "limb-1c", "twig", 2, (0.03, 3.5, 0, 0.34), (-2.26, 5.47, -0.77, 0.17), (-3.68, 6.38, -1.26, 0.115), (-4.43, 6.9, -1.58, 0.069))
    p.dab("spread-1c", "fol-limb-1c", "light", 4, (-4.43, 7.36, -1.58), (2.95, 2.38, 2.7))
    p.branch("ascending-1d", "limb-1d", "twig", 2, (0.03, 3.7, 0, 0.34), (0.53, 5.53, -2.1, 0.17), (0.86, 6.31, -3.42, 0.115), (1.04, 6.83, -4.28, 0.069))
    p.dab("spread-1d", "fol-limb-1d", "shade", 4.05, (1.04, 7.29, -4.28), (2.88, 2.25, 2.79))
    p.dab("spread-2a", "fol-limb-2a", "bright", 4.1, (1.98, 9.76, 4.06), (3.01, 2.83, 2.74))
    p.dab("spread-2b", "fol-limb-2b", "green", 4.15, (-3.76, 10.02, 2.29), (3.13, 2.8, 2.9))
    p.dab("spread-2c", "fol-limb-2c", "sun", 4.2, (-1.81, 10.04, -4.22), (2.86, 2.84, 2.69))
    p.dab("spread-2d", "fol-limb-2d", "green", 4.25, (3.81, 10.15, -2.16), (3.09, 2.89, 2.76))
    p.dab("spread-3a", "fol-limb-3a", "sun", 4.3, (3.57, 13.57, 0.48), (2.93, 2.7, 2.74))
    p.dab("spread-3c", "fol-limb-3c", "light", 4.35, (-1.4, 13.73, -3.18), (2.74, 2.7, 2.66))


draw("norway-maple", "root-plate", PALETTE, [["Large overlapping leaf washes form the broad ovoid of a Norway maple","Große überlappende Laublasuren bilden das breite Oval eines Spitzahorns"],["A straight leader rises through low lateral lobes into a vaulted top","Ein gerader Leittrieb steigt durch tiefe Seitenlappen zur gewölbten Spitze"]], [
    (50, scale50, [0,0,5.04,4.83,0.046], ["Sun flecks trace the broad upper shoulders","Lichtflecken zeichnen die breiten oberen Schultern"], ["Leaf teeth merge in the broad maple washes","Blattzähne gehen in breiten Ahornlasuren auf"]),
    (100, scale100, [0,0,4.93,4.73,0.046], ["Overlapping lobes carry an uninterrupted oval","Überlappende Lappen bilden ein durchgehendes Oval"], ["Leaf teeth merge in the broad maple washes","Blattzähne gehen in breiten Ahornlasuren auf"]),
    (200, scale200, [0,0,4.81,4.6,0.046], ["The continuous leader rises behind the outer leaf pools","Der durchgehende Leittrieb steigt hinter den äußeren Laubflächen auf"], ["Leaf teeth merge in the broad maple washes","Blattzähne gehen in breiten Ahornlasuren auf"]),
    (500, scale500, [0,0,4.68,4.48,0.046], ["A broad oval crown encloses the branches","Eine breite ovale Krone umschließt die Äste"], ["Leaf teeth merge in the broad maple washes","Blattzähne gehen in breiten Ahornlasuren auf"]),
])
