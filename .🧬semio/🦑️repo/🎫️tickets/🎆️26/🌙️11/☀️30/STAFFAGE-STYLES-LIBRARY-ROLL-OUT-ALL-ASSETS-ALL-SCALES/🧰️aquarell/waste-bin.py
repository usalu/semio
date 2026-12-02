"""🎨 A green pedestal bin carries a domed hinged lid"""
from garden import draw

PALETTE = {
    "body": ("hdpe-plastic", "sap-green", .79),
    "lid": ("hdpe-plastic", "sap-green", .87),
    "foot": ("hdpe-plastic", "neutral-tint", .81),
    "rub": ("ldpe-film", "sepia", .77),
}


def scale50(p):
    p.cloud("baseplate", "base-plate", "foot", 2, (0, 0, 0, 0.212, 0.211, 8), (0, 0.044, 0, 0.207, 0.207, 8))
    p.cloud("pedestal", "body", "foot", 3, (0, 0.04, 0, 0.143, 0.143), (0, 0.138, 0, 0.099, 0.098), (0, 0.192, 0, 0.145, 0.143))
    p.cloud("moulded-bin", "body", "body", 4, (0, 0.163, 0, 0.142, 0.144), (0, 0.243, 0, 0.201, 0.198), (0, 0.791, 0, 0.238, 0.235), (0, 0.963, 0, 0.248, 0.246), (0, 0.979, 0, 0.245, 0.243))
    p.cloud("inner-mouth", "body", "rub", 5, (0, 0.969, 0, 0.23, 0.228), (0, 0.977, 0, 0.23, 0.228))
    p.cloud("domed-lid", "lid", "lid", 6, (0, 0.973, 0, 0.259, 0.25), (0, 0.989, 0, 0.264, 0.251), (0.002, 1.016, 0, 0.229, 0.216), (0.001, 1.033, 0, 0.112, 0.105))
    p.branch("back-hinge", "lid", "foot", 7, (-0.252, 0.982, -0.116, 0.016), (-0.252, 0.982, 0.116, 0.016))
    p.cloud("moulding-band", "body", "lid", 5, (0, 0.897, 0, 0.245, 0.242), (0, 0.91, 0, 0.246, 0.243))


def scale100(p):
    p.cloud("baseplate", "base-plate", "foot", 2, (0, 0, 0, 0.212, 0.211, 8), (0, 0.044, 0, 0.207, 0.207, 8))
    p.cloud("pedestal", "body", "foot", 3, (0, 0.04, 0, 0.143, 0.143), (0, 0.138, 0, 0.099, 0.098), (0, 0.192, 0, 0.145, 0.143))
    p.cloud("moulded-bin", "body", "body", 4, (0, 0.163, 0, 0.142, 0.144), (0, 0.243, 0, 0.201, 0.198), (0, 0.791, 0, 0.238, 0.235), (0, 0.963, 0, 0.248, 0.246), (0, 0.979, 0, 0.245, 0.243))
    p.cloud("inner-mouth", "body", "rub", 5, (0, 0.969, 0, 0.23, 0.228), (0, 0.977, 0, 0.23, 0.228))
    p.cloud("domed-lid", "lid", "lid", 6, (0, 0.973, 0, 0.259, 0.25), (0, 0.989, 0, 0.264, 0.251), (0.002, 1.016, 0, 0.229, 0.216), (0.001, 1.033, 0, 0.112, 0.105))
    p.branch("back-hinge", "lid", "foot", 7, (-0.252, 0.982, -0.116, 0.016), (-0.252, 0.982, 0.116, 0.016))
    p.cloud("moulding-band", "body", "lid", 5, (0, 0.897, 0, 0.245, 0.242), (0, 0.91, 0, 0.246, 0.243))


def scale200(p):
    p.cloud("baseplate", "base-plate", "foot", 2, (0, 0, 0, 0.212, 0.211, 8), (0, 0.044, 0, 0.207, 0.207, 8))
    p.cloud("pedestal", "body", "foot", 3, (0, 0.04, 0, 0.143, 0.143), (0, 0.138, 0, 0.099, 0.098), (0, 0.192, 0, 0.145, 0.143))
    p.cloud("moulded-bin", "body", "body", 4, (0, 0.163, 0, 0.142, 0.144), (0, 0.243, 0, 0.201, 0.198), (0, 0.791, 0, 0.238, 0.235), (0, 0.963, 0, 0.248, 0.246), (0, 0.979, 0, 0.245, 0.243))
    p.cloud("inner-mouth", "body", "rub", 5, (0, 0.969, 0, 0.23, 0.228), (0, 0.977, 0, 0.23, 0.228))
    p.cloud("domed-lid", "lid", "lid", 6, (0, 0.973, 0, 0.259, 0.25), (0, 0.989, 0, 0.264, 0.251), (0.002, 1.016, 0, 0.229, 0.216), (0.001, 1.033, 0, 0.112, 0.105))
    p.branch("back-hinge", "lid", "foot", 7, (-0.252, 0.982, -0.116, 0.016), (-0.252, 0.982, 0.116, 0.016))


def scale500(p):
    p.cloud("baseplate", "base-plate", "foot", 2, (0, 0, 0, 0.212, 0.211, 8), (0, 0.044, 0, 0.207, 0.207, 8))
    p.cloud("pedestal", "body", "foot", 3, (0, 0.04, 0, 0.143, 0.143), (0, 0.138, 0, 0.099, 0.098), (0, 0.192, 0, 0.145, 0.143))
    p.cloud("moulded-bin", "body", "body", 4, (0, 0.163, 0, 0.142, 0.144), (0, 0.243, 0, 0.201, 0.198), (0, 0.791, 0, 0.238, 0.235), (0, 0.963, 0, 0.248, 0.246), (0, 0.979, 0, 0.245, 0.243))
    p.cloud("inner-mouth", "body", "rub", 5, (0, 0.969, 0, 0.23, 0.228), (0, 0.977, 0, 0.23, 0.228))
    p.cloud("domed-lid", "lid", "lid", 6, (0, 0.973, 0, 0.259, 0.25), (0, 0.989, 0, 0.264, 0.251), (0.002, 1.016, 0, 0.229, 0.216), (0.001, 1.033, 0, 0.112, 0.105))
    p.branch("back-hinge", "lid", "foot", 7, (-0.252, 0.982, -0.116, 0.016), (-0.252, 0.982, 0.116, 0.016))


draw("🪑️objects/waste-bin", "body", PALETTE, [["A green pedestal bin carries a domed hinged lid","Ein grüner Standabfalleimer trägt einen gewölbten Klappdeckel"],["A dark pedestal lifts the liner above the footplate","Ein dunkler Sockel hebt den Behälter über die Fußplatte"]], [
    (50, scale50, [0,0,0.22,0.21,0.003], ["A narrow lip caps the tapered shell","Eine schmale Lippe krönt den konischen Korpus"], ["Plastic mould marks blend into the wash","Kunststoffspuren gehen in der Lasur auf"]),
    (100, scale100, [0,0,0.22,0.21,0.003], ["The rear hinge follows the moving lid","Das rückwärtige Scharnier folgt dem Deckel"], ["Plastic mould marks blend into the wash","Kunststoffspuren gehen in der Lasur auf"]),
    (200, scale200, [0,0,0.22,0.21,0.003], ["A dark pedestal lifts the liner above the footplate","Ein dunkler Sockel hebt den Behälter über die Fußplatte"], ["Plastic mould marks blend into the wash","Kunststoffspuren gehen in der Lasur auf"]),
    (500, scale500, [0,0,0.22,0.21,0.003], ["A green pedestal bin carries a domed hinged lid","Ein grüner Standabfalleimer trägt einen gewölbten Klappdeckel"], ["Plastic mould marks blend into the wash","Kunststoffspuren gehen in der Lasur auf"]),
])
