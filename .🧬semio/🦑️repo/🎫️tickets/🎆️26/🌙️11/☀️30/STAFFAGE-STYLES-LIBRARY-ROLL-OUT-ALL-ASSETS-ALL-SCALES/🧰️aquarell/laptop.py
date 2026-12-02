"""🎨 A thin aluminium notebook opens on its rear hinge"""
from garden import draw

PALETTE = {
    "alloy": ("alu-anodised", "shadow-blue", .78),
    "keys": ("keycap-plastic", "sepia", .78),
    "display": ("display-glass", "ultramarine-pale", .77),
    "feet": ("rubber-foot", "neutral-tint", .8),
}


def scale50(p):
    p.dab("rubber-foot-rearr", "base", "feet", 1, (-0.088, 0.003, -0.128), (0.009, 0.0013, 0.009))
    p.dab("rubber-foot-rearl", "base", "feet", 1, (-0.088, 0.003, 0.128), (0.009, 0.0013, 0.009))
    p.dab("rubber-foot-frontr", "base", "feet", 1, (0.088, 0.003, -0.128), (0.009, 0.0013, 0.009))
    p.dab("rubber-foot-frontl", "base", "feet", 1, (0.088, 0.003, 0.128), (0.009, 0.0013, 0.009))
    p.cloud("keyboard-deck", "base", "alloy", 3, (0, 0.004, 0, 0.109, 0.1565, 16), (0, 0.013, 0, 0.109, 0.1565, 16))
    p.cloud("keys-0", "base", "keys", 4, (-0.07467, 0.013, 0, 0.00533, 0.142, 16), (-0.07467, 0.0137, 0, 0.00533, 0.142, 16))
    p.cloud("keys-1", "base", "keys", 4, (-0.05967, 0.013, 0, 0.00533, 0.142, 16), (-0.05967, 0.0137, 0, 0.00533, 0.142, 16))
    p.cloud("keys-2", "base", "keys", 4, (-0.04467, 0.013, 0, 0.00533, 0.142, 16), (-0.04467, 0.0137, 0, 0.00533, 0.142, 16))
    p.cloud("keys-3", "base", "keys", 4, (-0.02967, 0.013, 0, 0.00533, 0.142, 16), (-0.02967, 0.0137, 0, 0.00533, 0.142, 16))
    p.cloud("keys-4", "base", "keys", 4, (-0.01467, 0.013, 0, 0.00533, 0.142, 16), (-0.01467, 0.0137, 0, 0.00533, 0.142, 16))
    p.cloud("keys-5", "base", "keys", 4, (0.00033, 0.013, 0, 0.00533, 0.142, 16), (0.00033, 0.0137, 0, 0.00533, 0.142, 16))
    p.cloud("touchpad", "base", "display", 4, (0.0585, 0.013, 0, 0.0315, 0.057, 16), (0.0585, 0.0136, 0, 0.0315, 0.057, 16))
    p.cloud("display-shell", "lid", "alloy", 6, (0, 0.014, 0, 0.1085, 0.1565, 16), (0, 0.019, 0, 0.1085, 0.1565, 16))
    p.cloud("screen", "lid", "display", 7, (-0.0005, 0.0134, 0, 0.0995, 0.148, 16), (-0.0005, 0.0141, 0, 0.0995, 0.148, 16))


def scale100(p):
    p.dab("rubber-foot-rearr", "base", "feet", 1, (-0.088, 0.003, -0.128), (0.009, 0.0013, 0.009))
    p.dab("rubber-foot-rearl", "base", "feet", 1, (-0.088, 0.003, 0.128), (0.009, 0.0013, 0.009))
    p.dab("rubber-foot-frontr", "base", "feet", 1, (0.088, 0.003, -0.128), (0.009, 0.0013, 0.009))
    p.dab("rubber-foot-frontl", "base", "feet", 1, (0.088, 0.003, 0.128), (0.009, 0.0013, 0.009))
    p.cloud("keyboard-deck", "base", "alloy", 3, (0, 0.004, 0, 0.109, 0.1565, 16), (0, 0.013, 0, 0.109, 0.1565, 16))
    p.cloud("keys-0", "base", "keys", 4, (-0.0736, 0.013, 0, 0.0064, 0.142, 16), (-0.0736, 0.0137, 0, 0.0064, 0.142, 16))
    p.cloud("keys-1", "base", "keys", 4, (-0.0556, 0.013, 0, 0.0064, 0.142, 16), (-0.0556, 0.0137, 0, 0.0064, 0.142, 16))
    p.cloud("keys-2", "base", "keys", 4, (-0.0376, 0.013, 0, 0.0064, 0.142, 16), (-0.0376, 0.0137, 0, 0.0064, 0.142, 16))
    p.cloud("keys-3", "base", "keys", 4, (-0.0196, 0.013, 0, 0.0064, 0.142, 16), (-0.0196, 0.0137, 0, 0.0064, 0.142, 16))
    p.cloud("keys-4", "base", "keys", 4, (-0.0016, 0.013, 0, 0.0064, 0.142, 16), (-0.0016, 0.0137, 0, 0.0064, 0.142, 16))
    p.cloud("touchpad", "base", "display", 4, (0.0585, 0.013, 0, 0.0315, 0.057, 16), (0.0585, 0.0136, 0, 0.0315, 0.057, 16))
    p.cloud("display-shell", "lid", "alloy", 6, (0, 0.014, 0, 0.1085, 0.1565, 16), (0, 0.019, 0, 0.1085, 0.1565, 16))
    p.cloud("screen", "lid", "display", 7, (-0.0005, 0.0134, 0, 0.0995, 0.148, 16), (-0.0005, 0.0141, 0, 0.0995, 0.148, 16))


def scale200(p):
    p.dab("rubber-foot-rearr", "base", "feet", 1, (-0.088, 0.003, -0.128), (0.009, 0.0013, 0.009))
    p.dab("rubber-foot-rearl", "base", "feet", 1, (-0.088, 0.003, 0.128), (0.009, 0.0013, 0.009))
    p.dab("rubber-foot-frontr", "base", "feet", 1, (0.088, 0.003, -0.128), (0.009, 0.0013, 0.009))
    p.dab("rubber-foot-frontl", "base", "feet", 1, (0.088, 0.003, 0.128), (0.009, 0.0013, 0.009))
    p.cloud("keyboard-deck", "base", "alloy", 3, (0, 0.004, 0, 0.109, 0.1565, 16), (0, 0.013, 0, 0.109, 0.1565, 16))
    p.cloud("keys-0", "base", "keys", 4, (-0.072, 0.013, 0, 0.008, 0.142, 16), (-0.072, 0.0137, 0, 0.008, 0.142, 16))
    p.cloud("keys-1", "base", "keys", 4, (-0.0495, 0.013, 0, 0.008, 0.142, 16), (-0.0495, 0.0137, 0, 0.008, 0.142, 16))
    p.cloud("keys-2", "base", "keys", 4, (-0.027, 0.013, 0, 0.008, 0.142, 16), (-0.027, 0.0137, 0, 0.008, 0.142, 16))
    p.cloud("keys-3", "base", "keys", 4, (-0.0045, 0.013, 0, 0.008, 0.142, 16), (-0.0045, 0.0137, 0, 0.008, 0.142, 16))
    p.cloud("touchpad", "base", "display", 4, (0.0585, 0.013, 0, 0.0315, 0.057, 16), (0.0585, 0.0136, 0, 0.0315, 0.057, 16))
    p.cloud("display-shell", "lid", "alloy", 6, (0, 0.014, 0, 0.1085, 0.1565, 16), (0, 0.019, 0, 0.1085, 0.1565, 16))
    p.cloud("screen", "lid", "display", 7, (-0.0005, 0.0134, 0, 0.0995, 0.148, 16), (-0.0005, 0.0141, 0, 0.0995, 0.148, 16))


def scale500(p):
    p.dab("rubber-foot-rearr", "base", "feet", 1, (-0.088, 0.003, -0.128), (0.009, 0.0013, 0.009))
    p.dab("rubber-foot-rearl", "base", "feet", 1, (-0.088, 0.003, 0.128), (0.009, 0.0013, 0.009))
    p.dab("rubber-foot-frontr", "base", "feet", 1, (0.088, 0.003, -0.128), (0.009, 0.0013, 0.009))
    p.dab("rubber-foot-frontl", "base", "feet", 1, (0.088, 0.003, 0.128), (0.009, 0.0013, 0.009))
    p.cloud("keyboard-deck", "base", "alloy", 3, (0, 0.004, 0, 0.109, 0.1565, 16), (0, 0.013, 0, 0.109, 0.1565, 16))
    p.cloud("keys-0", "base", "keys", 4, (-0.06933, 0.013, 0, 0.01067, 0.142, 16), (-0.06933, 0.0137, 0, 0.01067, 0.142, 16))
    p.cloud("keys-1", "base", "keys", 4, (-0.03933, 0.013, 0, 0.01067, 0.142, 16), (-0.03933, 0.0137, 0, 0.01067, 0.142, 16))
    p.cloud("keys-2", "base", "keys", 4, (-0.00933, 0.013, 0, 0.01067, 0.142, 16), (-0.00933, 0.0137, 0, 0.01067, 0.142, 16))
    p.cloud("touchpad", "base", "display", 4, (0.0585, 0.013, 0, 0.0315, 0.057, 16), (0.0585, 0.0136, 0, 0.0315, 0.057, 16))
    p.cloud("display-shell", "lid", "alloy", 6, (0, 0.014, 0, 0.1085, 0.1565, 16), (0, 0.019, 0, 0.1085, 0.1565, 16))
    p.cloud("screen", "lid", "display", 7, (-0.0005, 0.0134, 0, 0.0995, 0.148, 16), (-0.0005, 0.0141, 0, 0.0995, 0.148, 16))


draw("🔌️appliances/laptop", "base", PALETTE, [["A thin aluminium notebook opens on its rear hinge","Ein flaches Aluminium-Notebook öffnet sich am hinteren Scharnier"],["A broad screen sits above a recessed keyboard","Ein breites Display steht über einem eingelassenen Tastenfeld"]], [
    (50, scale50, [0,0,0.101,0.148,0.001], ["Separate key rows line the deck","Getrennte Tastenreihen gliedern die Basis"], ["Small legends merge into dark rows","Kleine Beschriftungen gehen in dunklen Reihen auf"]),
    (100, scale100, [0,0,0.101,0.148,0.001], ["The trackpad sits in front of the keys","Das Trackpad liegt vor den Tasten"], ["Small legends merge into dark rows","Kleine Beschriftungen gehen in dunklen Reihen auf"]),
    (200, scale200, [0,0,0.101,0.148,0.001], ["A broad screen sits above a recessed keyboard","Ein breites Display steht über einem eingelassenen Tastenfeld"], ["Small legends merge into dark rows","Kleine Beschriftungen gehen in dunklen Reihen auf"]),
    (500, scale500, [0,0,0.101,0.148,0.001], ["A thin aluminium notebook opens on its rear hinge","Ein flaches Aluminium-Notebook öffnet sich am hinteren Scharnier"], ["Small legends merge into dark rows","Kleine Beschriftungen gehen in dunklen Reihen auf"]),
])
