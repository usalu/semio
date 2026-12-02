"""🌿 Rose and blue mopheads sit above a rounded skirt of big leaves"""
from garden import draw

PALETTE = {
    "wood": ("hydrangea-bark", "sepia", .67),
    "green": ("hydrangea-leaf-shade", "sap-green", .72),
    "leaf": ("hydrangea-leaf-sun", "sap-green-pale", .83),
    "blue": ("hydrangea-sepal", "ultramarine-pale", .82),
    "rose": ("hydrangea-sepal", "alizarin-pale", .82),
    "lilac": ("hydrangea-sepal", "shadow-blue", .78),
    "petal": ("hydrangea-sepal", "paper", .89),
}


def scale50(p):
    p.cloud("stool", "root-plate", "wood", 1, (0, 0, 0, 0.13, 0.12), (0.02, 0.16, 0.01, 0.115, 0.1), (0.03, 0.42, 0.015, 0.07, 0.07))
    p.cloud("mound", "f-core", "green", 2, (0.02, 0.11, 0.015, 0.32, 0.32), (-0.03, 0.27, 0.03, 0.62, 0.61), (0.02, 0.64, -0.02, 0.77, 0.78), (0.01, 1.04, 0.02, 0.66, 0.68), (0.04, 1.22, 0.02, 0.38, 0.38))
    p.dab("central", "f-c0-top", "lilac", 5, (0.08, 1.4, 0.03), (0.22, 0.195, 0.213))
    p.dab("leafy-1", "f-c1-low", "leaf", 3, (0.62, 0.71, 0.09), (0.265, 0.418, 0.28))
    p.dab("mophead-1", "f-c1-top", "blue", 5, (0.69, 1.16, 0.16), (0.23, 0.22, 0.21))
    p.dab("floret-1", "f-c1-top", "petal", 6, (0.78, 1.285, 0.227), (0.091, 0.064, 0.086))
    p.dab("leafy-2", "f-c2-low", "green", 3, (0.36, 0.73, 0.47), (0.265, 0.418, 0.28))
    p.dab("mophead-2", "f-c2-top", "rose", 5, (0.36, 1.27, 0.55), (0.22, 0.2, 0.225))
    p.dab("leafy-3", "f-c3-low", "leaf", 3, (-0.07, 0.68, 0.66), (0.265, 0.418, 0.28))
    p.dab("mophead-3", "f-c3-top", "blue", 5, (-0.09, 1.19, 0.7), (0.23, 0.22, 0.227))
    p.dab("floret-3", "f-c3-top", "petal", 6, (0, 1.315, 0.773), (0.091, 0.064, 0.086))
    p.dab("bud-3", "f-c3-top", "blue", 4.9, (-0.071, 1.254, 0.728), (0.13, 0.13, 0.12))
    p.dab("leafy-4", "f-c4-low", "green", 3, (-0.46, 0.69, 0.43), (0.265, 0.418, 0.28))
    p.dab("mophead-4", "f-c4-top", "lilac", 5, (-0.49, 1.25, 0.48), (0.22, 0.208, 0.22))
    p.dab("leafy-5", "f-c5-low", "leaf", 3, (-0.66, 0.66, 0.05), (0.265, 0.418, 0.28))
    p.dab("mophead-5", "f-c5-top", "blue", 5, (-0.7, 1.17, 0.07), (0.24, 0.21, 0.23))
    p.dab("floret-5", "f-c5-top", "petal", 6, (-0.606, 1.29, 0.144), (0.091, 0.064, 0.086))
    p.dab("leafy-6", "f-c6-low", "green", 3, (-0.54, 0.7, -0.34), (0.265, 0.418, 0.28))
    p.dab("mophead-6", "f-c6-top", "rose", 5, (-0.52, 1.25, -0.4), (0.228, 0.2, 0.224))
    p.dab("bud-6", "f-c6-top", "rose", 4.9, (-0.411, 1.314, -0.416), (0.13, 0.13, 0.12))
    p.dab("leafy-7", "f-c7-low", "leaf", 3, (-0.18, 0.65, -0.67), (0.265, 0.418, 0.28))
    p.dab("mophead-7", "f-c7-top", "lilac", 5, (-0.18, 1.17, -0.7), (0.228, 0.21, 0.226))
    p.dab("floret-7", "f-c7-top", "petal", 6, (-0.091, 1.29, -0.628), (0.091, 0.064, 0.086))
    p.dab("leafy-8", "f-c8-low", "green", 3, (0.28, 0.67, -0.62), (0.265, 0.418, 0.28))
    p.dab("mophead-8", "f-c8-top", "blue", 5, (0.3, 1.22, -0.58), (0.22, 0.207, 0.22))
    p.dab("leafy-9", "f-c9-low", "leaf", 3, (0.58, 0.72, -0.31), (0.265, 0.418, 0.28))
    p.dab("mophead-9", "f-c9-top", "rose", 5, (0.61, 1.27, -0.28), (0.227, 0.204, 0.221))
    p.dab("floret-9", "f-c9-top", "petal", 6, (0.699, 1.386, -0.209), (0.091, 0.064, 0.086))
    p.dab("bud-9", "f-c9-top", "rose", 4.9, (0.482, 1.334, -0.291), (0.13, 0.13, 0.12))


def scale100(p):
    p.cloud("stool", "root-plate", "wood", 1, (0, 0, 0, 0.14, 0.13), (0.02, 0.16, 0.01, 0.115, 0.1), (0.03, 0.42, 0.015, 0.07, 0.07))
    p.cloud("mound", "f-core", "green", 2, (0.02, 0.11, 0.015, 0.32, 0.32), (-0.03, 0.27, 0.03, 0.64, 0.63), (0.02, 0.64, -0.02, 0.79, 0.8), (0.01, 1.04, 0.02, 0.66, 0.68), (0.04, 1.22, 0.02, 0.38, 0.38))
    p.dab("central", "f-c0-top", "lilac", 5, (0.08, 1.4, 0.03), (0.23, 0.195, 0.225))
    p.dab("leafy-1", "f-c1-low", "leaf", 3, (0.62, 0.71, 0.09), (0.273, 0.427, 0.287))
    p.dab("mophead-1", "f-c1-top", "blue", 5, (0.69, 1.16, 0.16), (0.238, 0.226, 0.218))
    p.dab("floret-1", "f-c1-top", "petal", 6, (0.78, 1.285, 0.227), (0.101, 0.071, 0.096))
    p.dab("leafy-2", "f-c2-low", "green", 3, (0.36, 0.73, 0.47), (0.273, 0.427, 0.287))
    p.dab("mophead-2", "f-c2-top", "rose", 5, (0.36, 1.27, 0.55), (0.228, 0.206, 0.233))
    p.dab("leafy-3", "f-c3-low", "leaf", 3, (-0.07, 0.68, 0.66), (0.273, 0.427, 0.287))
    p.dab("mophead-3", "f-c3-top", "blue", 5, (-0.09, 1.19, 0.7), (0.238, 0.226, 0.235))
    p.dab("floret-3", "f-c3-top", "petal", 6, (0, 1.315, 0.773), (0.101, 0.071, 0.096))
    p.dab("leafy-4", "f-c4-low", "green", 3, (-0.46, 0.69, 0.43), (0.273, 0.427, 0.287))
    p.dab("mophead-4", "f-c4-top", "lilac", 5, (-0.49, 1.25, 0.48), (0.228, 0.214, 0.228))
    p.dab("leafy-5", "f-c5-low", "leaf", 3, (-0.66, 0.66, 0.05), (0.273, 0.427, 0.287))
    p.dab("mophead-5", "f-c5-top", "blue", 5, (-0.7, 1.17, 0.07), (0.248, 0.216, 0.238))
    p.dab("floret-5", "f-c5-top", "petal", 6, (-0.606, 1.29, 0.144), (0.101, 0.071, 0.096))
    p.dab("leafy-6", "f-c6-low", "green", 3, (-0.54, 0.7, -0.34), (0.273, 0.427, 0.287))
    p.dab("mophead-6", "f-c6-top", "rose", 5, (-0.52, 1.25, -0.4), (0.236, 0.206, 0.232))
    p.dab("leafy-7", "f-c7-low", "leaf", 3, (-0.18, 0.65, -0.67), (0.273, 0.427, 0.287))
    p.dab("mophead-7", "f-c7-top", "lilac", 5, (-0.18, 1.17, -0.7), (0.236, 0.216, 0.234))
    p.dab("floret-7", "f-c7-top", "petal", 6, (-0.091, 1.29, -0.628), (0.101, 0.071, 0.096))
    p.dab("leafy-8", "f-c8-low", "green", 3, (0.28, 0.67, -0.62), (0.273, 0.427, 0.287))
    p.dab("mophead-8", "f-c8-top", "blue", 5, (0.3, 1.22, -0.58), (0.228, 0.213, 0.228))
    p.dab("leafy-9", "f-c9-low", "leaf", 3, (0.58, 0.72, -0.31), (0.273, 0.427, 0.287))
    p.dab("mophead-9", "f-c9-top", "rose", 5, (0.61, 1.27, -0.28), (0.235, 0.21, 0.229))
    p.dab("floret-9", "f-c9-top", "petal", 6, (0.699, 1.386, -0.209), (0.101, 0.071, 0.096))


def scale200(p):
    p.cloud("stool", "root-plate", "wood", 1, (0, 0, 0, 0.15, 0.14), (0.02, 0.16, 0.01, 0.115, 0.1), (0.03, 0.42, 0.015, 0.07, 0.07))
    p.cloud("mound", "f-core", "green", 2, (0.02, 0.11, 0.015, 0.32, 0.32), (-0.03, 0.27, 0.03, 0.67, 0.65), (0.02, 0.64, -0.02, 0.81, 0.82), (0.01, 1.04, 0.02, 0.66, 0.68), (0.04, 1.22, 0.02, 0.38, 0.38))
    p.dab("central", "f-c0-top", "lilac", 5, (0.08, 1.4, 0.03), (0.24, 0.195, 0.24))
    p.dab("leafy-1", "f-c1-low", "leaf", 3, (0.62, 0.71, 0.09), (0.281, 0.436, 0.294))
    p.dab("mophead-1", "f-c1-top", "blue", 5, (0.69, 1.16, 0.16), (0.246, 0.232, 0.226))
    p.dab("leafy-2", "f-c2-low", "green", 3, (0.36, 0.73, 0.47), (0.281, 0.436, 0.294))
    p.dab("mophead-2", "f-c2-top", "rose", 5, (0.36, 1.27, 0.55), (0.236, 0.212, 0.241))
    p.dab("leafy-3", "f-c3-low", "leaf", 3, (-0.07, 0.68, 0.66), (0.281, 0.436, 0.294))
    p.dab("mophead-3", "f-c3-top", "blue", 5, (-0.09, 1.19, 0.7), (0.246, 0.232, 0.243))
    p.dab("leafy-4", "f-c4-low", "green", 3, (-0.46, 0.69, 0.43), (0.281, 0.436, 0.294))
    p.dab("mophead-4", "f-c4-top", "lilac", 5, (-0.49, 1.25, 0.48), (0.236, 0.22, 0.236))
    p.dab("leafy-5", "f-c5-low", "leaf", 3, (-0.66, 0.66, 0.05), (0.281, 0.436, 0.294))
    p.dab("mophead-5", "f-c5-top", "blue", 5, (-0.7, 1.17, 0.07), (0.256, 0.222, 0.246))
    p.dab("leafy-6", "f-c6-low", "green", 3, (-0.54, 0.7, -0.34), (0.281, 0.436, 0.294))
    p.dab("mophead-6", "f-c6-top", "rose", 5, (-0.52, 1.25, -0.4), (0.244, 0.212, 0.24))
    p.dab("leafy-7", "f-c7-low", "leaf", 3, (-0.18, 0.65, -0.67), (0.281, 0.436, 0.294))
    p.dab("mophead-7", "f-c7-top", "lilac", 5, (-0.18, 1.17, -0.7), (0.244, 0.222, 0.242))
    p.dab("leafy-8", "f-c8-low", "green", 3, (0.28, 0.67, -0.62), (0.281, 0.436, 0.294))
    p.dab("mophead-8", "f-c8-top", "blue", 5, (0.3, 1.22, -0.58), (0.236, 0.219, 0.236))
    p.dab("leafy-9", "f-c9-low", "leaf", 3, (0.58, 0.72, -0.31), (0.281, 0.436, 0.294))
    p.dab("mophead-9", "f-c9-top", "rose", 5, (0.61, 1.27, -0.28), (0.243, 0.216, 0.237))


def scale500(p):
    p.cloud("stool", "root-plate", "wood", 1, (0, 0, 0, 0.16, 0.15), (0.02, 0.16, 0.01, 0.115, 0.1), (0.03, 0.42, 0.015, 0.07, 0.07))
    p.cloud("mound", "f-core", "green", 2, (0.02, 0.11, 0.015, 0.32, 0.32), (-0.03, 0.27, 0.03, 0.7, 0.68), (0.02, 0.64, -0.02, 0.83, 0.84), (0.01, 1.04, 0.02, 0.66, 0.68), (0.04, 1.22, 0.02, 0.38, 0.38))
    p.dab("central", "f-c0-top", "lilac", 5, (0.08, 1.4, 0.03), (0.26, 0.195, 0.257))
    p.dab("leafy-1", "f-c1-low", "leaf", 3, (0.62, 0.71, 0.09), (0.289, 0.445, 0.301))
    p.dab("mophead-1", "f-c1-top", "blue", 5, (0.69, 1.16, 0.16), (0.254, 0.238, 0.234))
    p.dab("leafy-2", "f-c2-low", "green", 3, (0.36, 0.73, 0.47), (0.289, 0.445, 0.301))
    p.dab("mophead-2", "f-c2-top", "rose", 5, (0.36, 1.27, 0.55), (0.244, 0.218, 0.249))
    p.dab("leafy-3", "f-c3-low", "leaf", 3, (-0.07, 0.68, 0.66), (0.289, 0.445, 0.301))
    p.dab("mophead-3", "f-c3-top", "blue", 5, (-0.09, 1.19, 0.7), (0.254, 0.238, 0.251))
    p.dab("leafy-4", "f-c4-low", "green", 3, (-0.46, 0.69, 0.43), (0.289, 0.445, 0.301))
    p.dab("mophead-4", "f-c4-top", "lilac", 5, (-0.49, 1.25, 0.48), (0.244, 0.226, 0.244))
    p.dab("leafy-5", "f-c5-low", "leaf", 3, (-0.66, 0.66, 0.05), (0.289, 0.445, 0.301))
    p.dab("mophead-5", "f-c5-top", "blue", 5, (-0.7, 1.17, 0.07), (0.264, 0.228, 0.254))
    p.dab("leafy-6", "f-c6-low", "green", 3, (-0.54, 0.7, -0.34), (0.289, 0.445, 0.301))
    p.dab("mophead-6", "f-c6-top", "rose", 5, (-0.52, 1.25, -0.4), (0.252, 0.218, 0.248))
    p.dab("leafy-7", "f-c7-low", "leaf", 3, (-0.18, 0.65, -0.67), (0.289, 0.445, 0.301))
    p.dab("mophead-7", "f-c7-top", "lilac", 5, (-0.18, 1.17, -0.7), (0.252, 0.228, 0.25))
    p.dab("leafy-8", "f-c8-low", "green", 3, (0.28, 0.67, -0.62), (0.289, 0.445, 0.301))
    p.dab("mophead-8", "f-c8-top", "blue", 5, (0.3, 1.22, -0.58), (0.244, 0.225, 0.244))
    p.dab("leafy-9", "f-c9-low", "leaf", 3, (0.58, 0.72, -0.31), (0.289, 0.445, 0.301))
    p.dab("mophead-9", "f-c9-top", "rose", 5, (0.61, 1.27, -0.28), (0.251, 0.222, 0.245))


draw("hydrangea", "root-plate", PALETTE, [["Rose and blue mopheads sit above a rounded skirt of big leaves","Rosafarbene und blaue Blütenbälle sitzen über einem runden Saum großer Blätter"],["Low arching canes bring the outer flower heads below the centre","Bogenförmige Triebe tragen die äußeren Blütenköpfe unterhalb der Mitte"]], [
    (50, scale50, [0,0,0.75,0.73,0.012], ["Small petal blooms surround the mopheads","Kleine Blütenflecken umgeben die Blütenbälle"], ["Individual sepals merge into round flower washes","Einzelne Kelchblätter gehen in runden Blütenlasuren auf"]),
    (100, scale100, [0,0,0.73,0.71,0.012], ["Light glints mark selected flower heads","Helle Flecken markieren einzelne Blütenköpfe"], ["Individual sepals merge into round flower washes","Einzelne Kelchblätter gehen in runden Blütenlasuren auf"]),
    (200, scale200, [0,0,0.71,0.69,0.012], ["Ten rounded heads rise above the mound","Zehn runde Köpfe steigen über den Hügel"], ["Individual sepals merge into round flower washes","Einzelne Kelchblätter gehen in runden Blütenlasuren auf"]),
    (500, scale500, [0,0,0.69,0.67,0.012], ["Broad pink and blue touches outline the shrub","Breite rosa und blaue Tupfer zeichnen den Strauch"], ["Individual sepals merge into round flower washes","Einzelne Kelchblätter gehen in runden Blütenlasuren auf"]),
])
