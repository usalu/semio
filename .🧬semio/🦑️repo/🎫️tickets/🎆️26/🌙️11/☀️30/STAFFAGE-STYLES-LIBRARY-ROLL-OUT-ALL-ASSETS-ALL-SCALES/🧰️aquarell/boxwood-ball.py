"""🌿 A clipped evergreen sphere hovers just above a disk of bark mulch"""
from garden import draw

PALETTE = {
    "leaf": ("box-leaf", "sap-green", .72),
    "lime": ("box-leaf", "sap-green-pale", .84),
    "deep": ("box-leaf", "shadow-blue", .71),
    "soil": ("bark-mulch", "burnt-sienna", .6),
    "wood": ("box-bark", "sepia", .67),
}


def scale50(p):
    p.dab("mulch", "root-plate", "soil", 1, (0, 0.013, 0), (0.31, 0.016, 0.28))
    p.branch("stalk", "stem", "wood", 2, (0, 0, 0, 0.035), (0, 0.19, 0, 0.026))
    p.cloud("clipped", "crown", "leaf", 3, (0, 0.083, 0, 0.12, 0.12), (-0.012, 0.145, 0.007, 0.25, 0.24), (-0.009, 0.275, 0.006, 0.36, 0.35), (0, 0.43, 0, 0.397, 0.394), (0.005, 0.58, 0.004, 0.362, 0.35), (0.002, 0.708, 0, 0.249, 0.246), (0.004, 0.773, 0.003, 0.13, 0.127), (0, 0.797, 0, 0.027, 0.026))
    p.dab("damp-edge", "crown", "deep", 3.2, (-0.106, 0.338, -0.074), (0.272, 0.191, 0.275))
    p.dab("sunwash", "crown", "lime", 4, (0.07, 0.597, 0.059), (0.244, 0.18, 0.237))
    p.dab("broken-light", "crown", "lime", 4.1, (-0.16, 0.642, 0.127), (0.071, 0.052, 0.064))


def scale100(p):
    p.dab("mulch", "root-plate", "soil", 1, (0, 0.014, 0), (0.3, 0.017, 0.28))
    p.branch("stalk", "stem", "wood", 2, (0, 0, 0, 0.04), (0, 0.19, 0, 0.028))
    p.cloud("clipped", "crown", "leaf", 3, (0, 0.081, 0, 0.12, 0.12), (-0.009, 0.15, 0.005, 0.26, 0.25), (-0.006, 0.28, 0.005, 0.363, 0.353), (0, 0.435, 0, 0.393, 0.392), (0.003, 0.59, 0, 0.354, 0.348), (0.004, 0.72, 0.002, 0.232, 0.226), (0, 0.787, 0, 0.039, 0.037))
    p.dab("damp-edge", "crown", "deep", 3.2, (-0.099, 0.335, -0.068), (0.276, 0.193, 0.279))
    p.dab("sunwash", "crown", "lime", 4, (0.066, 0.59, 0.056), (0.251, 0.182, 0.241))


def scale200(p):
    p.dab("mulch", "root-plate", "soil", 1, (0, 0.016, 0), (0.3, 0.018, 0.27))
    p.branch("stalk", "stem", "wood", 2, (0, 0, 0, 0.046), (0, 0.19, 0, 0.032))
    p.cloud("clipped", "crown", "leaf", 3, (0, 0.079, 0, 0.126, 0.121), (-0.01, 0.162, 0.006, 0.275, 0.265), (-0.006, 0.294, 0.004, 0.369, 0.365), (0, 0.44, 0, 0.398, 0.397), (0.003, 0.603, 0.002, 0.351, 0.344), (0.003, 0.731, 0, 0.21, 0.205), (0, 0.797, 0, 0.043, 0.041))
    p.dab("damp-edge", "crown", "deep", 3.2, (-0.09, 0.338, -0.06), (0.282, 0.198, 0.28))
    p.dab("sunwash", "crown", "lime", 4, (0.065, 0.581, 0.05), (0.256, 0.19, 0.249))


def scale500(p):
    p.dab("mulch", "root-plate", "soil", 1, (0, 0.018, 0), (0.29, 0.02, 0.27))
    p.branch("stalk", "stem", "wood", 2, (0, 0, 0, 0.05), (0, 0.2, 0, 0.036))
    p.cloud("clipped", "crown", "leaf", 3, (0, 0.078, 0, 0.13, 0.129), (-0.007, 0.173, 0, 0.283, 0.277), (-0.003, 0.316, 0.003, 0.38, 0.376), (0, 0.451, 0, 0.396, 0.398), (0, 0.611, 0, 0.35, 0.343), (0, 0.738, 0, 0.2, 0.199), (0, 0.797, 0, 0.046, 0.045))
    p.dab("sunwash", "crown", "lime", 4, (0.06, 0.573, 0.048), (0.261, 0.194, 0.252))


draw("boxwood-ball", "root-plate", PALETTE, [["A clipped evergreen sphere hovers just above a disk of bark mulch","Eine geschnittene immergrüne Kugel steht knapp über einer Rindenmulchscheibe"],["The round crown conceals a single short stem","Die runde Krone verdeckt einen kurzen Stamm"]], [
    (50, scale50, [0,0,0.37,0.31,0.004], ["Clipped edge and a wet pigment bloom","Geschnittene Kante und ein feuchter Farbfleck"], ["Individual oval leaves merge in the sheared surface","Einzelne ovale Blätter gehen in der Schnittfläche auf"]),
    (100, scale100, [0,0,0.35,0.3,0.004], ["One sunlit patch on the sheared ball","Ein Lichtfleck auf der geschorenen Kugel"], ["Individual oval leaves merge in the sheared surface","Einzelne ovale Blätter gehen in der Schnittfläche auf"]),
    (200, scale200, [0,0,0.34,0.29,0.004], ["Two overlapping round washes","Zwei überlappende runde Lasuren"], ["Individual oval leaves merge in the sheared surface","Einzelne ovale Blätter gehen in der Schnittfläche auf"]),
    (500, scale500, [0,0,0.32,0.28,0.004], ["A rounded green dot over mulch","Ein runder grüner Punkt über Mulch"], ["Individual oval leaves merge in the sheared surface","Einzelne ovale Blätter gehen in der Schnittfläche auf"]),
])
