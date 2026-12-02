"""🌿 A domed lime shades young shoots around its stem foot"""
from garden import draw

PALETTE = {
    "wood": ("lime-bark", "sepia", .79),
    "twig": ("lime-bark-young", "burnt-sienna", .73),
    "leaf": ("lime-leaf-shade", "sap-green", .79),
    "sun": ("lime-leaf-sun", "sap-green-pale", .83),
    "honey": ("lime-leaf-sun", "yellow-ochre-pale", .81),
    "basal": ("lime-leaf-epicormic", "sap-green-pale", .82),
}


def scale50(p):
    p.cloud("bole", "trunk", "wood", 1, (0, 0, 0, 0.44, 0.43), (0.03, 0.47, 0, 0.32, 0.3), (0.03, 2.61, 0, 0.242, 0.234))
    p.cloud("leader", "ld1", "wood", 1, (0.02, 2.52, 0, 0.26, 0.24), (-0.04, 5.23, 0, 0.21, 0.19), (0.04, 10.64, 0, 0.126, 0.118), (0, 12.6, 0, 0.087, 0.081))
    p.branch("water-sprout-e", "epi-e", "twig", 2, (0, 0.28, 0, 0.046), (0.155, 0.71, -0.0425, 0.035), (0.31, 1.12, -0.085, 0.026))
    p.dab("basal-foliage-e", "fol-epi-e", "basal", 3, (0.31, 0.97, -0.085), (0.264, 0.47, 0.248))
    p.branch("water-sprout-w", "epi-w", "twig", 2, (0, 0.28, 0, 0.046), (-0.16, 0.71, 0.0445, 0.035), (-0.32, 1.12, 0.089, 0.026))
    p.dab("basal-foliage-w", "fol-epi-w", "basal", 3, (-0.32, 0.97, 0.089), (0.264, 0.47, 0.248))
    p.cloud("crown-dome", "ld3", "leaf", 3, (0, 3.7, 0, 1.24, 1.22), (0.05, 5.4, 0.02, 3.29, 3.26), (-0.02, 8.35, 0.04, 4.08, 4.02), (0.04, 11.02, -0.04, 3.64, 3.61), (0, 13.21, 0, 2.19, 2.03), (0, 14.25, 0, 0.54, 0.51))
    p.branch("low-limb-w1", "lw1a", "twig", 2, (0, 2.75, 0, 0.151), (-1.4795, 3.26, 0.1537, 0.123), (-2.69, 3.71, 0.29, 0.088))
    p.dab("leaf-bank-w1", "fol-w1", "sun", 4, (-2.69, 5.09, 0.29), (1.68, 1.62, 1.56))
    p.dab("dappling-w1", "fol-w1", "honey", 5, (-2.47, 5.9162, 0.65), (0.9, 0.63, 0.88))
    p.branch("low-limb-e1", "le1a", "twig", 2, (0, 3.05, 0, 0.151), (1.485, 3.56, -0.0424, 0.123), (2.7, 4.01, -0.08, 0.088))
    p.dab("leaf-bank-e1", "fol-e1", "leaf", 4, (2.7, 5.39, -0.08), (1.73, 1.68, 1.58))
    p.branch("low-limb-n1", "ln1a", "twig", 2, (0, 3.33, 0, 0.151), (0.3355, 3.84, 1.4098, 0.123), (0.61, 4.29, 2.66, 0.088))
    p.dab("leaf-bank-n1", "fol-n1", "sun", 4, (0.61, 5.67, 2.66), (1.74, 1.64, 1.76))
    p.branch("low-limb-s1", "ls1a", "twig", 2, (0, 3.55, 0, 0.151), (-0.121, 4.06, -1.4257, 0.123), (-0.22, 4.51, -2.69, 0.088))
    p.dab("leaf-bank-s1", "fol-s1", "leaf", 4, (-0.22, 5.89, -2.69), (1.67, 1.69, 1.72))
    p.branch("low-limb-a1", "la1a", "twig", 2, (0, 4.26, 0, 0.151), (1.441, 4.77, 0.7738, 0.123), (2.62, 5.22, 1.46, 0.088))
    p.dab("leaf-bank-a1", "fol-a1", "honey", 4, (2.62, 6.6, 1.46), (1.78, 1.79, 1.61))
    p.branch("low-limb-b1", "lb1a", "twig", 2, (0, 4.55, 0, 0.151), (-1.507, 5.06, -0.5989, 0.123), (-2.74, 5.51, -1.13, 0.088))
    p.dab("leaf-bank-b1", "fol-b1", "sun", 4, (-2.74, 6.89, -1.13), (1.71, 1.72, 1.69))
    p.dab("leaf-bank-w2", "fol-w2", "leaf", 4, (-1.94, 8.04, 1.98), (2.15, 2.07, 2.07))
    p.dab("leaf-bank-e2", "fol-e2", "sun", 4, (1.81, 8.64, -1.97), (2.14, 2.2, 2.18))
    p.dab("dappling-e2", "fol-e2", "honey", 5, (2.03, 9.762, -1.61), (0.9, 0.63, 0.88))
    p.dab("leaf-bank-w3", "fol-w3", "honey", 4, (-2.11, 10.43, -0.91), (2.07, 2.03, 2.09))
    p.dab("dappling-w3", "fol-w3", "honey", 5, (-1.89, 11.4653, -0.55), (0.9, 0.63, 0.88))
    p.dab("leaf-bank-e3", "fol-e3", "sun", 4, (2.04, 10.98, 1.11), (2.07, 2.12, 2.09))
    p.dab("leaf-bank-n3", "fol-n3", "leaf", 4, (-0.38, 11.94, 1.39), (2.15, 1.75, 2.02))
    p.dab("dappling-n3", "fol-n3", "honey", 5, (-0.16, 12.8325, 1.75), (0.9, 0.63, 0.88))
    p.dab("leaf-bank-s3", "fol-s3", "sun", 4, (0.51, 12.14, -1.41), (2.09, 1.71, 1.93))
    p.dab("round-summit", "fol-top", "sun", 5, (0, 13.17, 0), (1.99, 1.23, 1.96))


def scale100(p):
    p.cloud("bole", "trunk", "wood", 1, (0, 0, 0, 0.465, 0.43), (0.03, 0.47, 0, 0.32, 0.3), (0.03, 2.61, 0, 0.242, 0.234))
    p.cloud("leader", "ld1", "wood", 1, (0.02, 2.52, 0, 0.26, 0.24), (-0.04, 5.23, 0, 0.21, 0.19), (0.04, 10.64, 0, 0.126, 0.118), (0, 12.6, 0, 0.087, 0.081))
    p.branch("water-sprout-e", "epi-e", "twig", 2, (0, 0.28, 0, 0.046), (0.155, 0.71, -0.0425, 0.035), (0.31, 1.12, -0.085, 0.026))
    p.dab("basal-foliage-e", "fol-epi-e", "basal", 3, (0.31, 0.97, -0.085), (0.264, 0.47, 0.248))
    p.branch("water-sprout-w", "epi-w", "twig", 2, (0, 0.28, 0, 0.046), (-0.16, 0.71, 0.0445, 0.035), (-0.32, 1.12, 0.089, 0.026))
    p.dab("basal-foliage-w", "fol-epi-w", "basal", 3, (-0.32, 0.97, 0.089), (0.264, 0.47, 0.248))
    p.cloud("crown-dome", "ld3", "leaf", 3, (0, 3.7, 0, 1.24, 1.22), (0.05, 5.4, 0.02, 3.29, 3.26), (-0.02, 8.35, 0.04, 4.08, 4.02), (0.04, 11.02, -0.04, 3.64, 3.61), (0, 13.21, 0, 2.19, 2.03), (0, 14.25, 0, 0.54, 0.51))
    p.branch("low-limb-w1", "lw1a", "twig", 2, (0, 2.75, 0, 0.151), (-1.4795, 3.26, 0.1537, 0.123), (-2.69, 3.71, 0.29, 0.088))
    p.dab("leaf-bank-w1", "fol-w1", "sun", 4, (-2.69, 5.09, 0.29), (1.7, 1.62, 1.56))
    p.dab("dappling-w1", "fol-w1", "honey", 5, (-2.47, 5.9162, 0.65), (0.9, 0.63, 0.88))
    p.branch("low-limb-e1", "le1a", "twig", 2, (0, 3.05, 0, 0.151), (1.485, 3.56, -0.0424, 0.123), (2.7, 4.01, -0.08, 0.088))
    p.dab("leaf-bank-e1", "fol-e1", "leaf", 4, (2.7, 5.39, -0.08), (1.75, 1.68, 1.58))
    p.branch("low-limb-n1", "ln1a", "twig", 2, (0, 3.33, 0, 0.151), (0.3355, 3.84, 1.4098, 0.123), (0.61, 4.29, 2.66, 0.088))
    p.dab("leaf-bank-n1", "fol-n1", "sun", 4, (0.61, 5.67, 2.66), (1.76, 1.64, 1.76))
    p.branch("low-limb-s1", "ls1a", "twig", 2, (0, 3.55, 0, 0.151), (-0.121, 4.06, -1.4257, 0.123), (-0.22, 4.51, -2.69, 0.088))
    p.dab("leaf-bank-s1", "fol-s1", "leaf", 4, (-0.22, 5.89, -2.69), (1.69, 1.69, 1.72))
    p.branch("low-limb-a1", "la1a", "twig", 2, (0, 4.26, 0, 0.151), (1.441, 4.77, 0.7738, 0.123), (2.62, 5.22, 1.46, 0.088))
    p.dab("leaf-bank-a1", "fol-a1", "honey", 4, (2.62, 6.6, 1.46), (1.8, 1.79, 1.61))
    p.branch("low-limb-b1", "lb1a", "twig", 2, (0, 4.55, 0, 0.151), (-1.507, 5.06, -0.5989, 0.123), (-2.74, 5.51, -1.13, 0.088))
    p.dab("leaf-bank-b1", "fol-b1", "sun", 4, (-2.74, 6.89, -1.13), (1.73, 1.72, 1.69))
    p.dab("leaf-bank-w2", "fol-w2", "leaf", 4, (-1.94, 8.04, 1.98), (2.17, 2.07, 2.07))
    p.dab("leaf-bank-e2", "fol-e2", "sun", 4, (1.81, 8.64, -1.97), (2.16, 2.2, 2.18))
    p.dab("dappling-e2", "fol-e2", "honey", 5, (2.03, 9.762, -1.61), (0.9, 0.63, 0.88))
    p.dab("leaf-bank-w3", "fol-w3", "honey", 4, (-2.11, 10.43, -0.91), (2.09, 2.03, 2.09))
    p.dab("dappling-w3", "fol-w3", "honey", 5, (-1.89, 11.4653, -0.55), (0.9, 0.63, 0.88))
    p.dab("leaf-bank-e3", "fol-e3", "sun", 4, (2.04, 10.98, 1.11), (2.09, 2.12, 2.09))
    p.dab("leaf-bank-n3", "fol-n3", "leaf", 4, (-0.38, 11.94, 1.39), (2.17, 1.75, 2.02))
    p.dab("dappling-n3", "fol-n3", "honey", 5, (-0.16, 12.8325, 1.75), (0.9, 0.63, 0.88))
    p.dab("leaf-bank-s3", "fol-s3", "sun", 4, (0.51, 12.14, -1.41), (2.11, 1.71, 1.93))
    p.dab("round-summit", "fol-top", "sun", 5, (0, 13.17, 0), (1.99, 1.23, 1.96))


def scale200(p):
    p.cloud("bole", "trunk", "wood", 1, (0, 0, 0, 0.49, 0.43), (0.03, 0.47, 0, 0.32, 0.3), (0.03, 2.61, 0, 0.242, 0.234))
    p.cloud("leader", "ld1", "wood", 1, (0.02, 2.52, 0, 0.26, 0.24), (-0.04, 5.23, 0, 0.21, 0.19), (0.04, 10.64, 0, 0.126, 0.118), (0, 12.6, 0, 0.087, 0.081))
    p.branch("water-sprout-e", "epi-e", "twig", 2, (0, 0.28, 0, 0.046), (0.155, 0.71, -0.0425, 0.035), (0.31, 1.12, -0.085, 0.026))
    p.dab("basal-foliage-e", "fol-epi-e", "basal", 3, (0.31, 0.97, -0.085), (0.264, 0.47, 0.248))
    p.branch("water-sprout-w", "epi-w", "twig", 2, (0, 0.28, 0, 0.046), (-0.16, 0.71, 0.0445, 0.035), (-0.32, 1.12, 0.089, 0.026))
    p.dab("basal-foliage-w", "fol-epi-w", "basal", 3, (-0.32, 0.97, 0.089), (0.264, 0.47, 0.248))
    p.cloud("crown-dome", "ld3", "leaf", 3, (0, 3.7, 0, 1.24, 1.22), (0.05, 5.4, 0.02, 3.29, 3.26), (-0.02, 8.35, 0.04, 4.08, 4.02), (0.04, 11.02, -0.04, 3.64, 3.61), (0, 13.21, 0, 2.19, 2.03), (0, 14.25, 0, 0.54, 0.51))
    p.branch("low-limb-w1", "lw1a", "twig", 2, (0, 2.75, 0, 0.151), (-1.4795, 3.26, 0.1537, 0.123), (-2.69, 3.71, 0.29, 0.088))
    p.dab("leaf-bank-w1", "fol-w1", "sun", 4, (-2.69, 5.09, 0.29), (1.735, 1.62, 1.56))
    p.branch("low-limb-e1", "le1a", "twig", 2, (0, 3.05, 0, 0.151), (1.485, 3.56, -0.0424, 0.123), (2.7, 4.01, -0.08, 0.088))
    p.dab("leaf-bank-e1", "fol-e1", "leaf", 4, (2.7, 5.39, -0.08), (1.785, 1.68, 1.58))
    p.branch("low-limb-n1", "ln1a", "twig", 2, (0, 3.33, 0, 0.151), (0.3355, 3.84, 1.4098, 0.123), (0.61, 4.29, 2.66, 0.088))
    p.dab("leaf-bank-n1", "fol-n1", "sun", 4, (0.61, 5.67, 2.66), (1.795, 1.64, 1.76))
    p.branch("low-limb-s1", "ls1a", "twig", 2, (0, 3.55, 0, 0.151), (-0.121, 4.06, -1.4257, 0.123), (-0.22, 4.51, -2.69, 0.088))
    p.dab("leaf-bank-s1", "fol-s1", "leaf", 4, (-0.22, 5.89, -2.69), (1.725, 1.69, 1.72))
    p.branch("low-limb-a1", "la1a", "twig", 2, (0, 4.26, 0, 0.151), (1.441, 4.77, 0.7738, 0.123), (2.62, 5.22, 1.46, 0.088))
    p.dab("leaf-bank-a1", "fol-a1", "honey", 4, (2.62, 6.6, 1.46), (1.835, 1.79, 1.61))
    p.branch("low-limb-b1", "lb1a", "twig", 2, (0, 4.55, 0, 0.151), (-1.507, 5.06, -0.5989, 0.123), (-2.74, 5.51, -1.13, 0.088))
    p.dab("leaf-bank-b1", "fol-b1", "sun", 4, (-2.74, 6.89, -1.13), (1.765, 1.72, 1.69))
    p.dab("leaf-bank-w2", "fol-w2", "leaf", 4, (-1.94, 8.04, 1.98), (2.205, 2.07, 2.07))
    p.dab("leaf-bank-e2", "fol-e2", "sun", 4, (1.81, 8.64, -1.97), (2.195, 2.2, 2.18))
    p.dab("leaf-bank-w3", "fol-w3", "honey", 4, (-2.11, 10.43, -0.91), (2.125, 2.03, 2.09))
    p.dab("leaf-bank-e3", "fol-e3", "sun", 4, (2.04, 10.98, 1.11), (2.125, 2.12, 2.09))
    p.dab("leaf-bank-n3", "fol-n3", "leaf", 4, (-0.38, 11.94, 1.39), (2.205, 1.75, 2.02))
    p.dab("leaf-bank-s3", "fol-s3", "sun", 4, (0.51, 12.14, -1.41), (2.145, 1.71, 1.93))
    p.dab("round-summit", "fol-top", "sun", 5, (0, 13.17, 0), (1.99, 1.23, 1.96))


def scale500(p):
    p.cloud("bole", "trunk", "wood", 1, (0, 0, 0, 0.52, 0.43), (0.03, 0.47, 0, 0.32, 0.3), (0.03, 2.61, 0, 0.242, 0.234))
    p.cloud("leader", "ld1", "wood", 1, (0.02, 2.52, 0, 0.26, 0.24), (-0.04, 5.23, 0, 0.21, 0.19), (0.04, 10.64, 0, 0.126, 0.118), (0, 12.6, 0, 0.087, 0.081))
    p.branch("water-sprout-e", "epi-e", "twig", 2, (0, 0.28, 0, 0.046), (0.155, 0.71, -0.0425, 0.035), (0.31, 1.12, -0.085, 0.026))
    p.dab("basal-foliage-e", "fol-epi-e", "basal", 3, (0.31, 0.97, -0.085), (0.264, 0.47, 0.248))
    p.branch("water-sprout-w", "epi-w", "twig", 2, (0, 0.28, 0, 0.046), (-0.16, 0.71, 0.0445, 0.035), (-0.32, 1.12, 0.089, 0.026))
    p.dab("basal-foliage-w", "fol-epi-w", "basal", 3, (-0.32, 0.97, 0.089), (0.264, 0.47, 0.248))
    p.cloud("crown-dome", "ld3", "leaf", 3, (0, 3.7, 0, 1.24, 1.22), (0.05, 5.4, 0.02, 3.29, 3.26), (-0.02, 8.35, 0.04, 4.08, 4.02), (0.04, 11.02, -0.04, 3.64, 3.61), (0, 13.21, 0, 2.19, 2.03), (0, 14.25, 0, 0.54, 0.51))
    p.branch("low-limb-w1", "lw1a", "twig", 2, (0, 2.75, 0, 0.151), (-1.4795, 3.26, 0.1537, 0.123), (-2.69, 3.71, 0.29, 0.088))
    p.dab("leaf-bank-w1", "fol-w1", "sun", 4, (-2.69, 5.09, 0.29), (1.77, 1.62, 1.56))
    p.branch("low-limb-e1", "le1a", "twig", 2, (0, 3.05, 0, 0.151), (1.485, 3.56, -0.0424, 0.123), (2.7, 4.01, -0.08, 0.088))
    p.dab("leaf-bank-e1", "fol-e1", "leaf", 4, (2.7, 5.39, -0.08), (1.82, 1.68, 1.58))
    p.branch("low-limb-n1", "ln1a", "twig", 2, (0, 3.33, 0, 0.151), (0.3355, 3.84, 1.4098, 0.123), (0.61, 4.29, 2.66, 0.088))
    p.dab("leaf-bank-n1", "fol-n1", "sun", 4, (0.61, 5.67, 2.66), (1.83, 1.64, 1.76))
    p.branch("low-limb-s1", "ls1a", "twig", 2, (0, 3.55, 0, 0.151), (-0.121, 4.06, -1.4257, 0.123), (-0.22, 4.51, -2.69, 0.088))
    p.dab("leaf-bank-s1", "fol-s1", "leaf", 4, (-0.22, 5.89, -2.69), (1.76, 1.69, 1.72))
    p.branch("low-limb-a1", "la1a", "twig", 2, (0, 4.26, 0, 0.151), (1.441, 4.77, 0.7738, 0.123), (2.62, 5.22, 1.46, 0.088))
    p.dab("leaf-bank-a1", "fol-a1", "honey", 4, (2.62, 6.6, 1.46), (1.87, 1.79, 1.61))
    p.branch("low-limb-b1", "lb1a", "twig", 2, (0, 4.55, 0, 0.151), (-1.507, 5.06, -0.5989, 0.123), (-2.74, 5.51, -1.13, 0.088))
    p.dab("leaf-bank-b1", "fol-b1", "sun", 4, (-2.74, 6.89, -1.13), (1.8, 1.72, 1.69))
    p.dab("leaf-bank-w2", "fol-w2", "leaf", 4, (-1.94, 8.04, 1.98), (2.24, 2.07, 2.07))
    p.dab("leaf-bank-e2", "fol-e2", "sun", 4, (1.81, 8.64, -1.97), (2.23, 2.2, 2.18))
    p.dab("leaf-bank-w3", "fol-w3", "honey", 4, (-2.11, 10.43, -0.91), (2.16, 2.03, 2.09))
    p.dab("leaf-bank-e3", "fol-e3", "sun", 4, (2.04, 10.98, 1.11), (2.16, 2.12, 2.09))
    p.dab("leaf-bank-n3", "fol-n3", "leaf", 4, (-0.38, 11.94, 1.39), (2.24, 1.75, 2.02))
    p.dab("leaf-bank-s3", "fol-s3", "sun", 4, (0.51, 12.14, -1.41), (2.18, 1.71, 1.93))
    p.dab("round-summit", "fol-top", "sun", 5, (0, 13.17, 0), (1.99, 1.23, 1.96))


draw("small-leaved-lime", "root-plate", PALETTE, [["A domed lime shades young shoots around its stem foot","Eine kuppelige Linde beschattet junge Triebe am Stammfuß"],["The straight leader runs from a sprouting base to a rounded summit","Der gerade Leittrieb führt vom austreibenden Fuß zur gerundeten Spitze"]], [
    (50, scale50, [0,0,3.04,3.1,0.035], ["Honey-coloured light sits on the upper heart-leaf groups","Honigfarbenes Licht liegt auf den oberen Herzblattgruppen"], ["Leaf teeth and individual flowers dissolve in the summer foliage","Blattzähne und Einzelblüten gehen im Sommerlaub auf"]),
    (100, scale100, [0,0,3.04,3.1,0.035], ["Small shoots break the base of the straight trunk","Kleine Triebe gliedern den Fuß des geraden Stamms"], ["Leaf teeth and individual flowers dissolve in the summer foliage","Blattzähne und Einzelblüten gehen im Sommerlaub auf"]),
    (200, scale200, [0,0,3.04,3.1,0.035], ["A dense crown encloses the ascending limbs","Eine dichte Krone umschließt die aufsteigenden Äste"], ["Leaf teeth and individual flowers dissolve in the summer foliage","Blattzähne und Einzelblüten gehen im Sommerlaub auf"]),
    (500, scale500, [0,0,3.04,3.1,0.035], ["Basal foliage and vaulted crown frame the trunk","Stockausschlag und gewölbte Krone rahmen den Stamm"], ["Leaf teeth and individual flowers dissolve in the summer foliage","Blattzähne und Einzelblüten gehen im Sommerlaub auf"]),
])
