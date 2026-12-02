"""🎨 A white enamel pendant hangs on a textile cord"""
from garden import draw

PALETTE = {
    "shade": ("enamel-white", "paper", .94),
    "brass": ("brass-lacquered", "yellow-ochre", .82),
    "bulb": ("bulb-glass", "yellow-ochre-pale", .77),
    "cord": ("textile-cord", "sepia", .79),
    "rose": ("rose-polymer", "shadow-blue", .72),
}


def scale50(p):
    p.cloud("rose", "rose", "rose", 2, (0, 0.77, 0, 0.023, 0.023), (0, 0.791, 0, 0.045, 0.045), (0, 0.8, 0, 0.046, 0.046))
    p.branch("textile-drop", "cord", "cord", 3, (0, 0.776, 0, 0.003), (0, 0.176, 0, 0.003))
    p.cloud("lamp-holder", "holder", "brass", 4, (0, 0.103, 0, 0.018, 0.018), (0, 0.161, 0, 0.019, 0.019), (0, 0.179, 0, 0.011, 0.011))
    p.cloud("enamel-dome", "shade", "shade", 5, (0, 0.018, 0, 0.132, 0.132), (0, 0.027, 0, 0.133, 0.133), (0, 0.08, 0, 0.098, 0.098), (0, 0.122, 0, 0.061, 0.061), (0, 0.146, 0, 0.023, 0.023))
    p.dab("glowing-lamp", "bulb", "bulb", 4, (0, 0.052, 0), (0.032, 0.052, 0.032))
    p.cloud("brass-lip", "shade", "brass", 6, (0, 0.018, 0, 0.133, 0.133), (0, 0.021, 0, 0.133, 0.133))


def scale100(p):
    p.cloud("rose", "rose", "rose", 2, (0, 0.77, 0, 0.023, 0.023), (0, 0.791, 0, 0.045, 0.045), (0, 0.8, 0, 0.046, 0.046))
    p.branch("textile-drop", "cord", "cord", 3, (0, 0.776, 0, 0.003), (0, 0.176, 0, 0.003))
    p.cloud("lamp-holder", "holder", "brass", 4, (0, 0.103, 0, 0.018, 0.018), (0, 0.161, 0, 0.019, 0.019), (0, 0.179, 0, 0.011, 0.011))
    p.cloud("enamel-dome", "shade", "shade", 5, (0, 0.018, 0, 0.132, 0.132), (0, 0.027, 0, 0.133, 0.133), (0, 0.08, 0, 0.098, 0.098), (0, 0.122, 0, 0.061, 0.061), (0, 0.146, 0, 0.023, 0.023))
    p.dab("glowing-lamp", "bulb", "bulb", 4, (0, 0.052, 0), (0.032, 0.052, 0.032))
    p.cloud("brass-lip", "shade", "brass", 6, (0, 0.018, 0, 0.133, 0.133), (0, 0.021, 0, 0.133, 0.133))


def scale200(p):
    p.cloud("rose", "rose", "rose", 2, (0, 0.77, 0, 0.023, 0.023), (0, 0.791, 0, 0.045, 0.045), (0, 0.8, 0, 0.046, 0.046))
    p.branch("textile-drop", "cord", "cord", 3, (0, 0.776, 0, 0.003), (0, 0.176, 0, 0.003))
    p.cloud("lamp-holder", "holder", "brass", 4, (0, 0.103, 0, 0.018, 0.018), (0, 0.161, 0, 0.019, 0.019), (0, 0.179, 0, 0.011, 0.011))
    p.cloud("enamel-dome", "shade", "shade", 5, (0, 0.018, 0, 0.132, 0.132), (0, 0.027, 0, 0.133, 0.133), (0, 0.08, 0, 0.098, 0.098), (0, 0.122, 0, 0.061, 0.061), (0, 0.146, 0, 0.023, 0.023))
    p.dab("glowing-lamp", "bulb", "bulb", 4, (0, 0.052, 0), (0.032, 0.052, 0.032))


def scale500(p):
    p.cloud("rose", "rose", "rose", 2, (0, 0.77, 0, 0.023, 0.023), (0, 0.791, 0, 0.045, 0.045), (0, 0.8, 0, 0.046, 0.046))
    p.branch("textile-drop", "cord", "cord", 3, (0, 0.776, 0, 0.003), (0, 0.176, 0, 0.003))
    p.cloud("lamp-holder", "holder", "brass", 4, (0, 0.103, 0, 0.018, 0.018), (0, 0.161, 0, 0.019, 0.019), (0, 0.179, 0, 0.011, 0.011))
    p.cloud("enamel-dome", "shade", "shade", 5, (0, 0.018, 0, 0.132, 0.132), (0, 0.027, 0, 0.133, 0.133), (0, 0.08, 0, 0.098, 0.098), (0, 0.122, 0, 0.061, 0.061), (0, 0.146, 0, 0.023, 0.023))
    p.dab("glowing-lamp", "bulb", "bulb", 4, (0, 0.052, 0), (0.032, 0.052, 0.032))


draw("🔌️appliances/pendant-lamp", "rose", PALETTE, [["A white enamel pendant hangs on a textile cord","Eine weiße Emaillependelleuchte hängt am Textilkabel"],["A brass collar separates the cord from the shade","Ein Messingkragen trennt Kabel und Schirm"]], [
    (50, scale50, [0,0,0.117,0.117,0.002], ["A glowing bulb tip projects below the rim","Eine helle Lampenspitze ragt unter den Rand"], ["Fine braiding merges into the cord wash","Feine Flechtung geht in der Kabellasur auf"]),
    (100, scale100, [0,0,0.117,0.117,0.002], ["A ceiling rose caps the long cord","Ein Baldachin schließt das lange Kabel ab"], ["Fine braiding merges into the cord wash","Feine Flechtung geht in der Kabellasur auf"]),
    (200, scale200, [0,0,0.117,0.117,0.002], ["A brass collar separates the cord from the shade","Ein Messingkragen trennt Kabel und Schirm"], ["Fine braiding merges into the cord wash","Feine Flechtung geht in der Kabellasur auf"]),
    (500, scale500, [0,0,0.117,0.117,0.002], ["A white enamel pendant hangs on a textile cord","Eine weiße Emaillependelleuchte hängt am Textilkabel"], ["Fine braiding merges into the cord wash","Feine Flechtung geht in der Kabellasur auf"]),
])
