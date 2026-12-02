"""🌿 A narrow alder spire rises above low outward-reaching branches"""
from garden import draw

PALETTE = {
    "bark": ("alder-bark", "sepia", .68),
    "sun": ("alder-leaf-sun", "sap-green-pale", .78),
    "mid": ("alder-leaf-shade", "sap-green", .73),
    "shade": ("alder-leaf-shade", "shadow-blue", .68),
    "pale": ("alder-leaf-sun", "yellow-ochre-pale", .84),
}


def scale50(p):
    p.branch("foot", "root-plate", "bark", 1, (0, 0, 0, 0.33), (-0.03, 0.55, 0.02, 0.28), (0.02, 2.1, 0, 0.2))
    p.branch("bole", "stem-1", "bark", 1, (0, 0.4, 0, 0.28), (0.03, 4.2, -0.01, 0.22), (0.01, 7.8, 0, 0.14))
    p.branch("ne", "limb-1", "bark", 2, (0, 3.8, 0, 0.16), (1.5, 4.4, 0.53, 0.12), (2.61, 5.63, 1.12, 0.06))
    p.branch("nw", "limb-2", "bark", 2, (0, 4.4, 0, 0.17), (-1.65, 5.1, 0.66, 0.11), (-2.72, 6.53, 1.1, 0.06))
    p.branch("south-bough", "limb-3", "bark", 2, (0, 5.1, 0, 0.16), (0.39, 5.78, -1.7, 0.1), (0.75, 6.68, -2.83, 0.07))
    p.cloud("upright", "fol-core", "shade", 3, (0, 5.3, 0, 0.5, 0.5), (-0.46, 6.8, 0.2, 2.27, 2.1), (0.11, 9.3, 0.24, 2.81, 2.54), (-0.19, 12.9, -0.3, 2.72, 2.61), (0.25, 16.3, -0.13, 1.84, 1.67), (-0.24, 18.75, 0.12, 0.88, 0.8), (0, 19.7, 0, 0.1, 0.1))
    p.dab("east", "fol-1", "sun", 4, (2.31, 6.71, 1.01), (1.62, 1.85, 1.39))
    p.dab("west", "fol-5", "mid", 4, (-2.43, 9.05, -0.62), (1.5, 2.65, 1.54))
    p.dab("south", "fol-3", "mid", 4.1, (0.63, 7.85, -2.36), (1.5, 2.12, 1.34))
    p.dab("north", "fol-7", "sun", 4.3, (0.09, 11.43, 2.37), (1.67, 2.32, 1.33))
    p.dab("west-skirt", "fol-2", "sun", 4.6, (-2.43, 6.57, 1.02), (1.27, 1.67, 1.29))
    p.dab("crown-brow", "fol-9", "mid", 5, (2.04, 13.37, -0.31), (1.65, 2.61, 1.72))
    p.dab("north-eye", "fol-10", "sun", 5.2, (-0.85, 15.01, 1.46), (1.46, 2.42, 1.44))
    p.dab("tip", "fol-top", "sun", 5.5, (-0.24, 18.37, 0.09), (1.04, 1.6, 0.93))
    p.dab("low-glint", "fol-4", "pale", 6, (1.77, 8.62, 2.08), (0.95, 1.43, 1.03))
    p.dab("upper-glint", "fol-12", "pale", 6.1, (0.81, 17.57, 0.48), (0.71, 1.52, 0.79))


def scale100(p):
    p.branch("foot", "root-plate", "bark", 1, (0, 0, 0, 0.35), (-0.02, 0.57, 0.02, 0.29), (0, 2.3, 0, 0.22))
    p.branch("bole", "stem-1", "bark", 1, (0, 0.4, 0, 0.3), (0.02, 4.4, 0, 0.23), (0, 7.9, 0, 0.16))
    p.branch("ne", "limb-1", "bark", 2, (0, 3.8, 0, 0.17), (1.65, 4.5, 0.57, 0.12), (2.6, 5.65, 1.13, 0.07))
    p.branch("nw", "limb-2", "bark", 2, (0, 4.4, 0, 0.18), (-1.71, 5.16, 0.68, 0.12), (-2.7, 6.54, 1.1, 0.07))
    p.branch("south-bough", "limb-3", "bark", 2, (0, 5.1, 0, 0.18), (0.42, 5.81, -1.8, 0.12), (0.77, 6.72, -2.84, 0.08))
    p.cloud("upright", "fol-core", "shade", 3, (0, 5.25, 0, 0.54, 0.5), (-0.47, 6.85, 0.22, 2.31, 2.12), (0.12, 9.35, 0.2, 2.82, 2.59), (-0.21, 13, -0.28, 2.76, 2.63), (0.25, 16.45, -0.12, 1.8, 1.64), (-0.2, 18.8, 0.1, 0.85, 0.77), (0, 19.78, 0, 0.09, 0.1))
    p.dab("east", "fol-1", "sun", 4, (2.28, 6.72, 0.99), (1.67, 1.9, 1.45))
    p.dab("west", "fol-5", "mid", 4, (-2.39, 9.06, -0.6), (1.55, 2.69, 1.56))
    p.dab("south", "fol-3", "mid", 4.1, (0.61, 7.85, -2.32), (1.56, 2.18, 1.39))
    p.dab("north", "fol-7", "sun", 4.3, (0.08, 11.43, 2.33), (1.72, 2.38, 1.39))
    p.dab("west-skirt", "fol-2", "sun", 4.6, (-2.39, 6.61, 1.01), (1.33, 1.71, 1.35))
    p.dab("crown-brow", "fol-9", "mid", 5, (2.01, 13.46, -0.32), (1.71, 2.67, 1.77))
    p.dab("north-eye", "fol-10", "sun", 5.2, (-0.82, 15.03, 1.44), (1.53, 2.47, 1.49))
    p.dab("tip", "fol-top", "sun", 5.5, (-0.23, 18.33, 0.1), (1.07, 1.64, 1))
    p.dab("low-glint", "fol-4", "pale", 6, (1.73, 8.65, 2.06), (1.04, 1.47, 1.09))
    p.dab("upper-glint", "fol-12", "pale", 6.1, (0.79, 17.58, 0.46), (0.79, 1.54, 0.85))


def scale200(p):
    p.branch("foot", "root-plate", "bark", 1, (0, 0, 0, 0.38), (0, 0.72, 0.01, 0.3), (0, 2.4, 0, 0.24))
    p.branch("bole", "stem-1", "bark", 1, (0, 0.5, 0, 0.31), (0, 4.4, 0, 0.25), (0, 8, 0, 0.18))
    p.branch("ne", "limb-1", "bark", 2, (0, 3.75, 0, 0.2), (1.6, 4.45, 0.56, 0.14), (2.65, 5.7, 1.12, 0.08))
    p.branch("nw", "limb-2", "bark", 2, (0, 4.4, 0, 0.2), (-1.81, 5.24, 0.72, 0.14), (-2.68, 6.52, 1.12, 0.08))
    p.branch("south-bough", "limb-3", "bark", 2, (0, 5, 0, 0.19), (0.48, 5.91, -1.91, 0.13), (0.78, 6.76, -2.83, 0.09))
    p.cloud("upright", "fol-core", "shade", 3, (0, 5.12, 0, 0.52, 0.5), (-0.48, 7.1, 0.26, 2.42, 2.2), (0.07, 10, 0.21, 2.9, 2.68), (-0.21, 13.55, -0.23, 2.68, 2.65), (0.17, 16.8, -0.08, 1.81, 1.71), (-0.17, 18.85, 0.1, 0.83, 0.76), (0, 19.82, 0, 0.1, 0.1))
    p.dab("east", "fol-1", "sun", 4, (2.24, 6.7, 1.02), (1.72, 2.02, 1.5))
    p.dab("west", "fol-5", "mid", 4, (-2.32, 9.14, -0.61), (1.64, 2.75, 1.61))
    p.dab("south", "fol-3", "mid", 4.1, (0.58, 7.9, -2.24), (1.63, 2.25, 1.49))
    p.dab("north", "fol-7", "sun", 4.3, (0.07, 11.47, 2.26), (1.8, 2.45, 1.47))
    p.dab("west-skirt", "fol-2", "sun", 4.6, (-2.36, 6.64, 1.02), (1.42, 1.75, 1.39))
    p.dab("crown-brow", "fol-9", "mid", 5, (1.94, 13.52, -0.3), (1.78, 2.73, 1.85))
    p.dab("north-eye", "fol-10", "sun", 5.2, (-0.81, 15.1, 1.42), (1.61, 2.54, 1.55))
    p.dab("tip", "fol-top", "sun", 5.5, (-0.2, 18.27, 0.12), (1.13, 1.7, 1.07))
    p.dab("low-glint", "fol-4", "pale", 6, (1.71, 8.7, 2.02), (1.11, 1.53, 1.16))


def scale500(p):
    p.branch("foot", "root-plate", "bark", 1, (0, 0, 0, 0.42), (0, 1.1, 0, 0.32), (0, 3, 0, 0.25))
    p.branch("bole", "stem-1", "bark", 1, (0, 0.6, 0, 0.34), (0.02, 4.9, 0, 0.27), (0, 8.3, 0, 0.2))
    p.branch("ne", "limb-1", "bark", 2, (0, 3.7, 0, 0.22), (1.9, 4.65, 0.68, 0.15), (2.6, 5.68, 1.13, 0.09))
    p.branch("nw", "limb-2", "bark", 2, (0, 4.35, 0, 0.23), (-1.89, 5.31, 0.74, 0.15), (-2.7, 6.56, 1.12, 0.09))
    p.cloud("upright", "fol-core", "shade", 3, (0, 5, 0, 0.61, 0.58), (-0.46, 7.2, 0.22, 2.57, 2.3), (0.11, 10.3, 0.17, 3.02, 2.79), (-0.22, 13.65, -0.19, 2.82, 2.71), (0.2, 16.81, -0.08, 1.96, 1.75), (-0.11, 18.9, 0.05, 0.79, 0.73), (0, 19.95, 0, 0.08, 0.08))
    p.dab("east", "fol-1", "sun", 4, (2.16, 6.83, 0.99), (1.8, 2.14, 1.57))
    p.dab("west", "fol-5", "mid", 4, (-2.26, 9.18, -0.59), (1.72, 2.85, 1.69))
    p.dab("south", "fol-3", "mid", 4.1, (0.57, 7.98, -2.17), (1.71, 2.4, 1.57))
    p.dab("north", "fol-7", "sun", 4.3, (0.11, 11.5, 2.18), (1.91, 2.59, 1.55))
    p.dab("west-skirt", "fol-2", "sun", 4.6, (-2.28, 6.7, 1.04), (1.51, 1.88, 1.48))
    p.dab("crown-brow", "fol-9", "mid", 5, (1.85, 13.6, -0.27), (1.89, 2.84, 1.91))
    p.dab("north-eye", "fol-10", "sun", 5.2, (-0.78, 15.16, 1.4), (1.73, 2.62, 1.65))
    p.dab("tip", "fol-top", "sun", 5.5, (-0.18, 18.19, 0.1), (1.22, 1.8, 1.18))


draw("black-alder", "root-plate", PALETTE, [["A narrow alder spire rises above low outward-reaching branches","Eine schmale Erlenkrone erhebt sich über tief ansetzenden Ästen"],["Long oval crown with ragged shoulders on a short visible trunk","Langovale Krone mit unregelmäßigen Schultern über einem kurzen sichtbaren Stamm"]], [
    (50, scale50, [0,0,2.7,2.25,0.04], ["Low armature and overlapping leaf clusters","Niedriges Geäst und überlappende Laubgruppen"], ["Cones and minute serrations merge into the leaf wash","Zapfen und feine Zähne gehen in der Laublasur auf"]),
    (100, scale100, [0,0,2.65,2.2,0.04], ["Lateral clumps interrupt an upright central wash","Seitliche Gruppen unterbrechen eine aufrechte Mittellasur"], ["Cones and minute serrations merge into the leaf wash","Zapfen und feine Zähne gehen in der Laublasur auf"]),
    (200, scale200, [0,0,2.55,2.11,0.04], ["The eye follows alternating dark and pale shoulders","Dunkle und helle Schultern wechseln einander ab"], ["Cones and minute serrations merge into the leaf wash","Zapfen und feine Zähne gehen in der Laublasur auf"]),
    (500, scale500, [0,0,2.42,2.02,0.04], ["An abbreviated fork supports the spindle crown","Eine verkürzte Gabel trägt die spindelige Krone"], ["Cones and minute serrations merge into the leaf wash","Zapfen und feine Zähne gehen in der Laublasur auf"]),
])
