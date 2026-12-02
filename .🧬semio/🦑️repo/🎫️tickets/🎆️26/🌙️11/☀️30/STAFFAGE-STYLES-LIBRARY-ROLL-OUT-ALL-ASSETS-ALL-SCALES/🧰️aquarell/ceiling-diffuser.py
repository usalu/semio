"""🎨 A white square diffuser steps down from the ceiling"""
from garden import draw

PALETTE = {
    "steel": ("powder-coated-steel", "paper", .93),
    "shade": ("powder-coated-steel", "shadow-blue", .72),
    "collar": ("galvanised-steel", "neutral-tint", .73),
}


def scale50(p):
    p.cloud("round-collar", "body", "collar", 2, (0, -0.002, 0, 0.114, 0.114), (0, 0.05, 0, 0.114, 0.114))
    p.cloud("ceiling-flange", "body", "steel", 3, (0, -0.009, 0, 0.2975, 0.2975, 16), (0, 0.002, 0, 0.2975, 0.2975, 16))
    p.cloud("louvre-0", "body", "shade", 4, (0, -0.026, 0, 0.248, 0.248, 16), (0, -0.018, 0, 0.254, 0.254, 16), (0, -0.005, 0, 0.2108, 0.2108, 14))
    p.cloud("louvre-1", "body", "steel", 5, (0, -0.045, 0, 0.185, 0.185, 16), (0, -0.037, 0, 0.191, 0.191, 16), (0, -0.024, 0, 0.15725, 0.15725, 14))
    p.cloud("louvre-2", "body", "shade", 6, (0, -0.059, 0, 0.125, 0.125, 16), (0, -0.051, 0, 0.131, 0.131, 16), (0, -0.038, 0, 0.10625, 0.10625, 14))
    p.cloud("louvre-3", "body", "steel", 7, (0, -0.07, 0, 0.072, 0.072, 16), (0, -0.062, 0, 0.078, 0.078, 16), (0, -0.049, 0, 0.0612, 0.0612, 14))


def scale100(p):
    p.cloud("round-collar", "body", "collar", 2, (0, -0.002, 0, 0.114, 0.114), (0, 0.05, 0, 0.114, 0.114))
    p.cloud("ceiling-flange", "body", "steel", 3, (0, -0.009, 0, 0.2975, 0.2975, 16), (0, 0.002, 0, 0.2975, 0.2975, 16))
    p.cloud("louvre-0", "body", "shade", 4, (0, -0.026, 0, 0.247, 0.247, 16), (0, -0.018, 0, 0.253, 0.253, 16), (0, -0.005, 0, 0.20995, 0.20995, 14))
    p.cloud("louvre-1", "body", "steel", 5, (0, -0.045, 0, 0.18, 0.18, 16), (0, -0.037, 0, 0.186, 0.186, 16), (0, -0.024, 0, 0.153, 0.153, 14))
    p.cloud("louvre-2", "body", "shade", 6, (0, -0.061, 0, 0.117, 0.117, 16), (0, -0.053, 0, 0.123, 0.123, 16), (0, -0.04, 0, 0.09945, 0.09945, 14))
    p.cloud("louvre-3", "body", "steel", 7, (0, -0.07, 0, 0.068, 0.068, 16), (0, -0.062, 0, 0.074, 0.074, 16), (0, -0.049, 0, 0.0578, 0.0578, 14))


def scale200(p):
    p.cloud("round-collar", "body", "collar", 2, (0, -0.002, 0, 0.114, 0.114), (0, 0.05, 0, 0.114, 0.114))
    p.cloud("ceiling-flange", "body", "steel", 3, (0, -0.009, 0, 0.2975, 0.2975, 16), (0, 0.002, 0, 0.2975, 0.2975, 16))
    p.cloud("louvre-0", "body", "shade", 4, (0, -0.03, 0, 0.233, 0.233, 16), (0, -0.022, 0, 0.239, 0.239, 16), (0, -0.009, 0, 0.19805, 0.19805, 14))
    p.cloud("louvre-1", "body", "steel", 5, (0, -0.053, 0, 0.147, 0.147, 16), (0, -0.045, 0, 0.153, 0.153, 16), (0, -0.032, 0, 0.12495, 0.12495, 14))
    p.cloud("louvre-2", "body", "shade", 6, (0, -0.07, 0, 0.073, 0.073, 16), (0, -0.062, 0, 0.079, 0.079, 16), (0, -0.049, 0, 0.06205, 0.06205, 14))


def scale500(p):
    p.cloud("round-collar", "body", "collar", 2, (0, -0.002, 0, 0.114, 0.114), (0, 0.05, 0, 0.114, 0.114))
    p.cloud("ceiling-flange", "body", "steel", 3, (0, -0.009, 0, 0.2975, 0.2975, 16), (0, 0.002, 0, 0.2975, 0.2975, 16))
    p.cloud("louvre-0", "body", "shade", 4, (0, -0.041, 0, 0.209, 0.209, 16), (0, -0.033, 0, 0.215, 0.215, 16), (0, -0.02, 0, 0.17765, 0.17765, 14))
    p.cloud("louvre-1", "body", "steel", 5, (0, -0.07, 0, 0.086, 0.086, 16), (0, -0.062, 0, 0.092, 0.092, 16), (0, -0.049, 0, 0.0731, 0.0731, 14))


draw("🔌️appliances/ceiling-diffuser", "body", PALETTE, [["A white square diffuser steps down from the ceiling","Ein weißer quadratischer Auslass stuft sich von der Decke ab"],["A round collar feeds the four-way face","Ein runder Stutzen speist die vierseitige Stirnfläche"]], [
    (50, scale50, [0,0,0.269,0.269,0.002], ["Stepped white cones catch narrow shadows","Gestufte weiße Kegel werfen schmale Schatten"], ["Fine perforations fade in the steel wash","Feine Lochungen gehen in der Stahllasur auf"]),
    (100, scale100, [0,0,0.269,0.269,0.002], ["The round collar remains above the plate","Der runde Stutzen bleibt über der Platte"], ["Fine perforations fade in the steel wash","Feine Lochungen gehen in der Stahllasur auf"]),
    (200, scale200, [0,0,0.269,0.269,0.002], ["A round collar feeds the four-way face","Ein runder Stutzen speist die vierseitige Stirnfläche"], ["Fine perforations fade in the steel wash","Feine Lochungen gehen in der Stahllasur auf"]),
    (500, scale500, [0,0,0.269,0.269,0.002], ["A white square diffuser steps down from the ceiling","Ein weißer quadratischer Auslass stuft sich von der Decke ab"], ["Fine perforations fade in the steel wash","Feine Lochungen gehen in der Stahllasur auf"]),
])
