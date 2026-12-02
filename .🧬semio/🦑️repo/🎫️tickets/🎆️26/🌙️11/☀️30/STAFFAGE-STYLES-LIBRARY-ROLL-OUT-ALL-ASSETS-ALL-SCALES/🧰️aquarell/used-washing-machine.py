"""🎨 A worn front-loading washer sits on a half pallet"""
from garden import draw

PALETTE = {
    "wd": ("pallet-softwood", "yellow-ochre-pale", .8),
    "coat": ("enamelled-steel-aged", "paper", .8),
    "trim": ("abs-aged", "neutral-tint-pale", .8),
    "rim": ("abs-chrome-worn", "neutral-tint", .8),
    "glass": ("door-glass", "shadow-blue", .8),
    "ss": ("stainless-steel", "neutral-tint-pale", .8),
}


def scale50(p):
    p.cloud("skid275", "pallet", "wd", 1, (0, 0, -0.25, 0.4, 0.048, 16), (0, 0.122, -0.25, 0.4, 0.048, 16))
    p.cloud("skid300", "pallet", "wd", 1, (0, 0, 0, 0.4, 0.048, 16), (0, 0.122, 0, 0.4, 0.048, 16))
    p.cloud("skid325", "pallet", "wd", 1, (0, 0, 0.25, 0.4, 0.048, 16), (0, 0.122, 0.25, 0.4, 0.048, 16))
    p.cloud("slat50", "pallet", "wd", 2, (0, 0.122, -0.25, 0.4, 0.05, 16), (0, 0.144, -0.25, 0.4, 0.05, 16))
    p.cloud("slat175", "pallet", "wd", 2, (0, 0.122, -0.125, 0.4, 0.05, 16), (0, 0.144, -0.125, 0.4, 0.05, 16))
    p.cloud("slat300", "pallet", "wd", 2, (0, 0.122, 0, 0.4, 0.05, 16), (0, 0.144, 0, 0.4, 0.05, 16))
    p.cloud("slat425", "pallet", "wd", 2, (0, 0.122, 0.125, 0.4, 0.05, 16), (0, 0.144, 0.125, 0.4, 0.05, 16))
    p.cloud("slat550", "pallet", "wd", 2, (0, 0.122, 0.25, 0.4, 0.05, 16), (0, 0.144, 0.25, 0.4, 0.05, 16))
    p.cloud("feet", "cabinet", "rim", 3, (-0.0075, 0.144, 0, 0.2375, 0.26, 16), (-0.0075, 0.171, 0, 0.2375, 0.26, 16))
    p.cloud("enamel-shell", "cabinet", "coat", 4, (-0.0255, 0.17, 0, 0.2745, 0.298, 16), (-0.0255, 0.969, 0, 0.2745, 0.298, 16))
    p.cloud("worktop", "cabinet", "coat", 6, (-0.0175, 0.969, 0, 0.2825, 0.3, 16), (-0.0175, 0.994, 0, 0.2825, 0.3, 16))
    p.dab("drum", "drum", "ss", 3.5, (0.056, 0.624, 0), (0.156, 0.231, 0.232))
    p.dab("chrome-door", "door", "rim", 6, (0.271, 0.625, 0), (0.021, 0.17, 0.17))
    p.dab("porthole", "door", "glass", 7, (0.29, 0.625, 0), (0.006, 0.125, 0.125))
    p.cloud("fascia", "cabinet", "trim", 6, (0.255, 0.865, 0, 0.01, 0.29, 16), (0.255, 0.969, 0, 0.01, 0.29, 16))
    p.cloud("dispenser", "cabinet", "coat", 7, (0.27, 0.875, -0.185, 0.005, 0.1, 16), (0.27, 0.955, -0.185, 0.005, 0.1, 16))
    p.dab("dial", "cabinet", "trim", 7, (0.278, 0.915, 0.18), (0.014, 0.031, 0.031))
    p.cloud("display", "cabinet", "glass", 7, (0.2665, 0.9, 0.028, 0.0015, 0.054, 16), (0.2665, 0.937, 0.028, 0.0015, 0.054, 16))
    p.cloud("pull", "door", "trim", 8, (0.2885, 0.61, 0.1655, 0.0095, 0.0175, 16), (0.2885, 0.654, 0.1655, 0.0095, 0.0175, 16))
    p.cloud("drawer-grip", "cabinet", "rim", 8, (0.2755, 0.925, -0.1845, 0.0015, 0.0675, 16), (0.2755, 0.934, -0.1845, 0.0015, 0.0675, 16))


def scale100(p):
    p.cloud("skid275", "pallet", "wd", 1, (0, 0, -0.25, 0.4, 0.048, 16), (0, 0.122, -0.25, 0.4, 0.048, 16))
    p.cloud("skid300", "pallet", "wd", 1, (0, 0, 0, 0.4, 0.048, 16), (0, 0.122, 0, 0.4, 0.048, 16))
    p.cloud("skid325", "pallet", "wd", 1, (0, 0, 0.25, 0.4, 0.048, 16), (0, 0.122, 0.25, 0.4, 0.048, 16))
    p.cloud("slat50", "pallet", "wd", 2, (0, 0.122, -0.25, 0.4, 0.05, 16), (0, 0.144, -0.25, 0.4, 0.05, 16))
    p.cloud("slat175", "pallet", "wd", 2, (0, 0.122, -0.125, 0.4, 0.05, 16), (0, 0.144, -0.125, 0.4, 0.05, 16))
    p.cloud("slat300", "pallet", "wd", 2, (0, 0.122, 0, 0.4, 0.05, 16), (0, 0.144, 0, 0.4, 0.05, 16))
    p.cloud("slat425", "pallet", "wd", 2, (0, 0.122, 0.125, 0.4, 0.05, 16), (0, 0.144, 0.125, 0.4, 0.05, 16))
    p.cloud("slat550", "pallet", "wd", 2, (0, 0.122, 0.25, 0.4, 0.05, 16), (0, 0.144, 0.25, 0.4, 0.05, 16))
    p.cloud("feet", "cabinet", "rim", 3, (-0.0075, 0.144, 0, 0.2375, 0.26, 16), (-0.0075, 0.171, 0, 0.2375, 0.26, 16))
    p.cloud("enamel-shell", "cabinet", "coat", 4, (-0.0255, 0.17, 0, 0.2745, 0.298, 16), (-0.0255, 0.969, 0, 0.2745, 0.298, 16))
    p.cloud("worktop", "cabinet", "coat", 6, (-0.0175, 0.969, 0, 0.2825, 0.3, 16), (-0.0175, 0.994, 0, 0.2825, 0.3, 16))
    p.dab("drum", "drum", "ss", 3.5, (0.056, 0.624, 0), (0.156, 0.231, 0.232))
    p.dab("chrome-door", "door", "rim", 6, (0.271, 0.625, 0), (0.021, 0.17, 0.17))
    p.dab("porthole", "door", "glass", 7, (0.29, 0.625, 0), (0.006, 0.125, 0.125))
    p.cloud("fascia", "cabinet", "trim", 6, (0.255, 0.865, 0, 0.01, 0.29, 16), (0.255, 0.969, 0, 0.01, 0.29, 16))
    p.cloud("dispenser", "cabinet", "coat", 7, (0.27, 0.875, -0.185, 0.005, 0.1, 16), (0.27, 0.955, -0.185, 0.005, 0.1, 16))
    p.dab("dial", "cabinet", "trim", 7, (0.278, 0.915, 0.18), (0.014, 0.031, 0.031))
    p.cloud("display", "cabinet", "glass", 7, (0.2665, 0.9, 0.028, 0.0015, 0.054, 16), (0.2665, 0.937, 0.028, 0.0015, 0.054, 16))
    p.cloud("pull", "door", "trim", 8, (0.2885, 0.61, 0.1655, 0.0095, 0.0175, 16), (0.2885, 0.654, 0.1655, 0.0095, 0.0175, 16))


def scale200(p):
    p.cloud("skid275", "pallet", "wd", 1, (0, 0, -0.25, 0.4, 0.048, 16), (0, 0.122, -0.25, 0.4, 0.048, 16))
    p.cloud("skid300", "pallet", "wd", 1, (0, 0, 0, 0.4, 0.048, 16), (0, 0.122, 0, 0.4, 0.048, 16))
    p.cloud("skid325", "pallet", "wd", 1, (0, 0, 0.25, 0.4, 0.048, 16), (0, 0.122, 0.25, 0.4, 0.048, 16))
    p.cloud("slat50", "pallet", "wd", 2, (0, 0.122, -0.25, 0.4, 0.05, 16), (0, 0.144, -0.25, 0.4, 0.05, 16))
    p.cloud("slat175", "pallet", "wd", 2, (0, 0.122, -0.125, 0.4, 0.05, 16), (0, 0.144, -0.125, 0.4, 0.05, 16))
    p.cloud("slat300", "pallet", "wd", 2, (0, 0.122, 0, 0.4, 0.05, 16), (0, 0.144, 0, 0.4, 0.05, 16))
    p.cloud("slat425", "pallet", "wd", 2, (0, 0.122, 0.125, 0.4, 0.05, 16), (0, 0.144, 0.125, 0.4, 0.05, 16))
    p.cloud("slat550", "pallet", "wd", 2, (0, 0.122, 0.25, 0.4, 0.05, 16), (0, 0.144, 0.25, 0.4, 0.05, 16))
    p.cloud("feet", "cabinet", "rim", 3, (-0.0075, 0.144, 0, 0.2375, 0.26, 16), (-0.0075, 0.171, 0, 0.2375, 0.26, 16))
    p.cloud("enamel-shell", "cabinet", "coat", 4, (-0.0255, 0.17, 0, 0.2745, 0.298, 16), (-0.0255, 0.969, 0, 0.2745, 0.298, 16))
    p.cloud("worktop", "cabinet", "coat", 6, (-0.0175, 0.969, 0, 0.2825, 0.3, 16), (-0.0175, 0.994, 0, 0.2825, 0.3, 16))
    p.dab("drum", "drum", "ss", 3.5, (0.056, 0.624, 0), (0.156, 0.231, 0.232))
    p.dab("chrome-door", "door", "rim", 6, (0.271, 0.625, 0), (0.021, 0.17, 0.17))
    p.dab("porthole", "door", "glass", 7, (0.29, 0.625, 0), (0.006, 0.125, 0.125))
    p.cloud("fascia", "cabinet", "trim", 6, (0.255, 0.865, 0, 0.01, 0.29, 16), (0.255, 0.969, 0, 0.01, 0.29, 16))
    p.cloud("dispenser", "cabinet", "coat", 7, (0.27, 0.875, -0.185, 0.005, 0.1, 16), (0.27, 0.955, -0.185, 0.005, 0.1, 16))
    p.dab("dial", "cabinet", "trim", 7, (0.278, 0.915, 0.18), (0.014, 0.031, 0.031))
    p.cloud("display", "cabinet", "glass", 7, (0.2665, 0.9, 0.028, 0.0015, 0.054, 16), (0.2665, 0.937, 0.028, 0.0015, 0.054, 16))


def scale500(p):
    p.cloud("skid275", "pallet", "wd", 1, (0, 0, -0.25, 0.4, 0.048, 16), (0, 0.122, -0.25, 0.4, 0.048, 16))
    p.cloud("skid300", "pallet", "wd", 1, (0, 0, 0, 0.4, 0.048, 16), (0, 0.122, 0, 0.4, 0.048, 16))
    p.cloud("skid325", "pallet", "wd", 1, (0, 0, 0.25, 0.4, 0.048, 16), (0, 0.122, 0.25, 0.4, 0.048, 16))
    p.cloud("slat50", "pallet", "wd", 2, (0, 0.122, -0.25, 0.4, 0.05, 16), (0, 0.144, -0.25, 0.4, 0.05, 16))
    p.cloud("slat175", "pallet", "wd", 2, (0, 0.122, -0.125, 0.4, 0.05, 16), (0, 0.144, -0.125, 0.4, 0.05, 16))
    p.cloud("slat300", "pallet", "wd", 2, (0, 0.122, 0, 0.4, 0.05, 16), (0, 0.144, 0, 0.4, 0.05, 16))
    p.cloud("slat425", "pallet", "wd", 2, (0, 0.122, 0.125, 0.4, 0.05, 16), (0, 0.144, 0.125, 0.4, 0.05, 16))
    p.cloud("slat550", "pallet", "wd", 2, (0, 0.122, 0.25, 0.4, 0.05, 16), (0, 0.144, 0.25, 0.4, 0.05, 16))
    p.cloud("feet", "cabinet", "rim", 3, (-0.0075, 0.144, 0, 0.2375, 0.26, 16), (-0.0075, 0.171, 0, 0.2375, 0.26, 16))
    p.cloud("enamel-shell", "cabinet", "coat", 4, (-0.0255, 0.17, 0, 0.2745, 0.298, 16), (-0.0255, 0.969, 0, 0.2745, 0.298, 16))
    p.cloud("worktop", "cabinet", "coat", 6, (-0.0175, 0.969, 0, 0.2825, 0.3, 16), (-0.0175, 0.994, 0, 0.2825, 0.3, 16))
    p.dab("drum", "drum", "ss", 3.5, (0.056, 0.624, 0), (0.156, 0.231, 0.232))
    p.dab("chrome-door", "door", "rim", 6, (0.271, 0.625, 0), (0.021, 0.17, 0.17))
    p.dab("porthole", "door", "glass", 7, (0.29, 0.625, 0), (0.006, 0.125, 0.125))
    p.cloud("fascia", "cabinet", "trim", 6, (0.255, 0.865, 0, 0.01, 0.29, 16), (0.255, 0.969, 0, 0.01, 0.29, 16))
    p.cloud("dispenser", "cabinet", "coat", 7, (0.27, 0.875, -0.185, 0.005, 0.1, 16), (0.27, 0.955, -0.185, 0.005, 0.1, 16))
    p.dab("dial", "cabinet", "trim", 7, (0.278, 0.915, 0.18), (0.014, 0.031, 0.031))


draw("🔌️appliances/used-washing-machine", "floor", PALETTE, [["A worn front-loading washer sits on a half pallet","Ein gebrauchter Frontlader steht auf einer Halbpalette"],["The circular door frames the stainless steel drum","Die runde Tür rahmt die Edelstahltrommel"]], [
    (50, scale50, [0,0,0.4,0.3,0.004], ["Drawer and programme dial","Schublade und Programmknopf"], ["Drum perforations become a grouped wash","Trommellöcher gehen in einer Lasur auf"]),
    (100, scale100, [0,0,0.4,0.3,0.004], ["A glazed door on its hinge","Eine verglaste Tür am Scharnier"], ["Drum perforations become a grouped wash","Trommellöcher gehen in einer Lasur auf"]),
    (200, scale200, [0,0,0.4,0.3,0.004], ["Bright circle in the drum","Heller Kreis in der Trommel"], ["Drum perforations become a grouped wash","Trommellöcher gehen in einer Lasur auf"]),
    (500, scale500, [0,0,0.4,0.3,0.004], ["Circular porthole above the slats","Rundes Bullauge über den Latten"], ["Drum perforations become a grouped wash","Trommellöcher gehen in einer Lasur auf"]),
])
