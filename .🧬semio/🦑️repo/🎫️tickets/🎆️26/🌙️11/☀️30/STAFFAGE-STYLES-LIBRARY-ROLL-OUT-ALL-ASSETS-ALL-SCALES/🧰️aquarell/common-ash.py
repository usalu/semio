"""🌿 Three high limbs spread beneath a loose ash crown"""
from garden import draw

PALETTE = {
    "wood": ("ash-bark", "sepia", .66),
    "young": ("ash-bark-young", "burnt-sienna", .73),
    "green": ("ash-leaf-shade", "sap-green", .72),
    "sun": ("ash-leaf-sun", "sap-green-pale", .83),
    "sky": ("ash-leaf-shade", "shadow-blue", .75),
    "light": ("ash-leaf-sun", "yellow-ochre-pale", .88),
}


def scale50(p):
    p.branch("trunk", "trunk", "wood", 1, (0, 0, 0, 0.62), (0.05, 3, 0, 0.42), (0.04, 6.1, 0.03, 0.35), (0.03, 9.9, 0.05, 0.29))
    p.branch("east", "lead-a", "young", 2, (0, 9.4, 0.05, 0.29), (1.26, 15.3, 0.57, 0.23), (3.3, 21.5, 1.52, 0.08))
    p.branch("west", "lead-b", "wood", 2, (0, 9.55, 0.06, 0.3), (-1.55, 14.93, 1, 0.23), (-4.2, 20.36, 2.4, 0.085))
    p.branch("rear", "lead-c", "young", 2, (0, 9.66, 0, 0.25), (-0.19, 14.6, -1.84, 0.18), (-0.3, 19.1, -4.2, 0.08))
    p.branch("low-west", "t1-2", "wood", 2, (0, 6.1, 0, 0.24), (-3, 7.96, -0.43, 0.17), (-5.94, 10.15, -0.88, 0.07))
    p.branch("low-front", "t1-1", "young", 2, (0, 5.9, 0, 0.23), (1.41, 7.65, 2.72, 0.15), (2.91, 10.24, 5.2, 0.07))
    p.branch("side", "t2-3", "wood", 2, (0, 8.4, 0, 0.23), (2.4, 10.36, 0.06, 0.15), (5.15, 12.42, 0.17, 0.07))
    p.dab("west-skirt", "t1-2-b", "green", 3, (-5.72, 10.97, -0.91), (2.54, 2.2, 2.43))
    p.dab("front-skirt", "t1-1-b", "sun", 3, (2.76, 11.2, 4.59), (2.57, 2.44, 2.39))
    p.dab("rear-apron", "lead-c-1", "sky", 3, (-0.68, 16.22, -4.79), (3.13, 3.8, 2.55))
    p.dab("east-skirt", "t2-3-b", "sun", 3.2, (4.86, 13.43, 0.19), (2.54, 2.75, 2.68))
    p.dab("west-head", "lead-b-2", "sun", 4, (-3.93, 18.05, 2.05), (3.54, 4.36, 3.2))
    p.dab("east-head", "lead-a-2", "green", 4.1, (2.71, 20.9, 1.23), (3.97, 4.64, 3.65))
    p.dab("inmost", "lead-c-b", "green", 3.8, (-0.49, 18.93, -2.36), (3.72, 3.94, 3.39))
    p.dab("tip-sun", "lead-a-3", "light", 5, (2.96, 23.12, 1.54), (2.21, 2.25, 2.04))
    p.dab("summer-tip", "lead-b-3", "light", 5, (-4.31, 20.61, 2.56), (1.9, 1.74, 1.8))


def scale100(p):
    p.branch("trunk", "trunk", "wood", 1, (0, 0, 0, 0.66), (0.04, 3.2, 0, 0.46), (0.04, 6.5, 0.03, 0.37), (0.03, 10, 0.05, 0.3))
    p.branch("east", "lead-a", "young", 2, (0, 9.4, 0.05, 0.31), (1.27, 15.4, 0.58, 0.24), (3.3, 21.6, 1.52, 0.09))
    p.branch("west", "lead-b", "wood", 2, (0, 9.5, 0.06, 0.33), (-1.6, 15, 1, 0.25), (-4.2, 20.4, 2.4, 0.09))
    p.branch("rear", "lead-c", "young", 2, (0, 9.6, 0, 0.28), (-0.2, 14.7, -1.85, 0.2), (-0.31, 19.2, -4.2, 0.09))
    p.branch("low-west", "t1-2", "wood", 2, (0, 6.07, 0, 0.26), (-3.08, 8, -0.43, 0.19), (-5.97, 10.18, -0.88, 0.08))
    p.branch("low-front", "t1-1", "young", 2, (0, 5.87, 0, 0.25), (1.45, 7.71, 2.75, 0.17), (2.95, 10.26, 5.2, 0.08))
    p.branch("side", "t2-3", "wood", 2, (0, 8.36, 0, 0.25), (2.45, 10.4, 0.06, 0.18), (5.17, 12.47, 0.18, 0.08))
    p.dab("west-skirt", "t1-2-b", "green", 3, (-5.64, 11, -0.9), (2.63, 2.3, 2.51))
    p.dab("front-skirt", "t1-1-b", "sun", 3, (2.72, 11.28, 4.51), (2.65, 2.55, 2.48))
    p.dab("rear-apron", "lead-c-1", "sky", 3, (-0.65, 16.25, -4.71), (3.22, 3.91, 2.65))
    p.dab("east-skirt", "t2-3-b", "sun", 3.2, (4.8, 13.48, 0.18), (2.61, 2.86, 2.75))
    p.dab("west-head", "lead-b-2", "sun", 4, (-3.86, 18.08, 2), (3.66, 4.46, 3.3))
    p.dab("east-head", "lead-a-2", "green", 4.1, (2.64, 20.82, 1.18), (4.08, 4.72, 3.76))
    p.dab("inmost", "lead-c-b", "green", 3.8, (-0.45, 18.91, -2.29), (3.83, 4.05, 3.53))
    p.dab("tip-sun", "lead-a-3", "light", 5, (2.92, 23.06, 1.48), (2.31, 2.34, 2.12))
    p.dab("summer-tip", "lead-b-3", "light", 5, (-4.22, 20.58, 2.49), (2.02, 1.83, 1.9))


def scale200(p):
    p.branch("trunk", "trunk", "wood", 1, (0, 0, 0, 0.72), (0.04, 3.7, 0, 0.49), (0.04, 6.8, 0.03, 0.4), (0.03, 10.1, 0.05, 0.34))
    p.branch("east", "lead-a", "young", 2, (0, 9.3, 0.05, 0.34), (1.28, 15.45, 0.58, 0.27), (3.32, 21.6, 1.53, 0.1))
    p.branch("west", "lead-b", "wood", 2, (0, 9.47, 0.06, 0.36), (-1.65, 15.1, 1.1, 0.28), (-4.2, 20.4, 2.4, 0.11))
    p.branch("rear", "lead-c", "young", 2, (0, 9.5, 0, 0.31), (-0.2, 14.8, -1.9, 0.23), (-0.32, 19.2, -4.2, 0.1))
    p.branch("low-west", "t1-2", "wood", 2, (0, 6, 0, 0.29), (-3.16, 8.1, -0.46, 0.21), (-6, 10.2, -0.89, 0.1))
    p.branch("low-front", "t1-1", "young", 2, (0, 5.82, 0, 0.28), (1.49, 7.76, 2.79, 0.19), (2.98, 10.3, 5.2, 0.1))
    p.branch("side", "t2-3", "wood", 2, (0, 8.3, 0, 0.28), (2.49, 10.45, 0.07, 0.2), (5.2, 12.5, 0.18, 0.09))
    p.dab("west-skirt", "t1-2-b", "green", 3, (-5.54, 11.06, -0.88), (2.73, 2.42, 2.63))
    p.dab("front-skirt", "t1-1-b", "sun", 3, (2.65, 11.35, 4.4), (2.78, 2.68, 2.59))
    p.dab("rear-apron", "lead-c-1", "sky", 3, (-0.61, 16.31, -4.59), (3.37, 4.03, 2.77))
    p.dab("east-skirt", "t2-3-b", "sun", 3.2, (4.71, 13.56, 0.17), (2.7, 3, 2.87))
    p.dab("west-head", "lead-b-2", "sun", 4, (-3.78, 18.11, 1.94), (3.8, 4.59, 3.44))
    p.dab("east-head", "lead-a-2", "green", 4.1, (2.58, 20.68, 1.14), (4.19, 4.86, 3.88))
    p.dab("inmost", "lead-c-b", "green", 3.8, (-0.4, 18.87, -2.22), (3.97, 4.18, 3.68))
    p.dab("tip-sun", "lead-a-3", "light", 5, (2.86, 22.98, 1.43), (2.44, 2.46, 2.24))


def scale500(p):
    p.branch("trunk", "trunk", "wood", 1, (0, 0, 0, 0.79), (0.04, 4, 0, 0.54), (0.04, 7.2, 0.03, 0.44), (0.03, 10.2, 0.05, 0.36))
    p.branch("east", "lead-a", "young", 2, (0, 9.2, 0.05, 0.38), (1.3, 15.5, 0.6, 0.31), (3.35, 21.6, 1.55, 0.12))
    p.branch("west", "lead-b", "wood", 2, (0, 9.4, 0.06, 0.4), (-1.7, 15.2, 1.1, 0.32), (-4.2, 20.45, 2.4, 0.13))
    p.branch("rear", "lead-c", "young", 2, (0, 9.5, 0, 0.36), (-0.22, 14.9, -1.9, 0.26), (-0.35, 19.2, -4.2, 0.12))
    p.branch("low-west", "t1-2", "wood", 2, (0, 5.95, 0, 0.34), (-3.2, 8.16, -0.48, 0.24), (-6, 10.2, -0.9, 0.11))
    p.branch("low-front", "t1-1", "young", 2, (0, 5.8, 0, 0.31), (1.5, 7.8, 2.8, 0.22), (3, 10.3, 5.22, 0.11))
    p.branch("side", "t2-3", "wood", 2, (0, 8.3, 0, 0.3), (2.52, 10.47, 0.07, 0.22), (5.2, 12.5, 0.18, 0.1))
    p.dab("west-skirt", "t1-2-b", "green", 3, (-5.4, 11.14, -0.85), (2.85, 2.6, 2.81))
    p.dab("front-skirt", "t1-1-b", "sun", 3, (2.57, 11.47, 4.26), (2.93, 2.84, 2.75))
    p.dab("rear-apron", "lead-c-1", "sky", 3, (-0.57, 16.38, -4.46), (3.51, 4.19, 2.9))
    p.dab("east-skirt", "t2-3-b", "sun", 3.2, (4.58, 13.63, 0.15), (2.84, 3.15, 3))
    p.dab("west-head", "lead-b-2", "sun", 4, (-3.67, 18.15, 1.88), (3.94, 4.73, 3.6))
    p.dab("east-head", "lead-a-2", "green", 4.1, (2.49, 20.51, 1.08), (4.34, 5.04, 4.02))
    p.dab("inmost", "lead-c-b", "green", 3.8, (-0.34, 18.8, -2.14), (4.12, 4.35, 3.84))


draw("common-ash", "root-plate", PALETTE, [["Three high limbs spread beneath a loose ash crown","Drei hohe Äste spreizen sich unter einer lockeren Eschenkrone"],["A pale straight bole forks well below the open crown","Ein heller gerader Stamm gabelt sich weit unter der offenen Krone"]], [
    (50, scale50, [0,0,5.2,4.6,0.05], ["Forks remain visible between leaf masses","Gabelungen bleiben zwischen Laubmassen sichtbar"], ["Leaflets and keys recede into the canopy","Fiederblätter und Flügelfrüchte gehen in der Krone auf"]),
    (100, scale100, [0,0,5.1,4.5,0.05], ["A high bifurcation splits the crown","Eine hohe Gabelung teilt die Krone"], ["Leaflets and keys recede into the canopy","Fiederblätter und Flügelfrüchte gehen in der Krone auf"]),
    (200, scale200, [0,0,4.95,4.4,0.05], ["Broad leaf masses frame the white openings","Breite Laubmassen rahmen die hellen Öffnungen"], ["Leaflets and keys recede into the canopy","Fiederblätter und Flügelfrüchte gehen in der Krone auf"]),
    (500, scale500, [0,0,4.8,4.3,0.05], ["Three leaders carry the softened crown","Drei Leittriebe tragen die weiche Krone"], ["Leaflets and keys recede into the canopy","Fiederblätter und Flügelfrüchte gehen in der Krone auf"]),
])
