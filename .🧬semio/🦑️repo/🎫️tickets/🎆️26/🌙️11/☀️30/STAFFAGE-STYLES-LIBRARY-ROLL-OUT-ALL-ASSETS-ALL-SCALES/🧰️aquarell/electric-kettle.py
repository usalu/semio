"""🎨 A stainless jug kettle leans toward a short spout"""
from garden import draw

PALETTE = {
    "steel": ("stainless", "shadow-blue", .77),
    "dark": ("pp-plastic", "neutral-tint", .84),
    "water": ("water", "ultramarine-pale", .69),
}


def scale50(p):
    p.cloud("power-base", "base", "dark", 2, (0, 0, 0, 0.082, 0.082), (0, 0.008, 0, 0.089, 0.089), (0, 0.027, 0, 0.082, 0.082))
    p.cloud("stainless-jug", "body", "steel", 4, (0, 0.026, 0, 0.072, 0.077), (-0.002, 0.063, 0, 0.08, 0.085), (-0.004, 0.151, 0, 0.078, 0.081), (-0.005, 0.203, 0, 0.063, 0.071))
    p.cloud("pouring-lip", "body", "steel", 5, (-0.063, 0.163, 0, 0.013, 0.039), (-0.075, 0.193, 0, 0.017, 0.041), (-0.082, 0.208, 0, 0.015, 0.04))
    p.cloud("kettle-lid", "lid", "dark", 6, (-0.005, 0.202, 0, 0.064, 0.071), (-0.003, 0.216, 0, 0.058, 0.063), (-0.001, 0.223, 0, 0.028, 0.03))
    p.branch("loop-handle", "handle", "dark", 5, (0.057, 0.193, 0, 0.012), (0.099, 0.19, 0, 0.014), (0.115, 0.168, 0, 0.013), (0.118, 0.104, 0, 0.014), (0.103, 0.068, 0, 0.013), (0.071, 0.055, 0, 0.012))
    p.branch("switch-paddle", "switch", "dark", 7, (0.112, 0.1, 0, 0.007), (0.132, 0.107, 0, 0.006))
    p.dab("water-gauge", "body", "water", 6, (0.019, 0.111, -0.081), (0.008, 0.044, 0.002))


def scale100(p):
    p.cloud("power-base", "base", "dark", 2, (0, 0, 0, 0.082, 0.082), (0, 0.008, 0, 0.089, 0.089), (0, 0.027, 0, 0.082, 0.082))
    p.cloud("stainless-jug", "body", "steel", 4, (0, 0.026, 0, 0.072, 0.077), (-0.002, 0.063, 0, 0.08, 0.085), (-0.004, 0.151, 0, 0.078, 0.081), (-0.005, 0.203, 0, 0.063, 0.071))
    p.cloud("pouring-lip", "body", "steel", 5, (-0.063, 0.163, 0, 0.013, 0.039), (-0.075, 0.193, 0, 0.017, 0.041), (-0.082, 0.208, 0, 0.015, 0.04))
    p.cloud("kettle-lid", "lid", "dark", 6, (-0.005, 0.202, 0, 0.064, 0.071), (-0.003, 0.216, 0, 0.058, 0.063), (-0.001, 0.223, 0, 0.028, 0.03))
    p.branch("loop-handle", "handle", "dark", 5, (0.057, 0.193, 0, 0.012), (0.099, 0.19, 0, 0.014), (0.115, 0.168, 0, 0.013), (0.118, 0.104, 0, 0.014), (0.103, 0.068, 0, 0.013), (0.071, 0.055, 0, 0.012))
    p.branch("switch-paddle", "switch", "dark", 7, (0.112, 0.1, 0, 0.007), (0.132, 0.107, 0, 0.006))
    p.dab("water-gauge", "body", "water", 6, (0.019, 0.111, -0.081), (0.008, 0.044, 0.002))


def scale200(p):
    p.cloud("power-base", "base", "dark", 2, (0, 0, 0, 0.082, 0.082), (0, 0.008, 0, 0.089, 0.089), (0, 0.027, 0, 0.082, 0.082))
    p.cloud("stainless-jug", "body", "steel", 4, (0, 0.026, 0, 0.072, 0.077), (-0.002, 0.063, 0, 0.08, 0.085), (-0.004, 0.151, 0, 0.078, 0.081), (-0.005, 0.203, 0, 0.063, 0.071))
    p.cloud("pouring-lip", "body", "steel", 5, (-0.063, 0.163, 0, 0.013, 0.039), (-0.075, 0.193, 0, 0.017, 0.041), (-0.082, 0.208, 0, 0.015, 0.04))
    p.cloud("kettle-lid", "lid", "dark", 6, (-0.005, 0.202, 0, 0.064, 0.071), (-0.003, 0.216, 0, 0.058, 0.063), (-0.001, 0.223, 0, 0.028, 0.03))
    p.branch("loop-handle", "handle", "dark", 5, (0.057, 0.193, 0, 0.012), (0.099, 0.19, 0, 0.014), (0.115, 0.168, 0, 0.013), (0.118, 0.104, 0, 0.014), (0.103, 0.068, 0, 0.013), (0.071, 0.055, 0, 0.012))
    p.branch("switch-paddle", "switch", "dark", 7, (0.112, 0.1, 0, 0.007), (0.132, 0.107, 0, 0.006))


def scale500(p):
    p.cloud("power-base", "base", "dark", 2, (0, 0, 0, 0.082, 0.082), (0, 0.008, 0, 0.089, 0.089), (0, 0.027, 0, 0.082, 0.082))
    p.cloud("stainless-jug", "body", "steel", 4, (0, 0.026, 0, 0.072, 0.077), (-0.002, 0.063, 0, 0.08, 0.085), (-0.004, 0.151, 0, 0.078, 0.081), (-0.005, 0.203, 0, 0.063, 0.071))
    p.cloud("pouring-lip", "body", "steel", 5, (-0.063, 0.163, 0, 0.013, 0.039), (-0.075, 0.193, 0, 0.017, 0.041), (-0.082, 0.208, 0, 0.015, 0.04))
    p.cloud("kettle-lid", "lid", "dark", 6, (-0.005, 0.202, 0, 0.064, 0.071), (-0.003, 0.216, 0, 0.058, 0.063), (-0.001, 0.223, 0, 0.028, 0.03))
    p.branch("loop-handle", "handle", "dark", 5, (0.057, 0.193, 0, 0.012), (0.099, 0.19, 0, 0.014), (0.115, 0.168, 0, 0.013), (0.118, 0.104, 0, 0.014), (0.103, 0.068, 0, 0.013), (0.071, 0.055, 0, 0.012))
    p.branch("switch-paddle", "switch", "dark", 7, (0.112, 0.1, 0, 0.007), (0.132, 0.107, 0, 0.006))


draw("🔌️appliances/electric-kettle", "base", PALETTE, [["A stainless jug kettle leans toward a short spout","Ein Edelstahlkocher neigt sich zu einem kurzen Ausguss"],["A rounded handle clears the tall jug wall","Ein gerundeter Griff steht von der hohen Kannenwand ab"]], [
    (50, scale50, [0.013,0,0.104,0.082,0.002], ["A dark lid sits inside the rim","Ein dunkler Deckel liegt im Rand"], ["Small polish marks dissolve into the metal wash","Kleine Polierspuren gehen in der Metalllasur auf"]),
    (100, scale100, [0.013,0,0.104,0.082,0.002], ["The power base lies below the jug","Die Kontaktbasis liegt unter der Kanne"], ["Small polish marks dissolve into the metal wash","Kleine Polierspuren gehen in der Metalllasur auf"]),
    (200, scale200, [0.013,0,0.104,0.082,0.002], ["A rounded handle clears the tall jug wall","Ein gerundeter Griff steht von der hohen Kannenwand ab"], ["Small polish marks dissolve into the metal wash","Kleine Polierspuren gehen in der Metalllasur auf"]),
    (500, scale500, [0.013,0,0.104,0.082,0.002], ["A stainless jug kettle leans toward a short spout","Ein Edelstahlkocher neigt sich zu einem kurzen Ausguss"], ["Small polish marks dissolve into the metal wash","Kleine Polierspuren gehen in der Metalllasur auf"]),
])
