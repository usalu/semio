"""🌿 Fruit hangs beneath the low spreading limbs of a small orchard tree"""
from garden import draw

PALETTE = {
    "bark": ("crab-bark", "sepia", .67),
    "twig": ("crab-bark-young", "burnt-sienna", .73),
    "green": ("crab-leaf-shade", "sap-green", .72),
    "sun": ("crab-leaf-sun", "sap-green-pale", .83),
    "pale": ("crab-leaf-sun", "yellow-ochre-pale", .85),
    "cool": ("crab-leaf-shade", "shadow-blue", .75),
    "red": ("crab-fruit", "alizarin", .73),
    "amber": ("crab-fruit", "burnt-sienna", .77),
}


def scale50(p):
    p.branch("bent-bole", "trunk", "bark", 1, (-0.04, 0, 0, 0.225), (0.02, 0.55, -0.02, 0.16), (0.08, 1.35, -0.04, 0.135))
    p.branch("crooked-leader", "ld", "twig", 2, (0.07, 1.23, -0.04, 0.14), (-0.09, 2.7, 0.07, 0.115), (-0.39, 4.18, -0.05, 0.08), (-0.69, 5.97, -0.05, 0.039))
    p.dab("dome", "fol-core", "green", 3, (-0.19, 4.49, -0.02), (2.26, 1.46, 2.11))
    p.dab("summit", "fol-top", "sun", 4, (-0.6, 5.88, -0.08), (1.32, 1.08, 1.33))
    p.branch("scaffold-1", "sc-1a", "bark", 2, (0.07, 1.19, -0.035, 0.14), (1.219, 2.375, 0.593, 0.11), (2.04, 2.796, 0.932, 0.073), (2.65, 3.44, 1.21, 0.036))
    p.dab("orchard-1", "fol-1", "sun", 4.1, (2.65, 3.83, 1.21), (1.24, 1.16, 1.34))
    p.dab("crab-1-0", "spur-1", "red", 6, (2.756, 3.03, 1.246), (0.128, 0.14, 0.13))
    p.dab("crab-1-1", "spur-1", "amber", 6, (2.986, 2.867, 1.376), (0.128, 0.14, 0.13))
    p.dab("crab-1-2", "spur-1", "red", 6, (2.576, 2.705, 1.406), (0.128, 0.14, 0.13))
    p.branch("scaffold-2", "sc-2a", "twig", 2, (0.07, 1.23, -0.035, 0.14), (-0.212, 2.548, 1.235, 0.11), (-0.354, 3, 1.94, 0.073), (-0.46, 3.72, 2.52, 0.036))
    p.dab("orchard-2", "fol-2", "pale", 4.2, (-0.46, 4.11, 2.52), (1.48, 1.22, 1.23))
    p.dab("crab-2-0", "spur-2", "red", 6, (-0.478, 3.268, 2.596), (0.128, 0.14, 0.13))
    p.dab("crab-2-1", "spur-2", "amber", 6, (-0.248, 3.097, 2.726), (0.128, 0.14, 0.13))
    p.dab("crab-2-2", "spur-2", "red", 6, (-0.658, 2.927, 2.756), (0.128, 0.14, 0.13))
    p.branch("scaffold-3", "sc-3a", "bark", 2, (0.07, 1.28, -0.035, 0.14), (-1.081, 2.313, -0.412, 0.11), (-1.81, 2.723, -0.647, 0.073), (-2.35, 3.34, -0.84, 0.036))
    p.dab("orchard-3", "fol-3", "green", 4.3, (-2.35, 3.73, -0.84), (1.17, 1.17, 1.31))
    p.dab("crab-3-0", "spur-3", "red", 6, (-2.444, 2.923, -0.865), (0.128, 0.14, 0.13))
    p.dab("crab-3-1", "spur-3", "amber", 6, (-2.214, 2.759, -0.735), (0.128, 0.14, 0.13))
    p.dab("crab-3-2", "spur-3", "red", 6, (-2.624, 2.595, -0.705), (0.128, 0.14, 0.13))
    p.branch("scaffold-4", "sc-4a", "twig", 2, (0.07, 1.32, -0.035, 0.14), (0.097, 2.592, -1.205, 0.11), (0.162, 3.051, -1.894, 0.073), (0.21, 3.79, -2.46, 0.036))
    p.dab("orchard-4", "fol-4", "cool", 4.4, (0.21, 4.18, -2.46), (1.39, 1.25, 1.22))
    p.dab("crab-4-0", "spur-4", "red", 6, (0.218, 3.317, -2.534), (0.128, 0.14, 0.13))
    p.dab("crab-4-1", "spur-4", "amber", 6, (0.448, 3.143, -2.404), (0.128, 0.14, 0.13))
    p.dab("crab-4-2", "spur-4", "red", 6, (0.038, 2.967, -2.374), (0.128, 0.14, 0.13))


def scale100(p):
    p.branch("bent-bole", "trunk", "bark", 1, (-0.04, 0, 0, 0.24), (0.02, 0.55, -0.02, 0.16), (0.08, 1.35, -0.04, 0.135))
    p.branch("crooked-leader", "ld", "twig", 2, (0.07, 1.23, -0.04, 0.14), (-0.09, 2.7, 0.07, 0.115), (-0.39, 4.18, -0.05, 0.08), (-0.69, 5.97, -0.05, 0.039))
    p.dab("dome", "fol-core", "green", 3, (-0.19, 4.49, -0.02), (2.31, 1.51, 2.19))
    p.dab("summit", "fol-top", "sun", 4, (-0.6, 5.84, -0.08), (1.39, 1.12, 1.4))
    p.branch("scaffold-1", "sc-1a", "bark", 2, (0.07, 1.19, -0.035, 0.15), (1.201, 2.362, 0.583, 0.11), (2.01, 2.781, 0.916, 0.073), (2.61, 3.42, 1.19, 0.036))
    p.dab("orchard-1", "fol-1", "sun", 4.1, (2.61, 3.81, 1.19), (1.29, 1.21, 1.4))
    p.dab("crab-1-0", "spur-1", "red", 6, (2.714, 2.975, 1.226), (0.15, 0.165, 0.15))
    p.dab("crab-1-1", "spur-1", "amber", 6, (2.944, 2.806, 1.356), (0.15, 0.165, 0.15))
    p.branch("scaffold-2", "sc-2a", "twig", 2, (0.07, 1.23, -0.035, 0.15), (-0.207, 2.53, 1.215, 0.11), (-0.347, 2.978, 1.91, 0.073), (-0.45, 3.69, 2.48, 0.036))
    p.dab("orchard-2", "fol-2", "pale", 4.2, (-0.45, 4.08, 2.48), (1.53, 1.28, 1.27))
    p.dab("crab-2-0", "spur-2", "red", 6, (-0.468, 3.197, 2.554), (0.15, 0.165, 0.15))
    p.dab("crab-2-1", "spur-2", "amber", 6, (-0.238, 3.018, 2.684), (0.15, 0.165, 0.15))
    p.branch("scaffold-3", "sc-3a", "bark", 2, (0.07, 1.28, -0.035, 0.15), (-1.063, 2.306, -0.402, 0.11), (-1.779, 2.716, -0.631, 0.073), (-2.31, 3.33, -0.82, 0.036))
    p.dab("orchard-3", "fol-3", "green", 4.3, (-2.31, 3.72, -0.82), (1.21, 1.22, 1.37))
    p.dab("crab-3-0", "spur-3", "red", 6, (-2.402, 2.878, -0.845), (0.15, 0.165, 0.15))
    p.dab("crab-3-1", "spur-3", "amber", 6, (-2.172, 2.707, -0.715), (0.15, 0.165, 0.15))
    p.branch("scaffold-4", "sc-4a", "twig", 2, (0.07, 1.32, -0.035, 0.15), (0.092, 2.573, -1.186, 0.11), (0.154, 3.03, -1.863, 0.073), (0.2, 3.76, -2.42, 0.036))
    p.dab("orchard-4", "fol-4", "cool", 4.4, (0.2, 4.15, -2.42), (1.45, 1.3, 1.27))
    p.dab("crab-4-0", "spur-4", "red", 6, (0.208, 3.253, -2.493), (0.15, 0.165, 0.15))
    p.dab("crab-4-1", "spur-4", "amber", 6, (0.438, 3.071, -2.363), (0.15, 0.165, 0.15))


def scale200(p):
    p.branch("bent-bole", "trunk", "bark", 1, (-0.04, 0, 0, 0.27), (0.02, 0.55, -0.02, 0.16), (0.08, 1.35, -0.04, 0.135))
    p.branch("crooked-leader", "ld", "twig", 2, (0.07, 1.23, -0.04, 0.14), (-0.09, 2.7, 0.07, 0.115), (-0.39, 4.18, -0.05, 0.08), (-0.69, 5.97, -0.05, 0.039))
    p.dab("dome", "fol-core", "green", 3, (-0.19, 4.49, -0.02), (2.39, 1.57, 2.27))
    p.dab("summit", "fol-top", "sun", 4, (-0.6, 5.78, -0.08), (1.48, 1.17, 1.5))
    p.branch("scaffold-1", "sc-1a", "bark", 2, (0.07, 1.19, -0.035, 0.17), (1.173, 2.344, 0.573, 0.11), (1.963, 2.759, 0.901, 0.073), (2.55, 3.39, 1.17, 0.036))
    p.dab("orchard-1", "fol-1", "sun", 4.1, (2.55, 3.78, 1.17), (1.36, 1.29, 1.48))
    p.dab("crab-1-0", "spur-1", "red", 6, (2.652, 2.89, 1.205), (0.18, 0.196, 0.18))
    p.dab("crab-1-1", "spur-1", "amber", 6, (2.882, 2.709, 1.335), (0.18, 0.196, 0.18))
    p.branch("scaffold-2", "sc-2a", "twig", 2, (0.07, 1.23, -0.035, 0.17), (-0.198, 2.505, 1.186, 0.11), (-0.331, 2.949, 1.863, 0.073), (-0.43, 3.65, 2.42, 0.036))
    p.dab("orchard-2", "fol-2", "pale", 4.2, (-0.43, 4.04, 2.42), (1.6, 1.35, 1.34))
    p.dab("crab-2-0", "spur-2", "red", 6, (-0.447, 3.109, 2.493), (0.18, 0.196, 0.18))
    p.dab("crab-2-1", "spur-2", "amber", 6, (-0.217, 2.92, 2.623), (0.18, 0.196, 0.18))
    p.branch("scaffold-3", "sc-3a", "bark", 2, (0.07, 1.28, -0.035, 0.17), (-1.04, 2.288, -0.392, 0.11), (-1.74, 2.694, -0.616, 0.073), (-2.26, 3.3, -0.8, 0.036))
    p.dab("orchard-3", "fol-3", "green", 4.3, (-2.26, 3.69, -0.8), (1.27, 1.3, 1.45))
    p.dab("crab-3-0", "spur-3", "red", 6, (-2.35, 2.793, -0.824), (0.18, 0.196, 0.18))
    p.dab("crab-3-1", "spur-3", "amber", 6, (-2.12, 2.611, -0.694), (0.18, 0.196, 0.18))
    p.branch("scaffold-4", "sc-4a", "twig", 2, (0.07, 1.32, -0.035, 0.17), (0.083, 2.548, -1.151, 0.11), (0.139, 3, -1.81, 0.073), (0.18, 3.72, -2.35, 0.036))
    p.dab("orchard-4", "fol-4", "cool", 4.4, (0.18, 4.11, -2.35), (1.53, 1.38, 1.34))
    p.dab("crab-4-0", "spur-4", "red", 6, (0.187, 3.158, -2.421), (0.18, 0.196, 0.18))
    p.dab("crab-4-1", "spur-4", "amber", 6, (0.417, 2.965, -2.291), (0.18, 0.196, 0.18))


def scale500(p):
    p.branch("bent-bole", "trunk", "bark", 1, (-0.04, 0, 0, 0.29), (0.02, 0.55, -0.02, 0.16), (0.08, 1.35, -0.04, 0.135))
    p.branch("crooked-leader", "ld", "twig", 2, (0.07, 1.23, -0.04, 0.14), (-0.09, 2.7, 0.07, 0.115), (-0.39, 4.18, -0.05, 0.08), (-0.69, 5.97, -0.05, 0.039))
    p.dab("dome", "fol-core", "green", 3, (-0.19, 4.49, -0.02), (2.48, 1.66, 2.38))
    p.dab("summit", "fol-top", "sun", 4, (-0.6, 5.71, -0.08), (1.59, 1.26, 1.62))
    p.branch("scaffold-1", "sc-1a", "bark", 2, (0.07, 1.19, -0.035, 0.19), (1.164, 2.313, 0.549, 0.11), (1.948, 2.723, 0.862, 0.073), (2.53, 3.34, 1.12, 0.036))
    p.dab("orchard-1", "fol-1", "sun", 4.1, (2.53, 3.73, 1.12), (1.46, 1.39, 1.59))
    p.dab("crab-1-0", "spur-1", "red", 6, (2.631, 2.771, 1.154), (0.22, 0.24, 0.22))
    p.branch("scaffold-2", "sc-2a", "twig", 2, (0.07, 1.23, -0.035, 0.19), (-0.184, 2.474, 1.147, 0.11), (-0.308, 2.913, 1.802, 0.073), (-0.4, 3.6, 2.34, 0.036))
    p.dab("orchard-2", "fol-2", "pale", 4.2, (-0.4, 3.99, 2.34), (1.71, 1.44, 1.42))
    p.dab("crab-2-0", "spur-2", "red", 6, (-0.416, 2.996, 2.41), (0.22, 0.24, 0.22))
    p.branch("scaffold-3", "sc-3a", "bark", 2, (0.07, 1.28, -0.035, 0.19), (-1.021, 2.257, -0.377, 0.11), (-1.709, 2.657, -0.593, 0.073), (-2.22, 3.25, -0.77, 0.036))
    p.dab("orchard-3", "fol-3", "green", 4.3, (-2.22, 3.64, -0.77), (1.38, 1.39, 1.55))
    p.dab("crab-3-0", "spur-3", "red", 6, (-2.309, 2.681, -0.793), (0.22, 0.24, 0.22))
    p.branch("scaffold-4", "sc-4a", "twig", 2, (0.07, 1.32, -0.035, 0.19), (0.069, 2.523, -1.112, 0.11), (0.115, 2.971, -1.748, 0.073), (0.15, 3.68, -2.27, 0.036))
    p.dab("orchard-4", "fol-4", "cool", 4.4, (0.15, 4.07, -2.27), (1.65, 1.47, 1.41))
    p.dab("crab-4-0", "spur-4", "red", 6, (0.156, 3.056, -2.338), (0.22, 0.24, 0.22))


draw("crab-apple", "root-plate", PALETTE, [["Fruit hangs beneath the low spreading limbs of a small orchard tree","Früchte hängen unter den tiefen ausladenden Ästen eines kleinen Obstbaums"],["A short bent bole divides just above head height beneath a rounded dome","Ein kurzer gebogener Stamm teilt sich unter einer gerundeten Kuppel"]], [
    (50, scale50, [0,0,2.3,2.14,0.024], ["Small red fruits punctuate the branch tips","Kleine rote Früchte gliedern die Zweigspitzen"], ["Individual petioles recede under the crown","Einzelne Blattstiele treten unter der Krone zurück"]),
    (100, scale100, [0,0,2.24,2.08,0.024], ["Paired fruits hang at four outer spurs","Fruchtpaare hängen an vier äußeren Spornen"], ["Individual petioles recede under the crown","Einzelne Blattstiele treten unter der Krone zurück"]),
    (200, scale200, [0,0,2.17,2.02,0.024], ["Grouped fruits break the leafy hem","Fruchtgruppen unterbrechen den Laubsaum"], ["Individual petioles recede under the crown","Einzelne Blattstiele treten unter der Krone zurück"]),
    (500, scale500, [0,0,2.11,1.96,0.024], ["Four scarlet touches under a rounded crown","Vier scharlachrote Tupfen unter einer runden Krone"], ["Individual petioles recede under the crown","Einzelne Blattstiele treten unter der Krone zurück"]),
])
