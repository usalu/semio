"""🌿 A wide umbrella of needles shades the long plated stem"""
from garden import draw

PALETTE = {
    "bark": ("stone-pine-bark", "burnt-sienna", .86),
    "shadow": ("stone-pine-bark", "sepia", .78),
    "twig": ("stone-pine-bark-upper", "burnt-sienna", .73),
    "sun": ("stone-pine-needles-sun", "sap-green-pale", .8),
    "leaf": ("stone-pine-needles-shade", "sap-green", .83),
    "blue": ("stone-pine-needles-shade", "shadow-blue", .68),
}


def scale50(p):
    p.cloud("pillar", "trunk-1", "bark", 1, (-0.048, 0, 0, 0.61, 0.58), (0.022, 0.76, 0.01, 0.41, 0.38), (0.015, 5.51, 0, 0.353, 0.34), (0.005, 11.02, 0, 0.297, 0.28))
    p.cloud("fork", "trunk-2", "twig", 2, (0, 10.69, 0, 0.33, 0.31), (-0.12, 14.23, 0.005, 0.264, 0.251), (-0.068, 16.56, 0, 0.181, 0.17), (-0.1, 18.19, 0, 0.13, 0.119))
    p.dab("bark-flake-1", "trunk-1", "shadow", 3, (-0.11, 1.04, 0.36), (0.13, 0.43, 0.042))
    p.dab("bark-flake-2", "trunk-1", "shadow", 3, (0.09, 2.1, 0.35), (0.12, 0.43, 0.042))
    p.dab("bark-flake-3", "trunk-1", "shadow", 3, (-0.09, 3.41, 0.336), (0.114, 0.43, 0.042))
    p.dab("bark-flake-4", "trunk-1", "shadow", 3, (0.082, 5.39, 0.32), (0.11, 0.43, 0.042))
    p.dab("bark-flake-5", "trunk-1", "shadow", 3, (-0.1, 7.83, 0.292), (0.11, 0.43, 0.042))
    p.branch("radial-fork-w3", "limb-w3", "twig", 2, (-0.08, 13.37, 0, 0.266), (-1.3392, 13.75, 0.6608, 0.23), (-2.5668, 14.88, 1.5576, 0.17), (-3.72, 15.72, 2.36, 0.112))
    p.dab("umbrella-w3", "pl-w3", "leaf", 4, (-3.72, 16.53, 2.36), (3.43, 1.52, 2.72))
    p.branch("radial-fork-e3", "limb-e3", "twig", 2, (-0.08, 13.81, 0, 0.266), (1.3536, 14.19, -0.7308, 0.23), (2.5944, 15.17, -1.7226, 0.17), (3.76, 16.01, -2.61, 0.112))
    p.dab("umbrella-e3", "pl-e3", "blue", 4, (3.76, 16.82, -2.61), (3.54, 1.48, 2.69))
    p.dab("light-on-e3", "pl-e3", "sun", 5, (3.2, 17.53, -2.44), (1.947, 0.56, 1.6678))
    p.branch("radial-fork-w1", "limb-w1", "twig", 2, (-0.08, 14.64, 0, 0.266), (-1.2564, 15.02, -0.686, 0.23), (-2.4081, 16.39, -1.617, 0.17), (-3.49, 17.23, -2.45, 0.112))
    p.dab("umbrella-w1", "pl-w1", "sun", 4, (-3.49, 18.04, -2.45), (3.48, 1.36, 2.78))
    p.dab("light-on-w1", "pl-w1", "sun", 5, (-4.05, 18.75, -2.28), (1.914, 0.56, 1.7236))
    p.branch("radial-fork-e1", "limb-e1", "twig", 2, (-0.08, 15.19, 0, 0.266), (1.3104, 15.57, 0.7308, 0.23), (2.5116, 16.74, 1.7226, 0.17), (3.64, 17.58, 2.61, 0.112))
    p.dab("umbrella-e1", "pl-e1", "leaf", 4, (3.64, 18.39, 2.61), (3.53, 1.29, 2.7))
    p.branch("radial-fork-w2", "limb-w2", "twig", 2, (-0.08, 16.07, 0, 0.266), (-0.6588, 16.45, 0.6048, 0.23), (-1.2627, 17.37, 1.4256, 0.17), (-1.83, 18.21, 2.16, 0.112))
    p.dab("umbrella-w2", "pl-w2", "leaf", 4, (-1.83, 19.02, 2.16), (3.49, 1.17, 2.63))
    p.dab("light-on-w2", "pl-w2", "sun", 5, (-2.39, 19.73, 2.33), (1.9195, 0.56, 1.6306))
    p.branch("radial-fork-e2", "limb-e2", "twig", 2, (-0.08, 16.62, 0, 0.266), (0.666, 17, -0.658, 0.23), (1.2765, 17.47, -1.551, 0.17), (1.85, 18.31, -2.35, 0.112))
    p.dab("umbrella-e2", "pl-e2", "sun", 4, (1.85, 19.12, -2.35), (3.51, 1.14, 2.61))
    p.dab("summit", "pl-top", "sun", 5, (-0.09, 19.46, -0.08), (4.12, 1.01, 3.21))


def scale100(p):
    p.cloud("pillar", "trunk-1", "bark", 1, (-0.048, 0, 0, 0.64, 0.58), (0.022, 0.76, 0.01, 0.41, 0.38), (0.015, 5.51, 0, 0.353, 0.34), (0.005, 11.02, 0, 0.297, 0.28))
    p.cloud("fork", "trunk-2", "twig", 2, (0, 10.69, 0, 0.33, 0.31), (-0.12, 14.23, 0.005, 0.264, 0.251), (-0.068, 16.56, 0, 0.181, 0.17), (-0.1, 18.19, 0, 0.13, 0.119))
    p.dab("bark-flake-1", "trunk-1", "shadow", 3, (-0.11, 1.04, 0.36), (0.13, 0.43, 0.042))
    p.dab("bark-flake-2", "trunk-1", "shadow", 3, (0.09, 2.1, 0.35), (0.12, 0.43, 0.042))
    p.dab("bark-flake-3", "trunk-1", "shadow", 3, (-0.09, 3.41, 0.336), (0.114, 0.43, 0.042))
    p.dab("bark-flake-4", "trunk-1", "shadow", 3, (0.082, 5.39, 0.32), (0.11, 0.43, 0.042))
    p.dab("bark-flake-5", "trunk-1", "shadow", 3, (-0.1, 7.83, 0.292), (0.11, 0.43, 0.042))
    p.branch("radial-fork-w3", "limb-w3", "twig", 2, (-0.08, 13.37, 0, 0.266), (-1.3392, 13.75, 0.6608, 0.23), (-2.5668, 14.88, 1.5576, 0.17), (-3.72, 15.72, 2.36, 0.112))
    p.dab("umbrella-w3", "pl-w3", "leaf", 4, (-3.72, 16.53, 2.36), (3.475, 1.52, 2.72))
    p.branch("radial-fork-e3", "limb-e3", "twig", 2, (-0.08, 13.81, 0, 0.266), (1.3536, 14.19, -0.7308, 0.23), (2.5944, 15.17, -1.7226, 0.17), (3.76, 16.01, -2.61, 0.112))
    p.dab("umbrella-e3", "pl-e3", "blue", 4, (3.76, 16.82, -2.61), (3.585, 1.48, 2.69))
    p.dab("light-on-e3", "pl-e3", "sun", 5, (3.2, 17.53, -2.44), (1.947, 0.56, 1.6678))
    p.branch("radial-fork-w1", "limb-w1", "twig", 2, (-0.08, 14.64, 0, 0.266), (-1.2564, 15.02, -0.686, 0.23), (-2.4081, 16.39, -1.617, 0.17), (-3.49, 17.23, -2.45, 0.112))
    p.dab("umbrella-w1", "pl-w1", "sun", 4, (-3.49, 18.04, -2.45), (3.525, 1.36, 2.78))
    p.dab("light-on-w1", "pl-w1", "sun", 5, (-4.05, 18.75, -2.28), (1.914, 0.56, 1.7236))
    p.branch("radial-fork-e1", "limb-e1", "twig", 2, (-0.08, 15.19, 0, 0.266), (1.3104, 15.57, 0.7308, 0.23), (2.5116, 16.74, 1.7226, 0.17), (3.64, 17.58, 2.61, 0.112))
    p.dab("umbrella-e1", "pl-e1", "leaf", 4, (3.64, 18.39, 2.61), (3.575, 1.29, 2.7))
    p.branch("radial-fork-w2", "limb-w2", "twig", 2, (-0.08, 16.07, 0, 0.266), (-0.6588, 16.45, 0.6048, 0.23), (-1.2627, 17.37, 1.4256, 0.17), (-1.83, 18.21, 2.16, 0.112))
    p.dab("umbrella-w2", "pl-w2", "leaf", 4, (-1.83, 19.02, 2.16), (3.535, 1.17, 2.63))
    p.dab("light-on-w2", "pl-w2", "sun", 5, (-2.39, 19.73, 2.33), (1.9195, 0.56, 1.6306))
    p.branch("radial-fork-e2", "limb-e2", "twig", 2, (-0.08, 16.62, 0, 0.266), (0.666, 17, -0.658, 0.23), (1.2765, 17.47, -1.551, 0.17), (1.85, 18.31, -2.35, 0.112))
    p.dab("umbrella-e2", "pl-e2", "sun", 4, (1.85, 19.12, -2.35), (3.555, 1.14, 2.61))
    p.dab("summit", "pl-top", "sun", 5, (-0.09, 19.46, -0.08), (4.12, 1.01, 3.21))


def scale200(p):
    p.cloud("pillar", "trunk-1", "bark", 1, (-0.048, 0, 0, 0.68, 0.58), (0.022, 0.76, 0.01, 0.41, 0.38), (0.015, 5.51, 0, 0.353, 0.34), (0.005, 11.02, 0, 0.297, 0.28))
    p.cloud("fork", "trunk-2", "twig", 2, (0, 10.69, 0, 0.33, 0.31), (-0.12, 14.23, 0.005, 0.264, 0.251), (-0.068, 16.56, 0, 0.181, 0.17), (-0.1, 18.19, 0, 0.13, 0.119))
    p.dab("bark-flake-1", "trunk-1", "shadow", 3, (-0.11, 1.04, 0.36), (0.13, 0.43, 0.042))
    p.dab("bark-flake-3", "trunk-1", "shadow", 3, (-0.09, 3.41, 0.336), (0.114, 0.43, 0.042))
    p.dab("bark-flake-5", "trunk-1", "shadow", 3, (-0.1, 7.83, 0.292), (0.11, 0.43, 0.042))
    p.branch("radial-fork-w3", "limb-w3", "twig", 2, (-0.08, 13.37, 0, 0.266), (-1.3392, 13.75, 0.6608, 0.23), (-2.5668, 14.88, 1.5576, 0.17), (-3.72, 15.72, 2.36, 0.112))
    p.dab("umbrella-w3", "pl-w3", "leaf", 4, (-3.72, 16.53, 2.36), (3.527, 1.52, 2.72))
    p.branch("radial-fork-e3", "limb-e3", "twig", 2, (-0.08, 13.81, 0, 0.266), (1.3536, 14.19, -0.7308, 0.23), (2.5944, 15.17, -1.7226, 0.17), (3.76, 16.01, -2.61, 0.112))
    p.dab("umbrella-e3", "pl-e3", "blue", 4, (3.76, 16.82, -2.61), (3.637, 1.48, 2.69))
    p.dab("light-on-e3", "pl-e3", "sun", 5, (3.2, 17.53, -2.44), (1.947, 0.56, 1.6678))
    p.branch("radial-fork-w1", "limb-w1", "twig", 2, (-0.08, 14.64, 0, 0.266), (-1.2564, 15.02, -0.686, 0.23), (-2.4081, 16.39, -1.617, 0.17), (-3.49, 17.23, -2.45, 0.112))
    p.dab("umbrella-w1", "pl-w1", "sun", 4, (-3.49, 18.04, -2.45), (3.577, 1.36, 2.78))
    p.dab("light-on-w1", "pl-w1", "sun", 5, (-4.05, 18.75, -2.28), (1.914, 0.56, 1.7236))
    p.branch("radial-fork-e1", "limb-e1", "twig", 2, (-0.08, 15.19, 0, 0.266), (1.3104, 15.57, 0.7308, 0.23), (2.5116, 16.74, 1.7226, 0.17), (3.64, 17.58, 2.61, 0.112))
    p.dab("umbrella-e1", "pl-e1", "leaf", 4, (3.64, 18.39, 2.61), (3.627, 1.29, 2.7))
    p.branch("radial-fork-w2", "limb-w2", "twig", 2, (-0.08, 16.07, 0, 0.266), (-0.6588, 16.45, 0.6048, 0.23), (-1.2627, 17.37, 1.4256, 0.17), (-1.83, 18.21, 2.16, 0.112))
    p.dab("umbrella-w2", "pl-w2", "leaf", 4, (-1.83, 19.02, 2.16), (3.587, 1.17, 2.63))
    p.dab("light-on-w2", "pl-w2", "sun", 5, (-2.39, 19.73, 2.33), (1.9195, 0.56, 1.6306))
    p.branch("radial-fork-e2", "limb-e2", "twig", 2, (-0.08, 16.62, 0, 0.266), (0.666, 17, -0.658, 0.23), (1.2765, 17.47, -1.551, 0.17), (1.85, 18.31, -2.35, 0.112))
    p.dab("umbrella-e2", "pl-e2", "sun", 4, (1.85, 19.12, -2.35), (3.607, 1.14, 2.61))
    p.dab("summit", "pl-top", "sun", 5, (-0.09, 19.46, -0.08), (4.12, 1.01, 3.21))


def scale500(p):
    p.cloud("pillar", "trunk-1", "bark", 1, (-0.048, 0, 0, 0.73, 0.58), (0.022, 0.76, 0.01, 0.41, 0.38), (0.015, 5.51, 0, 0.353, 0.34), (0.005, 11.02, 0, 0.297, 0.28))
    p.cloud("fork", "trunk-2", "twig", 2, (0, 10.69, 0, 0.33, 0.31), (-0.12, 14.23, 0.005, 0.264, 0.251), (-0.068, 16.56, 0, 0.181, 0.17), (-0.1, 18.19, 0, 0.13, 0.119))
    p.dab("bark-flake-1", "trunk-1", "shadow", 3, (-0.11, 1.04, 0.36), (0.13, 0.43, 0.042))
    p.dab("bark-flake-3", "trunk-1", "shadow", 3, (-0.09, 3.41, 0.336), (0.114, 0.43, 0.042))
    p.dab("bark-flake-5", "trunk-1", "shadow", 3, (-0.1, 7.83, 0.292), (0.11, 0.43, 0.042))
    p.branch("radial-fork-w3", "limb-w3", "twig", 2, (-0.08, 13.37, 0, 0.266), (-1.3392, 13.75, 0.6608, 0.23), (-2.5668, 14.88, 1.5576, 0.17), (-3.72, 15.72, 2.36, 0.112))
    p.dab("umbrella-w3", "pl-w3", "leaf", 4, (-3.72, 16.53, 2.36), (3.58, 1.52, 2.72))
    p.branch("radial-fork-e3", "limb-e3", "twig", 2, (-0.08, 13.81, 0, 0.266), (1.3536, 14.19, -0.7308, 0.23), (2.5944, 15.17, -1.7226, 0.17), (3.76, 16.01, -2.61, 0.112))
    p.dab("umbrella-e3", "pl-e3", "blue", 4, (3.76, 16.82, -2.61), (3.69, 1.48, 2.69))
    p.branch("radial-fork-w1", "limb-w1", "twig", 2, (-0.08, 14.64, 0, 0.266), (-1.2564, 15.02, -0.686, 0.23), (-2.4081, 16.39, -1.617, 0.17), (-3.49, 17.23, -2.45, 0.112))
    p.dab("umbrella-w1", "pl-w1", "sun", 4, (-3.49, 18.04, -2.45), (3.63, 1.36, 2.78))
    p.branch("radial-fork-e1", "limb-e1", "twig", 2, (-0.08, 15.19, 0, 0.266), (1.3104, 15.57, 0.7308, 0.23), (2.5116, 16.74, 1.7226, 0.17), (3.64, 17.58, 2.61, 0.112))
    p.dab("umbrella-e1", "pl-e1", "leaf", 4, (3.64, 18.39, 2.61), (3.68, 1.29, 2.7))
    p.branch("radial-fork-w2", "limb-w2", "twig", 2, (-0.08, 16.07, 0, 0.266), (-0.6588, 16.45, 0.6048, 0.23), (-1.2627, 17.37, 1.4256, 0.17), (-1.83, 18.21, 2.16, 0.112))
    p.dab("umbrella-w2", "pl-w2", "leaf", 4, (-1.83, 19.02, 2.16), (3.64, 1.17, 2.63))
    p.branch("radial-fork-e2", "limb-e2", "twig", 2, (-0.08, 16.62, 0, 0.266), (0.666, 17, -0.658, 0.23), (1.2765, 17.47, -1.551, 0.17), (1.85, 18.31, -2.35, 0.112))
    p.dab("umbrella-e2", "pl-e2", "sun", 4, (1.85, 19.12, -2.35), (3.66, 1.14, 2.61))
    p.dab("summit", "pl-top", "sun", 5, (-0.09, 19.46, -0.08), (4.12, 1.01, 3.21))


draw("stone-pine", "root-plate", PALETTE, [["A wide umbrella of needles shades the long plated stem","Ein breiter Nadelschirm beschattet den langen schuppigen Stamm"],["The bare bole rises over half the height before the crown spreads","Der kahle Stamm steigt über die halbe Höhe bevor sich die Krone ausbreitet"]], [
    (50, scale50, [0,0,4.92,3.54,0.034], ["Red and brown bark plates climb the long bole","Rote und braune Borkenplatten ziehen den langen Stamm hinauf"], ["Small cones and individual needles dissolve into the plates","Kleine Zapfen und einzelne Nadeln gehen in den Schirmen auf"]),
    (100, scale100, [0,0,4.92,3.54,0.034], ["Stout limbs form the underside of the umbrella","Starke Äste bilden die Unterseite des Schirms"], ["Small cones and individual needles dissolve into the plates","Kleine Zapfen und einzelne Nadeln gehen in den Schirmen auf"]),
    (200, scale200, [0,0,4.92,3.54,0.034], ["A continuous line of merged sprays caps the branches","Ein durchgehendes Band aus Nadelbüscheln krönt die Äste"], ["Small cones and individual needles dissolve into the plates","Kleine Zapfen und einzelne Nadeln gehen in den Schirmen auf"]),
    (500, scale500, [0,0,4.92,3.54,0.034], ["The heavy umbrella balances on a single bole","Der schwere Schirm ruht auf einem einzigen Stamm"], ["Small cones and individual needles dissolve into the plates","Kleine Zapfen und einzelne Nadeln gehen in den Schirmen auf"]),
])
