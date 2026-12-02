"""🌿 Glossy overlapping leaves make a dense five-stemmed evergreen"""
from garden import draw

PALETTE = {
    "leaf": ("laurel-leaf", "sap-green", .72),
    "gloss": ("laurel-leaf", "sap-green-pale", .84),
    "cool": ("laurel-leaf", "shadow-blue", .78),
    "wood": ("laurel-bark", "sepia", .66),
    "bed": ("bark-mulch", "burnt-sienna", .56),
}


def scale50(p):
    p.dab("mulch", "root-plate", "bed", 0, (0, 0.019, 0), (0.49, 0.02, 0.43))
    p.branch("right", "stem-1", "wood", 1, (0.08, 0, 0.03, 0.075), (0.28, 0.56, 0.14, 0.06), (0.74, 1.3, 0.36, 0.025))
    p.branch("left", "stem-2", "wood", 1, (-0.08, 0, 0.08, 0.08), (-0.29, 0.54, 0.24, 0.065), (-0.73, 1.3, 0.45, 0.03))
    p.branch("middle", "stem-4", "wood", 1, (0, 0, 0, 0.08), (0.04, 1.82, 0.08, 0.036))
    p.dab("low-west", "crown-5", "cool", 2, (-0.72, 1.22, -0.56), (1.04, 0.74, 0.81))
    p.dab("rear", "crown-3", "leaf", 3, (0.09, 1.57, -0.77), (1.07, 0.86, 0.91))
    p.dab("western", "crown-2", "leaf", 3.4, (-0.81, 1.73, 0.54), (0.996, 0.87, 0.92))
    p.dab("eastern", "crown-1", "gloss", 4, (0.83, 1.64, 0.42), (0.97, 0.92, 0.91))
    p.cloud("summit", "crown-4", "leaf", 4.5, (0.02, 1.1, 0.03, 0.4, 0.4), (-0.07, 1.76, 0.04, 1.02, 0.9), (0.09, 2.38, 0.14, 0.89, 0.78), (0.18, 2.79, 0.16, 0.53, 0.45), (0.12, 3, 0.12, 0.08, 0.07))
    p.dab("glint-east", "crown-1", "gloss", 5, (1.1, 2.13, 0.58), (0.38, 0.32, 0.27))
    p.dab("glint-west", "crown-2", "gloss", 5, (-0.94, 2.25, 0.67), (0.44, 0.29, 0.31))
    p.dab("new-leaves", "crown-4", "gloss", 5, (0.22, 2.67, 0.2), (0.39, 0.29, 0.33))


def scale100(p):
    p.dab("mulch", "root-plate", "bed", 0, (0, 0.022, 0), (0.49, 0.023, 0.42))
    p.branch("right", "stem-1", "wood", 1, (0.08, 0, 0.03, 0.08), (0.29, 0.55, 0.13, 0.06), (0.75, 1.31, 0.37, 0.03))
    p.branch("left", "stem-2", "wood", 1, (-0.08, 0, 0.08, 0.085), (-0.3, 0.55, 0.24, 0.07), (-0.74, 1.3, 0.46, 0.033))
    p.branch("middle", "stem-4", "wood", 1, (0, 0, 0, 0.085), (0.04, 1.85, 0.08, 0.04))
    p.dab("low-west", "crown-5", "cool", 2, (-0.7, 1.22, -0.55), (1.07, 0.77, 0.84))
    p.dab("rear", "crown-3", "leaf", 3, (0.11, 1.55, -0.75), (1.09, 0.89, 0.93))
    p.dab("western", "crown-2", "leaf", 3.4, (-0.79, 1.72, 0.52), (1.02, 0.9, 0.95))
    p.dab("eastern", "crown-1", "gloss", 4, (0.81, 1.63, 0.43), (0.99, 0.94, 0.93))
    p.cloud("summit", "crown-4", "leaf", 4.5, (0.02, 1.09, 0.03, 0.41, 0.41), (-0.06, 1.77, 0.04, 1.03, 0.92), (0.1, 2.39, 0.14, 0.91, 0.79), (0.17, 2.8, 0.15, 0.53, 0.45), (0.11, 3, 0.12, 0.09, 0.08))
    p.dab("glint-east", "crown-1", "gloss", 5, (1.07, 2.1, 0.56), (0.42, 0.35, 0.29))
    p.dab("glint-west", "crown-2", "gloss", 5, (-0.91, 2.24, 0.66), (0.46, 0.3, 0.33))
    p.dab("new-leaves", "crown-4", "gloss", 5, (0.21, 2.64, 0.19), (0.42, 0.31, 0.35))


def scale200(p):
    p.dab("mulch", "root-plate", "bed", 0, (0, 0.023, 0), (0.47, 0.024, 0.4))
    p.branch("right", "stem-1", "wood", 1, (0.08, 0, 0.03, 0.09), (0.3, 0.57, 0.14, 0.07), (0.75, 1.3, 0.38, 0.035))
    p.branch("left", "stem-2", "wood", 1, (-0.08, 0, 0.08, 0.095), (-0.31, 0.57, 0.25, 0.074), (-0.75, 1.32, 0.46, 0.037))
    p.branch("middle", "stem-4", "wood", 1, (0, 0, 0, 0.09), (0.04, 1.86, 0.08, 0.043))
    p.dab("low-west", "crown-5", "cool", 2, (-0.67, 1.22, -0.53), (1.11, 0.81, 0.87))
    p.dab("rear", "crown-3", "leaf", 3, (0.12, 1.53, -0.73), (1.13, 0.91, 0.95))
    p.dab("western", "crown-2", "leaf", 3.4, (-0.77, 1.71, 0.5), (1.04, 0.92, 0.97))
    p.dab("eastern", "crown-1", "gloss", 4, (0.79, 1.62, 0.42), (1.02, 0.96, 0.95))
    p.cloud("summit", "crown-4", "leaf", 4.5, (0.02, 1.06, 0.03, 0.45, 0.45), (-0.05, 1.81, 0.04, 1.05, 0.95), (0.09, 2.41, 0.13, 0.91, 0.81), (0.16, 2.81, 0.15, 0.53, 0.46), (0.11, 3, 0.11, 0.1, 0.09))
    p.dab("glint-west", "crown-2", "gloss", 5, (-0.87, 2.21, 0.64), (0.49, 0.33, 0.36))
    p.dab("new-leaves", "crown-4", "gloss", 5, (0.21, 2.61, 0.18), (0.45, 0.34, 0.37))


def scale500(p):
    p.dab("mulch", "root-plate", "bed", 0, (0, 0.025, 0), (0.46, 0.026, 0.39))
    p.branch("right", "stem-1", "wood", 1, (0.08, 0, 0.03, 0.1), (0.32, 0.59, 0.14, 0.08), (0.76, 1.31, 0.38, 0.04))
    p.branch("left", "stem-2", "wood", 1, (-0.08, 0, 0.08, 0.105), (-0.32, 0.58, 0.25, 0.08), (-0.76, 1.33, 0.46, 0.04))
    p.branch("middle", "stem-4", "wood", 1, (0, 0, 0, 0.1), (0.04, 1.88, 0.08, 0.047))
    p.dab("low-west", "crown-5", "cool", 2, (-0.65, 1.23, -0.52), (1.15, 0.85, 0.9))
    p.dab("rear", "crown-3", "leaf", 3, (0.13, 1.51, -0.71), (1.16, 0.94, 0.98))
    p.dab("western", "crown-2", "leaf", 3.4, (-0.75, 1.69, 0.49), (1.07, 0.96, 0.98))
    p.dab("eastern", "crown-1", "gloss", 4, (0.76, 1.6, 0.41), (1.04, 0.99, 0.97))
    p.cloud("summit", "crown-4", "leaf", 4.5, (0.02, 1.03, 0.03, 0.48, 0.48), (-0.03, 1.83, 0.04, 1.08, 0.98), (0.08, 2.44, 0.12, 0.9, 0.83), (0.15, 2.82, 0.14, 0.55, 0.49), (0.11, 3, 0.1, 0.1, 0.09))


draw("cherry-laurel", "root-plate", PALETTE, [["Glossy overlapping leaves make a dense five-stemmed evergreen","Glänzende überlappende Blätter bilden ein dichtes fünfstämmiges Immergrün"],["The broad basal branches cradle a higher central flush","Breite Basisäste umfassen einen höheren Mitteltrieb"]], [
    (50, scale50, [0,0,1.28,1.1,0.015], ["Distinct new growth sits on the old foliage","Junger Austrieb sitzt auf älterem Laub"], ["Individual leaf veins and mulch chips recede","Einzelne Blattadern und Rindenspäne treten zurück"]),
    (100, scale100, [0,0,1.25,1.08,0.015], ["Five dense masses meet at their shoulders","Fünf dichte Massen treffen an ihren Schultern aufeinander"], ["Individual leaf veins and mulch chips recede","Einzelne Blattadern und Rindenspäne treten zurück"]),
    (200, scale200, [0,0,1.21,1.04,0.015], ["Gloss marks gather into the upper lobes","Glanzlichter bündeln sich an den oberen Lappen"], ["Individual leaf veins and mulch chips recede","Einzelne Blattadern und Rindenspäne treten zurück"]),
    (500, scale500, [0,0,1.17,1,0.015], ["Wide lobes silhouette the evergreen bush","Breite Lappen zeichnen den immergrünen Busch"], ["Individual leaf veins and mulch chips recede","Einzelne Blattadern und Rindenspäne treten zurück"]),
])
