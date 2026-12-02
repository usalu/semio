"""🌿 An old olive carries a low silver canopy over a twisting fork"""
from garden import draw

PALETTE = {
    "bark": ("olive-bark", "sepia", .79),
    "wood": ("olive-bark-young", "burnt-sienna", .73),
    "fissure": ("olive-bark", "sepia", .95),
    "sun": ("olive-leaf-sun", "sap-green-pale", .73),
    "olive": ("olive-leaf-shade", "sap-green", .72),
    "silver": ("olive-leaf-sun", "shadow-blue", .62),
    "gold": ("olive-leaf-sun", "yellow-ochre-pale", .7),
}


def scale50(p):
    p.cloud("hollow-trunk", "trunk", "bark", 1, (-0.05, 0, 0.03, 0.64, 0.59), (0.08, 0.23, -0.03, 0.51, 0.45), (-0.08, 0.69, 0.08, 0.36, 0.33), (0.08, 1.1, 0.04, 0.32, 0.29), (-0.02, 1.51, -0.04, 0.47, 0.38))
    p.cloud("bark-seam", "trunk", "fissure", 3, (-0.19, 0.04, 0.49, 0.09, 0.06), (-0.1, 0.39, 0.39, 0.05, 0.05), (-0.14, 0.84, 0.35, 0.08, 0.04), (0.03, 1.39, 0.31, 0.06, 0.03))
    p.cloud("west-fork", "sc-w1a", "wood", 2, (0.03, 1.27, 0, 0.36, 0.34), (-0.43, 1.81, -0.12, 0.32, 0.27), (-1.13, 2.24, -0.23, 0.25, 0.23), (-1.76, 2.86, -0.27, 0.18, 0.16))
    p.branch("west-crook", "sc-w1b", "wood", 3, (-1.69, 2.81, -0.27, 0.18), (-2.31, 2.88, -0.39, 0.14), (-3.27, 3.21, -0.51, 0.092), (-3.39, 3.62, -0.51, 0.055))
    p.cloud("east-fork", "sc-e1a", "wood", 2, (-0.03, 1.29, 0.02, 0.37, 0.31), (0.48, 1.84, 0.12, 0.33, 0.29), (1.24, 2.17, 0.23, 0.27, 0.25), (1.9, 2.91, 0.3, 0.18, 0.17))
    p.branch("east-crook", "sc-e1b", "wood", 3, (1.82, 2.83, 0.3, 0.19), (2.44, 2.99, 0.41, 0.16), (3.34, 3.2, 0.52, 0.11), (3.43, 3.56, 0.54, 0.06))
    p.cloud("rear-fork", "sc-e2a", "bark", 2, (-0.04, 1.42, 0.02, 0.29, 0.26), (0.21, 2.19, -0.32, 0.24, 0.21), (0.65, 3.41, -0.56, 0.2, 0.17), (1.26, 4.59, -0.98, 0.14, 0.12))
    p.cloud("near-fork", "sc-w2a", "bark", 2, (0, 1.4, 0.02, 0.29, 0.25), (-0.26, 2.21, 0.31, 0.25, 0.21), (-0.73, 3.23, 0.68, 0.21, 0.17), (-1.27, 4.24, 0.96, 0.13, 0.12))
    p.dab("west-tip", "fol-w1", "silver", 4, (-2.7, 3.84, -0.56), (1.17, 0.92, 1.69))
    p.dab("west-sage", "fol-w1", "sun", 4.3, (-2.03, 4.53, -0.94), (1.59, 1.14, 1.68))
    p.dab("east-tip", "fol-e1", "olive", 4, (2.61, 3.95, 0.58), (1.23, 0.99, 1.72))
    p.dab("east-sage", "fol-e1", "silver", 4.1, (2.04, 4.64, 1.05), (1.54, 1.18, 1.63))
    p.dab("near-bank", "fol-w2", "sun", 4.2, (-0.86, 4.82, 2.21), (1.77, 1.29, 1.83))
    p.dab("far-bank", "fol-e2", "olive", 4.2, (0.88, 5.08, -2.16), (1.76, 1.22, 1.91))
    p.dab("crown-heart", "fol-core-up", "olive", 4, (-0.1, 5.18, 0.06), (2.07, 1.3, 1.98))
    p.dab("crest", "fol-top", "sun", 4.6, (-0.35, 5.89, 0.26), (1.84, 1, 1.69))
    p.dab("crest-silver", "fol-top", "silver", 4.9, (0.27, 6.11, -0.37), (1.21, 0.64, 1.03))
    p.dab("side-fleck", "fol-e1", "gold", 5, (2.21, 4.91, 0.99), (0.73, 0.43, 0.58))
    p.dab("pool-fleck", "fol-w2", "silver", 5, (-1.09, 5.39, 2.24), (0.79, 0.49, 0.72))


def scale100(p):
    p.cloud("hollow-trunk", "trunk", "bark", 1, (-0.05, 0, 0.03, 0.66, 0.62), (0.08, 0.23, -0.03, 0.51, 0.45), (-0.08, 0.69, 0.08, 0.36, 0.33), (0.08, 1.1, 0.04, 0.32, 0.29), (-0.02, 1.51, -0.04, 0.47, 0.38))
    p.cloud("bark-seam", "trunk", "fissure", 3, (-0.19, 0.04, 0.49, 0.09, 0.06), (-0.1, 0.39, 0.39, 0.05, 0.05), (-0.14, 0.84, 0.35, 0.08, 0.04), (0.03, 1.39, 0.31, 0.06, 0.03))
    p.cloud("west-fork", "sc-w1a", "wood", 2, (0.03, 1.27, 0, 0.36, 0.34), (-0.43, 1.81, -0.12, 0.32, 0.27), (-1.13, 2.24, -0.23, 0.25, 0.23), (-1.76, 2.86, -0.27, 0.18, 0.16))
    p.branch("west-crook", "sc-w1b", "wood", 3, (-1.69, 2.81, -0.27, 0.18), (-2.31, 2.88, -0.39, 0.14), (-3.27, 3.21, -0.51, 0.092), (-3.39, 3.62, -0.51, 0.055))
    p.cloud("east-fork", "sc-e1a", "wood", 2, (-0.03, 1.29, 0.02, 0.37, 0.31), (0.48, 1.84, 0.12, 0.33, 0.29), (1.24, 2.17, 0.23, 0.27, 0.25), (1.9, 2.91, 0.3, 0.18, 0.17))
    p.branch("east-crook", "sc-e1b", "wood", 3, (1.82, 2.83, 0.3, 0.19), (2.44, 2.99, 0.41, 0.16), (3.34, 3.2, 0.52, 0.11), (3.43, 3.56, 0.54, 0.06))
    p.cloud("rear-fork", "sc-e2a", "bark", 2, (-0.04, 1.42, 0.02, 0.29, 0.26), (0.21, 2.19, -0.32, 0.24, 0.21), (0.65, 3.41, -0.56, 0.2, 0.17), (1.26, 4.59, -0.98, 0.14, 0.12))
    p.cloud("near-fork", "sc-w2a", "bark", 2, (0, 1.4, 0.02, 0.29, 0.25), (-0.26, 2.21, 0.31, 0.25, 0.21), (-0.73, 3.23, 0.68, 0.21, 0.17), (-1.27, 4.24, 0.96, 0.13, 0.12))
    p.dab("west-tip", "fol-w1", "silver", 4, (-2.7, 3.84, -0.56), (1.2, 0.92, 1.69))
    p.dab("west-sage", "fol-w1", "sun", 4.3, (-2.03, 4.53, -0.94), (1.59, 1.14, 1.68))
    p.dab("east-tip", "fol-e1", "olive", 4, (2.61, 3.95, 0.58), (1.26, 0.99, 1.72))
    p.dab("east-sage", "fol-e1", "silver", 4.1, (2.04, 4.64, 1.05), (1.54, 1.18, 1.63))
    p.dab("near-bank", "fol-w2", "sun", 4.2, (-0.86, 4.82, 2.21), (1.77, 1.29, 1.83))
    p.dab("far-bank", "fol-e2", "olive", 4.2, (0.88, 5.08, -2.16), (1.76, 1.22, 1.91))
    p.dab("crown-heart", "fol-core-up", "olive", 4, (-0.1, 5.18, 0.06), (2.07, 1.3, 1.98))
    p.dab("crest", "fol-top", "sun", 4.6, (-0.35, 5.89, 0.26), (1.84, 1, 1.69))
    p.dab("crest-silver", "fol-top", "silver", 4.9, (0.27, 6.11, -0.37), (1.21, 0.64, 1.03))
    p.dab("side-fleck", "fol-e1", "gold", 5, (2.21, 4.91, 0.99), (0.73, 0.43, 0.58))
    p.dab("pool-fleck", "fol-w2", "silver", 5, (-1.09, 5.39, 2.24), (0.79, 0.49, 0.72))


def scale200(p):
    p.cloud("hollow-trunk", "trunk", "bark", 1, (-0.05, 0, 0.03, 0.69, 0.65), (0.08, 0.23, -0.03, 0.51, 0.45), (-0.08, 0.69, 0.08, 0.36, 0.33), (0.08, 1.1, 0.04, 0.32, 0.29), (-0.02, 1.51, -0.04, 0.47, 0.38))
    p.cloud("bark-seam", "trunk", "fissure", 3, (-0.19, 0.04, 0.49, 0.09, 0.06), (-0.1, 0.39, 0.39, 0.05, 0.05), (-0.14, 0.84, 0.35, 0.08, 0.04), (0.03, 1.39, 0.31, 0.06, 0.03))
    p.cloud("west-fork", "sc-w1a", "wood", 2, (0.03, 1.27, 0, 0.36, 0.34), (-0.43, 1.81, -0.12, 0.32, 0.27), (-1.13, 2.24, -0.23, 0.25, 0.23), (-1.76, 2.86, -0.27, 0.18, 0.16))
    p.branch("west-crook", "sc-w1b", "wood", 3, (-1.69, 2.81, -0.27, 0.18), (-2.31, 2.88, -0.39, 0.14), (-3.27, 3.21, -0.51, 0.092), (-3.39, 3.62, -0.51, 0.055))
    p.cloud("east-fork", "sc-e1a", "wood", 2, (-0.03, 1.29, 0.02, 0.37, 0.31), (0.48, 1.84, 0.12, 0.33, 0.29), (1.24, 2.17, 0.23, 0.27, 0.25), (1.9, 2.91, 0.3, 0.18, 0.17))
    p.branch("east-crook", "sc-e1b", "wood", 3, (1.82, 2.83, 0.3, 0.19), (2.44, 2.99, 0.41, 0.16), (3.34, 3.2, 0.52, 0.11), (3.43, 3.56, 0.54, 0.06))
    p.cloud("rear-fork", "sc-e2a", "bark", 2, (-0.04, 1.42, 0.02, 0.29, 0.26), (0.21, 2.19, -0.32, 0.24, 0.21), (0.65, 3.41, -0.56, 0.2, 0.17), (1.26, 4.59, -0.98, 0.14, 0.12))
    p.cloud("near-fork", "sc-w2a", "bark", 2, (0, 1.4, 0.02, 0.29, 0.25), (-0.26, 2.21, 0.31, 0.25, 0.21), (-0.73, 3.23, 0.68, 0.21, 0.17), (-1.27, 4.24, 0.96, 0.13, 0.12))
    p.dab("west-tip", "fol-w1", "silver", 4, (-2.7, 3.84, -0.56), (1.23, 0.92, 1.69))
    p.dab("west-sage", "fol-w1", "sun", 4.3, (-2.03, 4.53, -0.94), (1.59, 1.14, 1.68))
    p.dab("east-tip", "fol-e1", "olive", 4, (2.61, 3.95, 0.58), (1.29, 0.99, 1.72))
    p.dab("east-sage", "fol-e1", "silver", 4.1, (2.04, 4.64, 1.05), (1.54, 1.18, 1.63))
    p.dab("near-bank", "fol-w2", "sun", 4.2, (-0.86, 4.82, 2.21), (1.77, 1.29, 1.83))
    p.dab("far-bank", "fol-e2", "olive", 4.2, (0.88, 5.08, -2.16), (1.76, 1.22, 1.91))
    p.dab("crown-heart", "fol-core-up", "olive", 4, (-0.1, 5.18, 0.06), (2.07, 1.3, 1.98))
    p.dab("crest", "fol-top", "sun", 4.6, (-0.35, 5.89, 0.26), (1.84, 1, 1.69))
    p.dab("crest-silver", "fol-top", "silver", 4.9, (0.27, 6.11, -0.37), (1.21, 0.64, 1.03))


def scale500(p):
    p.cloud("hollow-trunk", "trunk", "bark", 1, (-0.05, 0, 0.03, 0.72, 0.68), (0.08, 0.23, -0.03, 0.51, 0.45), (-0.08, 0.69, 0.08, 0.36, 0.33), (0.08, 1.1, 0.04, 0.32, 0.29), (-0.02, 1.51, -0.04, 0.47, 0.38))
    p.cloud("west-fork", "sc-w1a", "wood", 2, (0.03, 1.27, 0, 0.36, 0.34), (-0.43, 1.81, -0.12, 0.32, 0.27), (-1.13, 2.24, -0.23, 0.25, 0.23), (-1.76, 2.86, -0.27, 0.18, 0.16))
    p.branch("west-crook", "sc-w1b", "wood", 3, (-1.69, 2.81, -0.27, 0.18), (-2.31, 2.88, -0.39, 0.14), (-3.27, 3.21, -0.51, 0.092), (-3.39, 3.62, -0.51, 0.055))
    p.cloud("east-fork", "sc-e1a", "wood", 2, (-0.03, 1.29, 0.02, 0.37, 0.31), (0.48, 1.84, 0.12, 0.33, 0.29), (1.24, 2.17, 0.23, 0.27, 0.25), (1.9, 2.91, 0.3, 0.18, 0.17))
    p.branch("east-crook", "sc-e1b", "wood", 3, (1.82, 2.83, 0.3, 0.19), (2.44, 2.99, 0.41, 0.16), (3.34, 3.2, 0.52, 0.11), (3.43, 3.56, 0.54, 0.06))
    p.cloud("rear-fork", "sc-e2a", "bark", 2, (-0.04, 1.42, 0.02, 0.29, 0.26), (0.21, 2.19, -0.32, 0.24, 0.21), (0.65, 3.41, -0.56, 0.2, 0.17), (1.26, 4.59, -0.98, 0.14, 0.12))
    p.cloud("near-fork", "sc-w2a", "bark", 2, (0, 1.4, 0.02, 0.29, 0.25), (-0.26, 2.21, 0.31, 0.25, 0.21), (-0.73, 3.23, 0.68, 0.21, 0.17), (-1.27, 4.24, 0.96, 0.13, 0.12))
    p.dab("west-tip", "fol-w1", "silver", 4, (-2.7, 3.84, -0.56), (1.28, 0.92, 1.69))
    p.dab("west-sage", "fol-w1", "sun", 4.3, (-2.03, 4.53, -0.94), (1.59, 1.14, 1.68))
    p.dab("east-tip", "fol-e1", "olive", 4, (2.61, 3.95, 0.58), (1.34, 0.99, 1.72))
    p.dab("east-sage", "fol-e1", "silver", 4.1, (2.04, 4.64, 1.05), (1.54, 1.18, 1.63))
    p.dab("near-bank", "fol-w2", "sun", 4.2, (-0.86, 4.82, 2.21), (1.77, 1.29, 1.83))
    p.dab("far-bank", "fol-e2", "olive", 4.2, (0.88, 5.08, -2.16), (1.76, 1.22, 1.91))
    p.dab("crown-heart", "fol-core-up", "olive", 4, (-0.1, 5.18, 0.06), (2.07, 1.3, 1.98))
    p.dab("crest", "fol-top", "sun", 4.6, (-0.35, 5.89, 0.26), (1.84, 1, 1.69))


draw("olive-tree", "root-plate", PALETTE, [["An old olive carries a low silver canopy over a twisting fork","Ein alter Ölbaum trägt eine niedrige silbrige Krone über einer gedrehten Gabel"],["Heavy limbs spread wider than the tree is high","Die schweren Äste greifen weiter aus als der Baum hoch ist"]], [
    (50, scale50, [0,0,2.57,2.62,0.02], ["Silver flecks cross the leaf masses","Silberflecken überziehen die Laubflächen"], ["Olives and narrow leaves merge into washes","Oliven und schmale Blätter gehen in Lasuren auf"]),
    (100, scale100, [0,0,2.49,2.54,0.02], ["The crooked scaffolds carry the spreading lobes","Die krummen Leitäste tragen die ausladenden Lappen"], ["Olives and narrow leaves merge into washes","Oliven und schmale Blätter gehen in Lasuren auf"]),
    (200, scale200, [0,0,2.42,2.47,0.02], ["A fissure follows the heavy stem","Eine Furche folgt dem schweren Stamm"], ["Olives and narrow leaves merge into washes","Oliven und schmale Blätter gehen in Lasuren auf"]),
    (500, scale500, [0,0,2.34,2.4,0.02], ["The old trunk opens into a broad fork","Der alte Stamm öffnet sich zu einer breiten Gabel"], ["Olives and narrow leaves merge into washes","Oliven und schmale Blätter gehen in Lasuren auf"]),
])
