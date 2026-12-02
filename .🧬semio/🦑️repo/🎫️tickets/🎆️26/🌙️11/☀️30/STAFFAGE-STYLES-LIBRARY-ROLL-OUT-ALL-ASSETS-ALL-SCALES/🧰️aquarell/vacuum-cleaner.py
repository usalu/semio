"""🎨 A red canister vacuum trails a jointed hose and long wand"""
from garden import draw

PALETTE = {
    "red": ("abs-red", "alizarin-pale", .8),
    "dark": ("abs-grey", "neutral-tint", .8),
    "hose": ("hose-pvc", "neutral-tint-pale", .8),
    "rim": ("rubber-wheel", "sepia", .8),
    "tube": ("tube-steel", "shadow-blue", .8),
}


def scale50(p):
    p.cloud("red-shell", "body", "red", 3, (-0.011, 0.036, 0, 0.209, 0.102, 5), (0.009, 0.095, 0, 0.251, 0.128, 5), (0.004, 0.157, 0, 0.255, 0.128, 5), (-0.021, 0.226, 0, 0.218, 0.11, 4), (-0.047, 0.25, 0, 0.151, 0.078, 4))
    p.branch("handle-rear", "body", "dark", 4, (-0.13, 0.233, 0, 0.013), (-0.1, 0.268, 0, 0.014))
    p.branch("carry-handle", "body", "dark", 4, (-0.102, 0.269, 0, 0.014), (0.035, 0.269, 0, 0.014))
    p.branch("handle-front", "body", "dark", 4, (0.033, 0.268, 0, 0.013), (0.057, 0.23, 0, 0.013))
    p.dab("wheelr", "wheel", "rim", 5, (-0.17, 0.06, -0.134), (0.06, 0.06, 0.016))
    p.dab("wheell", "wheel", "rim", 5, (-0.17, 0.06, 0.134), (0.06, 0.06, 0.016))
    p.dab("caster", "caster", "rim", 4, (0.18, 0.025, 0), (0.025, 0.025, 0.023))
    p.branch("suction-socket", "body", "dark", 5, (0.219, 0.125, 0, 0.025), (0.278, 0.125, 0, 0.024))
    p.branch("hose-1", "hose-1", "hose", 5, (0.268, 0.125, 0, 0.018), (0.419, 0.125, 0, 0.018))
    p.branch("cuff0", "hose-1", "dark", 6, (0.324, 0.125, 0, 0.02), (0.335, 0.125, 0, 0.02))
    p.branch("hose-2", "hose-2", "hose", 5, (0.418, 0.125, 0, 0.018), (0.569, 0.125, 0, 0.018))
    p.branch("cuff1", "hose-2", "dark", 6, (0.474, 0.125, 0, 0.02), (0.485, 0.125, 0, 0.02))
    p.branch("hose-3", "hose-3", "hose", 5, (0.568, 0.125, 0, 0.018), (0.719, 0.125, 0, 0.018))
    p.branch("cuff2", "hose-3", "dark", 6, (0.624, 0.125, 0, 0.02), (0.635, 0.125, 0, 0.02))
    p.branch("hose-4", "hose-4", "hose", 5, (0.718, 0.125, 0, 0.018), (0.869, 0.125, 0, 0.018))
    p.branch("cuff3", "hose-4", "dark", 6, (0.774, 0.125, 0, 0.02), (0.785, 0.125, 0, 0.02))
    p.branch("hose-5", "hose-5", "hose", 5, (0.868, 0.125, 0, 0.018), (1.019, 0.125, 0, 0.018))
    p.branch("cuff4", "hose-5", "dark", 6, (0.924, 0.125, 0, 0.02), (0.935, 0.125, 0, 0.02))
    p.branch("hose-6", "hose-6", "hose", 5, (1.018, 0.125, 0, 0.018), (1.169, 0.125, 0, 0.018))
    p.branch("cuff5", "hose-6", "dark", 6, (1.074, 0.125, 0, 0.02), (1.085, 0.125, 0, 0.02))
    p.branch("hose-7", "hose-7", "hose", 5, (1.168, 0.125, 0, 0.018), (1.319, 0.125, 0, 0.018))
    p.branch("cuff6", "hose-7", "dark", 6, (1.224, 0.125, 0, 0.02), (1.235, 0.125, 0, 0.02))
    p.branch("hose-8", "hose-8", "hose", 5, (1.318, 0.125, 0, 0.018), (1.469, 0.125, 0, 0.018))
    p.branch("cuff7", "hose-8", "dark", 6, (1.374, 0.125, 0, 0.02), (1.385, 0.125, 0, 0.02))
    p.branch("hose-9", "hose-9", "hose", 5, (1.468, 0.125, 0, 0.018), (1.619, 0.125, 0, 0.018))
    p.branch("cuff8", "hose-9", "dark", 6, (1.524, 0.125, 0, 0.02), (1.535, 0.125, 0, 0.02))
    p.branch("hose-10", "hose-10", "hose", 5, (1.618, 0.125, 0, 0.018), (1.769, 0.125, 0, 0.018))
    p.branch("cuff9", "hose-10", "dark", 6, (1.674, 0.125, 0, 0.02), (1.685, 0.125, 0, 0.02))
    p.branch("grip", "grip", "dark", 6, (1.757, 0.125, 0, 0.022), (1.969, 0.125, 0, 0.022))
    p.branch("steel-wand", "wand", "tube", 6, (1.956, 0.125, 0, 0.018), (2.802, 0.125, 0, 0.016))
    p.cloud("brush-nozzle", "nozzle", "dark", 6, (2.816, 0.078, 0, 0.04, 0.143, 8), (2.817, 0.11, 0, 0.04, 0.14, 8), (2.812, 0.142, 0, 0.031, 0.042, 6))


def scale100(p):
    p.cloud("red-shell", "body", "red", 3, (-0.011, 0.036, 0, 0.209, 0.102, 5), (0.009, 0.095, 0, 0.251, 0.128, 5), (0.004, 0.157, 0, 0.255, 0.128, 5), (-0.021, 0.226, 0, 0.218, 0.11, 4), (-0.047, 0.25, 0, 0.151, 0.078, 4))
    p.branch("handle-rear", "body", "dark", 4, (-0.13, 0.233, 0, 0.013), (-0.1, 0.268, 0, 0.014))
    p.branch("carry-handle", "body", "dark", 4, (-0.102, 0.269, 0, 0.014), (0.035, 0.269, 0, 0.014))
    p.branch("handle-front", "body", "dark", 4, (0.033, 0.268, 0, 0.013), (0.057, 0.23, 0, 0.013))
    p.dab("wheelr", "wheel", "rim", 5, (-0.17, 0.06, -0.134), (0.06, 0.06, 0.016))
    p.dab("wheell", "wheel", "rim", 5, (-0.17, 0.06, 0.134), (0.06, 0.06, 0.016))
    p.dab("caster", "caster", "rim", 4, (0.18, 0.025, 0), (0.025, 0.025, 0.023))
    p.branch("suction-socket", "body", "dark", 5, (0.219, 0.125, 0, 0.025), (0.278, 0.125, 0, 0.024))
    p.branch("hose-1", "hose-1", "hose", 5, (0.268, 0.125, 0, 0.018), (0.419, 0.125, 0, 0.018))
    p.branch("cuff0", "hose-1", "dark", 6, (0.324, 0.125, 0, 0.02), (0.335, 0.125, 0, 0.02))
    p.branch("hose-2", "hose-2", "hose", 5, (0.418, 0.125, 0, 0.018), (0.569, 0.125, 0, 0.018))
    p.branch("hose-3", "hose-3", "hose", 5, (0.568, 0.125, 0, 0.018), (0.719, 0.125, 0, 0.018))
    p.branch("cuff2", "hose-3", "dark", 6, (0.624, 0.125, 0, 0.02), (0.635, 0.125, 0, 0.02))
    p.branch("hose-4", "hose-4", "hose", 5, (0.718, 0.125, 0, 0.018), (0.869, 0.125, 0, 0.018))
    p.branch("hose-5", "hose-5", "hose", 5, (0.868, 0.125, 0, 0.018), (1.019, 0.125, 0, 0.018))
    p.branch("cuff4", "hose-5", "dark", 6, (0.924, 0.125, 0, 0.02), (0.935, 0.125, 0, 0.02))
    p.branch("hose-6", "hose-6", "hose", 5, (1.018, 0.125, 0, 0.018), (1.169, 0.125, 0, 0.018))
    p.branch("hose-7", "hose-7", "hose", 5, (1.168, 0.125, 0, 0.018), (1.319, 0.125, 0, 0.018))
    p.branch("cuff6", "hose-7", "dark", 6, (1.224, 0.125, 0, 0.02), (1.235, 0.125, 0, 0.02))
    p.branch("hose-8", "hose-8", "hose", 5, (1.318, 0.125, 0, 0.018), (1.469, 0.125, 0, 0.018))
    p.branch("hose-9", "hose-9", "hose", 5, (1.468, 0.125, 0, 0.018), (1.619, 0.125, 0, 0.018))
    p.branch("cuff8", "hose-9", "dark", 6, (1.524, 0.125, 0, 0.02), (1.535, 0.125, 0, 0.02))
    p.branch("hose-10", "hose-10", "hose", 5, (1.618, 0.125, 0, 0.018), (1.769, 0.125, 0, 0.018))
    p.branch("grip", "grip", "dark", 6, (1.757, 0.125, 0, 0.022), (1.969, 0.125, 0, 0.022))
    p.branch("steel-wand", "wand", "tube", 6, (1.956, 0.125, 0, 0.018), (2.802, 0.125, 0, 0.016))
    p.cloud("brush-nozzle", "nozzle", "dark", 6, (2.816, 0.078, 0, 0.04, 0.143, 8), (2.817, 0.11, 0, 0.04, 0.14, 8), (2.812, 0.142, 0, 0.031, 0.042, 6))


def scale200(p):
    p.cloud("red-shell", "body", "red", 3, (-0.011, 0.036, 0, 0.209, 0.102, 5), (0.009, 0.095, 0, 0.251, 0.128, 5), (0.004, 0.157, 0, 0.255, 0.128, 5), (-0.021, 0.226, 0, 0.218, 0.11, 4), (-0.047, 0.25, 0, 0.151, 0.078, 4))
    p.branch("handle-rear", "body", "dark", 4, (-0.13, 0.233, 0, 0.013), (-0.1, 0.268, 0, 0.014))
    p.branch("carry-handle", "body", "dark", 4, (-0.102, 0.269, 0, 0.014), (0.035, 0.269, 0, 0.014))
    p.branch("handle-front", "body", "dark", 4, (0.033, 0.268, 0, 0.013), (0.057, 0.23, 0, 0.013))
    p.dab("wheelr", "wheel", "rim", 5, (-0.17, 0.06, -0.134), (0.06, 0.06, 0.016))
    p.dab("wheell", "wheel", "rim", 5, (-0.17, 0.06, 0.134), (0.06, 0.06, 0.016))
    p.dab("caster", "caster", "rim", 4, (0.18, 0.025, 0), (0.025, 0.025, 0.023))
    p.branch("suction-socket", "body", "dark", 5, (0.219, 0.125, 0, 0.025), (0.278, 0.125, 0, 0.024))
    p.branch("hose-1", "hose-1", "hose", 5, (0.268, 0.125, 0, 0.018), (0.419, 0.125, 0, 0.018))
    p.branch("cuff0", "hose-1", "dark", 6, (0.324, 0.125, 0, 0.02), (0.335, 0.125, 0, 0.02))
    p.branch("hose-2", "hose-2", "hose", 5, (0.418, 0.125, 0, 0.018), (0.569, 0.125, 0, 0.018))
    p.branch("hose-3", "hose-3", "hose", 5, (0.568, 0.125, 0, 0.018), (0.719, 0.125, 0, 0.018))
    p.branch("hose-4", "hose-4", "hose", 5, (0.718, 0.125, 0, 0.018), (0.869, 0.125, 0, 0.018))
    p.branch("hose-5", "hose-5", "hose", 5, (0.868, 0.125, 0, 0.018), (1.019, 0.125, 0, 0.018))
    p.branch("hose-6", "hose-6", "hose", 5, (1.018, 0.125, 0, 0.018), (1.169, 0.125, 0, 0.018))
    p.branch("hose-7", "hose-7", "hose", 5, (1.168, 0.125, 0, 0.018), (1.319, 0.125, 0, 0.018))
    p.branch("hose-8", "hose-8", "hose", 5, (1.318, 0.125, 0, 0.018), (1.469, 0.125, 0, 0.018))
    p.branch("hose-9", "hose-9", "hose", 5, (1.468, 0.125, 0, 0.018), (1.619, 0.125, 0, 0.018))
    p.branch("hose-10", "hose-10", "hose", 5, (1.618, 0.125, 0, 0.018), (1.769, 0.125, 0, 0.018))
    p.branch("cuff9", "hose-10", "dark", 6, (1.674, 0.125, 0, 0.02), (1.685, 0.125, 0, 0.02))
    p.branch("grip", "grip", "dark", 6, (1.757, 0.125, 0, 0.022), (1.969, 0.125, 0, 0.022))
    p.branch("steel-wand", "wand", "tube", 6, (1.956, 0.125, 0, 0.018), (2.802, 0.125, 0, 0.016))
    p.cloud("brush-nozzle", "nozzle", "dark", 6, (2.816, 0.078, 0, 0.04, 0.143, 8), (2.817, 0.11, 0, 0.04, 0.14, 8), (2.812, 0.142, 0, 0.031, 0.042, 6))


def scale500(p):
    p.cloud("red-shell", "body", "red", 3, (-0.011, 0.036, 0, 0.209, 0.102, 5), (0.009, 0.095, 0, 0.251, 0.128, 5), (0.004, 0.157, 0, 0.255, 0.128, 5), (-0.021, 0.226, 0, 0.218, 0.11, 4), (-0.047, 0.25, 0, 0.151, 0.078, 4))
    p.dab("wheelr", "wheel", "rim", 5, (-0.17, 0.06, -0.134), (0.06, 0.06, 0.016))
    p.dab("wheell", "wheel", "rim", 5, (-0.17, 0.06, 0.134), (0.06, 0.06, 0.016))
    p.dab("caster", "caster", "rim", 4, (0.18, 0.025, 0), (0.025, 0.025, 0.023))
    p.branch("suction-socket", "body", "dark", 5, (0.219, 0.125, 0, 0.025), (0.278, 0.125, 0, 0.024))
    p.branch("hose-1", "hose-1", "hose", 5, (0.268, 0.125, 0, 0.018), (0.419, 0.125, 0, 0.018))
    p.branch("hose-2", "hose-2", "hose", 5, (0.418, 0.125, 0, 0.018), (0.569, 0.125, 0, 0.018))
    p.branch("hose-3", "hose-3", "hose", 5, (0.568, 0.125, 0, 0.018), (0.719, 0.125, 0, 0.018))
    p.branch("hose-4", "hose-4", "hose", 5, (0.718, 0.125, 0, 0.018), (0.869, 0.125, 0, 0.018))
    p.branch("hose-5", "hose-5", "hose", 5, (0.868, 0.125, 0, 0.018), (1.019, 0.125, 0, 0.018))
    p.branch("hose-6", "hose-6", "hose", 5, (1.018, 0.125, 0, 0.018), (1.169, 0.125, 0, 0.018))
    p.branch("hose-7", "hose-7", "hose", 5, (1.168, 0.125, 0, 0.018), (1.319, 0.125, 0, 0.018))
    p.branch("hose-8", "hose-8", "hose", 5, (1.318, 0.125, 0, 0.018), (1.469, 0.125, 0, 0.018))
    p.branch("hose-9", "hose-9", "hose", 5, (1.468, 0.125, 0, 0.018), (1.619, 0.125, 0, 0.018))
    p.branch("hose-10", "hose-10", "hose", 5, (1.618, 0.125, 0, 0.018), (1.769, 0.125, 0, 0.018))
    p.branch("grip", "grip", "dark", 6, (1.757, 0.125, 0, 0.022), (1.969, 0.125, 0, 0.022))
    p.branch("steel-wand", "wand", "tube", 6, (1.956, 0.125, 0, 0.018), (2.802, 0.125, 0, 0.016))
    p.cloud("brush-nozzle", "nozzle", "dark", 6, (2.816, 0.078, 0, 0.04, 0.143, 8), (2.817, 0.11, 0, 0.04, 0.14, 8), (2.812, 0.142, 0, 0.031, 0.042, 6))


draw("🔌️appliances/vacuum-cleaner", "body", PALETTE, [["A red canister vacuum trails a jointed hose and long wand","Ein roter Bodenstaubsauger zieht Gelenkschlauch und langes Saugrohr"],["The low wide nozzle follows the wand joint","Die flache breite Bodendüse folgt dem Rohrgelenk"]], [
    (50, scale50, [0.02,0,0.29,0.13,0.003], ["Cuffs on the hose sections","Manschetten an den Schlauchstücken"], ["Corrugations reduce to cuffs","Die Wellung wird auf Manschetten reduziert"]),
    (100, scale100, [0.02,0,0.29,0.13,0.003], ["Bowed carrying handle","Gebogener Tragegriff"], ["Corrugations reduce to cuffs","Die Wellung wird auf Manschetten reduziert"]),
    (200, scale200, [0.02,0,0.29,0.13,0.003], ["Steel wand and wide nozzle","Stahlrohr und breite Düse"], ["Corrugations reduce to cuffs","Die Wellung wird auf Manschetten reduziert"]),
    (500, scale500, [0.02,0,0.29,0.13,0.003], ["Continuous hose and body","Durchgehender Schlauch und Gehäuse"], ["Corrugations reduce to cuffs","Die Wellung wird auf Manschetten reduziert"]),
])
