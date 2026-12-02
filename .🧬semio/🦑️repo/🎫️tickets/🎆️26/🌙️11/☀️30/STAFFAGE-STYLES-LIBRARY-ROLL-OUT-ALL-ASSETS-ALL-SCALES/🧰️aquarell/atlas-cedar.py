"""🌿 Blue-green shelves of needles rise in irregular tiers on a warm central bole."""
from garden import draw

PALETTE = {
    "bark": ("cedar-bark", "burnt-sienna", .61),
    "tawny": ("cedar-bark-upper", "burnt-sienna-pale", .76),
    "sage": ("cedar-needles-sun", "sap-green-pale", .83),
    "blue": ("cedar-needles-shade", "shadow-blue", .78),
    "deep": ("cedar-needles-shade", "sap-green", .66),
    "light": ("cedar-needles-sun", "yellow-ochre-pale", .86),
}


def scale50(p):
    p.branch("bole", "trunk-1", "bark", 1, (0, 0, 0, 0.62), (-0.08, 2, 0.02, 0.46), (0.05, 5.2, 0.03, 0.35), (0, 7.3, 0, 0.27))
    p.branch("mast", "trunk-2", "bark", 1.1, (0, 6.9, 0, 0.29), (0.05, 12.7, -0.05, 0.24), (-0.07, 18.3, 0.04, 0.16))
    p.branch("leader", "leader", "tawny", 1.2, (-0.05, 18, 0, 0.17), (0.12, 21.1, 0.07, 0.11), (0.04, 24.98, 0, 0.025))
    p.branch("west", "limb-w1", "bark", 2, (0, 5.2, 0, 0.24), (-2.7, 5.9, 0.5, 0.18), (-5.8, 7.3, 1.2, 0.08))
    p.branch("east", "limb-e1", "bark", 2, (0, 5.8, 0, 0.23), (2.4, 6.3, -0.6, 0.17), (5.4, 8, -1.6, 0.08))
    p.branch("shelf-s", "limb-s1", "bark", 2, (0, 7.2, 0, 0.21), (0.5, 7.9, -2.5, 0.15), (0.8, 9.3, -4.7, 0.07))
    p.branch("shelf-n", "limb-n1", "bark", 2, (0, 8, 0, 0.21), (-0.7, 8.8, 2.4, 0.14), (-1.4, 10.3, 4.5, 0.07))
    p.branch("west-high", "limb-w2", "bark", 2, (0, 10.4, 0, 0.19), (-2.1, 11.1, -0.7, 0.13), (-4.5, 12.8, -1.4, 0.065))
    p.branch("east-high", "limb-e2", "bark", 2, (0, 11.2, 0, 0.19), (2.4, 12.2, 0.7, 0.13), (4.7, 14, 1.6, 0.06))
    p.branch("upper-s2", "limb-s2", "bark", 2, (0, 13.7, 0, 0.16), (0.79, 15.0, -1.68, 0.1), (1.3, 16.3, -3, 0.06))
    p.branch("upper-n2", "limb-n2", "bark", 2, (0, 15, 0, 0.16), (-1.28, 16.35, 1.4, 0.1), (-2.1, 17.7, 2.5, 0.06))
    p.branch("upper-w3", "limb-w3", "bark", 2, (0, 17.2, 0, 0.16), (-1.65, 18.45, 0.31, 0.1), (-2.7, 19.7, 0.55, 0.06))
    p.branch("upper-e3", "limb-e3", "bark", 2, (0, 18.5, 0, 0.16), (1.46, 19.75, -0.45, 0.1), (2.4, 21, -0.8, 0.06))
    p.dab("west-low", "plate-w1", "sage", 4, (-5.72, 7.57, 1.13), (2.71, 1.04, 2.43))
    p.dab("west-inner", "plate-w1", "deep", 3.8, (-3.41, 7.21, 0.66), (2.45, 0.84, 2.11))
    p.dab("east-low", "plate-e1", "blue", 4.2, (5.23, 8.29, -1.52), (2.58, 1.05, 2.39))
    p.dab("east-inner", "plate-e1", "deep", 4, (3.08, 7.94, -0.81), (2.4, 0.88, 2.16))
    p.dab("south-low", "plate-s1", "deep", 4.3, (0.82, 9.58, -4.76), (3.07, 1.12, 2.77))
    p.dab("north-low", "plate-n1", "sage", 4.5, (-1.38, 10.56, 4.52), (3.27, 1.15, 2.82))
    p.dab("west-mid", "plate-w2", "blue", 5, (-4.24, 13.03, -1.42), (3.05, 1.19, 2.67))
    p.dab("east-mid", "plate-e2", "sage", 5.2, (4.39, 14.21, 1.57), (2.76, 1.21, 2.42))
    p.dab("south-mid", "plate-s2", "deep", 5.3, (1.27, 16.35, -3.04), (2.79, 1.16, 2.52))
    p.dab("north-mid", "plate-n2", "sage", 5.5, (-2.06, 17.69, 2.49), (2.62, 1.19, 2.41))
    p.dab("left-spire", "plate-w3", "blue", 6, (-2.73, 19.69, 0.55), (2.18, 1.16, 1.87))
    p.dab("right-spire", "plate-e3", "sage", 6.2, (2.43, 20.98, -0.84), (1.97, 1.14, 1.76))
    p.dab("apex", "plate-top", "sage", 7, (0.25, 23.12, 0.17), (1.41, 1.78, 1.22))
    p.dab("sun-west", "plate-w1", "light", 5, (-6.71, 8.12, 1.72), (1.39, 0.59, 1.03))
    p.dab("sun-east", "plate-e2", "light", 6, (5.28, 14.84, 1.94), (1.25, 0.57, 0.97))
    p.dab("sun-tip", "plate-top", "light", 7.2, (0.04, 23.8, 0.46), (0.72, 0.81, 0.56))


def scale100(p):
    p.branch("bole", "trunk-1", "bark", 1, (0, 0, 0, 0.64), (-0.06, 3, 0.03, 0.43), (0, 7.4, 0, 0.28))
    p.branch("mast", "trunk-2", "bark", 1.1, (0, 6.9, 0, 0.3), (0.04, 13.2, -0.04, 0.24), (-0.06, 18.4, 0.04, 0.17))
    p.branch("leader", "leader", "tawny", 1.2, (-0.05, 18, 0, 0.18), (0.1, 21.9, 0.05, 0.1), (0.04, 24.97, 0, 0.035))
    p.branch("west", "limb-w1", "bark", 2, (0, 5.2, 0, 0.25), (-3.2, 6.1, 0.6, 0.18), (-5.8, 7.3, 1.2, 0.09))
    p.branch("east", "limb-e1", "bark", 2, (0, 5.8, 0, 0.24), (3, 6.6, -0.8, 0.17), (5.4, 8, -1.6, 0.09))
    p.branch("shelf-s", "limb-s1", "bark", 2, (0, 7.2, 0, 0.22), (0.6, 8.2, -3, 0.14), (0.8, 9.3, -4.7, 0.08))
    p.branch("shelf-n", "limb-n1", "bark", 2, (0, 8, 0, 0.22), (-0.9, 9.1, 2.9, 0.14), (-1.4, 10.3, 4.5, 0.08))
    p.branch("west-high", "limb-w2", "bark", 2, (0, 10.4, 0, 0.21), (-2.6, 11.4, -0.9, 0.13), (-4.5, 12.8, -1.4, 0.08))
    p.branch("east-high", "limb-e2", "bark", 2, (0, 11.2, 0, 0.21), (2.9, 12.5, 0.9, 0.13), (4.7, 14, 1.6, 0.08))
    p.branch("upper-s2", "limb-s2", "bark", 2, (0, 13.7, 0, 0.19), (0.79, 15.0, -1.68, 0.12), (1.3, 16.3, -3, 0.07))
    p.branch("upper-n2", "limb-n2", "bark", 2, (0, 15, 0, 0.19), (-1.28, 16.35, 1.4, 0.12), (-2.1, 17.7, 2.5, 0.07))
    p.branch("upper-w3", "limb-w3", "bark", 2, (0, 17.2, 0, 0.19), (-1.65, 18.45, 0.31, 0.12), (-2.7, 19.7, 0.55, 0.07))
    p.branch("upper-e3", "limb-e3", "bark", 2, (0, 18.5, 0, 0.19), (1.46, 19.75, -0.45, 0.12), (2.4, 21, -0.8, 0.07))
    p.dab("west-low", "plate-w1", "sage", 4, (-5.66, 7.61, 1.16), (2.79, 1.09, 2.48))
    p.dab("west-inner", "plate-w1", "deep", 3.8, (-3.33, 7.24, 0.69), (2.54, 0.9, 2.18))
    p.dab("east-low", "plate-e1", "blue", 4.2, (5.17, 8.34, -1.54), (2.68, 1.1, 2.44))
    p.dab("east-inner", "plate-e1", "deep", 4, (2.97, 7.99, -0.84), (2.51, 0.94, 2.23))
    p.dab("south-low", "plate-s1", "deep", 4.3, (0.79, 9.63, -4.7), (3.15, 1.19, 2.85))
    p.dab("north-low", "plate-n1", "sage", 4.5, (-1.33, 10.61, 4.46), (3.35, 1.21, 2.91))
    p.dab("west-mid", "plate-w2", "blue", 5, (-4.17, 13.09, -1.39), (3.16, 1.26, 2.74))
    p.dab("east-mid", "plate-e2", "sage", 5.2, (4.33, 14.28, 1.54), (2.86, 1.27, 2.49))
    p.dab("south-mid", "plate-s2", "deep", 5.3, (1.21, 16.41, -2.98), (2.91, 1.23, 2.61))
    p.dab("north-mid", "plate-n2", "sage", 5.5, (-2, 17.74, 2.44), (2.72, 1.25, 2.49))
    p.dab("left-spire", "plate-w3", "blue", 6, (-2.66, 19.74, 0.53), (2.27, 1.22, 1.95))
    p.dab("right-spire", "plate-e3", "sage", 6.2, (2.37, 21.04, -0.82), (2.07, 1.19, 1.83))
    p.dab("apex", "plate-top", "sage", 7, (0.22, 23.09, 0.16), (1.51, 1.83, 1.31))
    p.dab("sun-west", "plate-w1", "light", 5, (-6.6, 8.16, 1.7), (1.5, 0.63, 1.12))
    p.dab("sun-east", "plate-e2", "light", 6, (5.15, 14.88, 1.9), (1.38, 0.63, 1.06))


def scale200(p):
    p.branch("bole", "trunk-1", "bark", 1, (0, 0, 0, 0.67), (-0.04, 4, 0.02, 0.39), (0, 7.5, 0, 0.29))
    p.branch("mast", "trunk-2", "bark", 1.1, (0, 6.9, 0, 0.31), (0.04, 14, -0.04, 0.23), (-0.05, 18.5, 0.03, 0.18))
    p.branch("leader", "leader", "tawny", 1.2, (-0.05, 18, 0, 0.19), (0.09, 22.4, 0.04, 0.09), (0.04, 24.96, 0, 0.045))
    p.branch("west", "limb-w1", "bark", 2, (0, 5.2, 0, 0.27), (-4, 6.4, 0.7, 0.16), (-5.8, 7.3, 1.2, 0.1))
    p.branch("east", "limb-e1", "bark", 2, (0, 5.8, 0, 0.26), (3.8, 6.9, -1.1, 0.15), (5.4, 8, -1.6, 0.1))
    p.branch("shelf-s", "limb-s1", "bark", 2, (0, 7.2, 0, 0.24), (0.8, 9.3, -4.7, 0.1))
    p.branch("shelf-n", "limb-n1", "bark", 2, (0, 8, 0, 0.24), (-1.4, 10.3, 4.5, 0.1))
    p.branch("west-high", "limb-w2", "bark", 2, (0, 10.4, 0, 0.23), (-4.5, 12.8, -1.4, 0.09))
    p.branch("east-high", "limb-e2", "bark", 2, (0, 11.2, 0, 0.23), (4.7, 14, 1.6, 0.1))
    p.branch("upper-s2", "limb-s2", "bark", 2, (0, 13.7, 0, 0.23), (0.79, 15.0, -1.68, 0.15), (1.3, 16.3, -3, 0.08))
    p.branch("upper-n2", "limb-n2", "bark", 2, (0, 15, 0, 0.23), (-1.28, 16.35, 1.4, 0.15), (-2.1, 17.7, 2.5, 0.08))
    p.branch("upper-w3", "limb-w3", "bark", 2, (0, 17.2, 0, 0.23), (-1.65, 18.45, 0.31, 0.15), (-2.7, 19.7, 0.55, 0.08))
    p.branch("upper-e3", "limb-e3", "bark", 2, (0, 18.5, 0, 0.23), (1.46, 19.75, -0.45, 0.15), (2.4, 21, -0.8, 0.08))
    p.dab("west-low", "plate-w1", "sage", 4, (-5.55, 7.69, 1.18), (2.92, 1.15, 2.56))
    p.dab("west-inner", "plate-w1", "deep", 3.8, (-3.21, 7.31, 0.72), (2.61, 0.97, 2.22))
    p.dab("east-low", "plate-e1", "blue", 4.2, (5.05, 8.41, -1.56), (2.81, 1.18, 2.54))
    p.dab("east-inner", "plate-e1", "deep", 4, (2.8, 8.05, -0.89), (2.64, 0.99, 2.29))
    p.dab("south-low", "plate-s1", "deep", 4.3, (0.73, 9.72, -4.57), (3.26, 1.26, 2.96))
    p.dab("north-low", "plate-n1", "sage", 4.5, (-1.24, 10.71, 4.35), (3.44, 1.29, 3.01))
    p.dab("west-mid", "plate-w2", "blue", 5, (-4.03, 13.17, -1.35), (3.32, 1.33, 2.85))
    p.dab("east-mid", "plate-e2", "sage", 5.2, (4.22, 14.37, 1.5), (3.01, 1.35, 2.6))
    p.dab("south-mid", "plate-s2", "deep", 5.3, (1.12, 16.49, -2.86), (3.03, 1.31, 2.72))
    p.dab("north-mid", "plate-n2", "sage", 5.5, (-1.89, 17.81, 2.35), (2.85, 1.34, 2.6))
    p.dab("left-spire", "plate-w3", "blue", 6, (-2.51, 19.81, 0.49), (2.41, 1.3, 2.06))
    p.dab("right-spire", "plate-e3", "sage", 6.2, (2.27, 21.12, -0.78), (2.18, 1.26, 1.92))
    p.dab("apex", "plate-top", "sage", 7, (0.19, 23.01, 0.14), (1.64, 1.9, 1.43))


def scale500(p):
    p.branch("bole", "trunk-1", "bark", 1, (0, 0, 0, 0.7), (-0.02, 4.7, 0.01, 0.38), (0, 7.6, 0, 0.31))
    p.branch("mast", "trunk-2", "bark", 1.1, (0, 6.9, 0, 0.33), (0.03, 14.7, -0.03, 0.22), (-0.05, 18.6, 0.03, 0.18))
    p.branch("leader", "leader", "tawny", 1.2, (-0.05, 18, 0, 0.2), (0.07, 23, 0.02, 0.085), (0.04, 24.95, 0, 0.055))
    p.branch("west", "limb-w1", "bark", 2, (0, 5.2, 0, 0.3), (-5.8, 7.3, 1.2, 0.12))
    p.branch("east", "limb-e1", "bark", 2, (0, 5.8, 0, 0.28), (5.4, 8, -1.6, 0.12))
    p.branch("shelf-s", "limb-s1", "bark", 2, (0, 7.2, 0, 0.26), (0.8, 9.3, -4.7, 0.12))
    p.branch("shelf-n", "limb-n1", "bark", 2, (0, 8, 0, 0.26), (-1.4, 10.3, 4.5, 0.12))
    p.branch("west-high", "limb-w2", "bark", 2, (0, 10.4, 0, 0.25), (-4.5, 12.8, -1.4, 0.11))
    p.branch("east-high", "limb-e2", "bark", 2, (0, 11.2, 0, 0.25), (4.7, 14, 1.6, 0.11))
    p.branch("upper-s2", "limb-s2", "bark", 2, (0, 13.7, 0, 0.27), (0.79, 15.0, -1.68, 0.18), (1.3, 16.3, -3, 0.09))
    p.branch("upper-n2", "limb-n2", "bark", 2, (0, 15, 0, 0.27), (-1.28, 16.35, 1.4, 0.18), (-2.1, 17.7, 2.5, 0.09))
    p.branch("upper-w3", "limb-w3", "bark", 2, (0, 17.2, 0, 0.27), (-1.65, 18.45, 0.31, 0.18), (-2.7, 19.7, 0.55, 0.09))
    p.branch("upper-e3", "limb-e3", "bark", 2, (0, 18.5, 0, 0.27), (1.46, 19.75, -0.45, 0.18), (2.4, 21, -0.8, 0.09))
    p.dab("west-low", "plate-w1", "sage", 4, (-5.4, 7.79, 1.2), (3.05, 1.26, 2.62))
    p.dab("east-low", "plate-e1", "blue", 4.2, (4.86, 8.49, -1.58), (3, 1.28, 2.63))
    p.dab("south-low", "plate-s1", "deep", 4.3, (0.66, 9.86, -4.4), (3.42, 1.38, 3.15))
    p.dab("north-low", "plate-n1", "sage", 4.5, (-1.15, 10.84, 4.19), (3.59, 1.4, 3.17))
    p.dab("west-mid", "plate-w2", "blue", 5, (-3.84, 13.29, -1.29), (3.52, 1.46, 3.01))
    p.dab("east-mid", "plate-e2", "sage", 5.2, (4.04, 14.49, 1.45), (3.21, 1.46, 2.75))
    p.dab("south-mid", "plate-s2", "deep", 5.3, (1.01, 16.62, -2.7), (3.21, 1.43, 2.89))
    p.dab("north-mid", "plate-n2", "sage", 5.5, (-1.73, 17.94, 2.21), (3.03, 1.46, 2.74))
    p.dab("left-spire", "plate-w3", "blue", 6, (-2.37, 19.94, 0.45), (2.58, 1.42, 2.18))
    p.dab("right-spire", "plate-e3", "sage", 6.2, (2.13, 21.22, -0.73), (2.33, 1.36, 2.05))
    p.dab("apex", "plate-top", "sage", 7, (0.15, 22.9, 0.12), (1.81, 2.01, 1.56))


draw("atlas-cedar", "root-plate", PALETTE, [["Blue-green shelves of needles rise in irregular tiers on a warm central bole.","Blaugrüne Nadeletagen steigen unregelmäßig an einem warmen Stamm empor."],["The lowest limbs are long and horizontal while the leader rises through smaller upper plates.","Die unteren Äste sind lang und waagrecht, der Wipfel steigt durch kleinere obere Etagen."]], [
    (50, scale50, [0,0,5.9,4.9,0.32], ["Small ochre touches pick out lit needle tips.","Kleine Ockertupfer heben helle Nadelspitzen hervor."], ["Individual needles dissolve.","Einzelne Nadeln entfallen."]),
    (100, scale100, [0.05,0.02,6.1,5.1,0.42], ["Blue undersides break the tiers.","Blaue Unterseiten gliedern die Etagen."], ["Fine bark fissures fade.","Feine Rindenrisse verschwinden."]),
    (200, scale200, [0.1,0.05,6.4,5.4,0.55], ["Separate horizontal masses mark the main limbs.","Getrennte waagrechte Massen zeichnen die Hauptäste."], ["Light pinpricks merge.","Helle Tupfer verschmelzen."]),
    (500, scale500, [0.16,0.08,6.8,5.8,0.76], ["Broad plates carry the conical silhouette.","Breite Etagen tragen den kegelförmigen Umriss."], ["Inner plates dissolve into the crown.","Innere Etagen gehen in der Krone auf."]),
])
