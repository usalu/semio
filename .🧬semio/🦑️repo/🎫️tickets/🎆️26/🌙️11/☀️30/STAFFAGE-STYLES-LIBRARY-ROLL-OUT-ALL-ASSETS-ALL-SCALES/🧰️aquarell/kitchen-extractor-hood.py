"""🎨 A stainless canopy flares beneath a telescoping chimney"""
from garden import draw

PALETTE = {
    "steel": ("stainless-steel", "shadow-blue", .78),
    "filter": ("filter-mesh", "neutral-tint", .78),
    "lamp": ("lamp-diffuser", "yellow-ochre-pale", .85),
    "switch": ("switch-plastic", "sepia", .82),
}


def scale50(p):
    p.cloud("sloping-canopy", "canopy", "steel", 4, (0.251, 0.009, 0, 0.25, 0.45, 14), (0.251, 0.052, 0, 0.251, 0.449, 14), (0.124, 0.244, 0, 0.123, 0.16, 12))
    p.cloud("lower-chimney", "chimney", "steel", 5, (0.1245, 0.241, 0, 0.1225, 0.157, 16), (0.1245, 0.655, 0, 0.1225, 0.157, 16))
    p.cloud("upper-chimney", "chimney-top", "steel", 6, (0.122, 0.646, 0, 0.115, 0.15, 16), (0.122, 0.915, 0, 0.115, 0.15, 16))
    p.cloud("filter-0", "canopy", "filter", 5, (0.231, 0, -0.283, 0.192, 0.131, 16), (0.231, 0.012, -0.283, 0.192, 0.131, 16))
    p.cloud("filter-1", "canopy", "filter", 5, (0.231, 0, 0, 0.192, 0.131, 16), (0.231, 0.012, 0, 0.192, 0.131, 16))
    p.cloud("filter-2", "canopy", "filter", 5, (0.231, 0, 0.283, 0.192, 0.131, 16), (0.231, 0.012, 0.283, 0.192, 0.131, 16))
    p.dab("lamp-r", "canopy", "lamp", 6, (0.461, 0.01, -0.343), (0.026, 0.009, 0.026))
    p.dab("lamp-l", "canopy", "lamp", 6, (0.461, 0.01, 0.343), (0.026, 0.009, 0.026))
    p.dab("button-0", "canopy", "switch", 6, (0.501, 0.032, 0.141), (0.003, 0.005, 0.006))
    p.dab("button-1", "canopy", "switch", 6, (0.501, 0.032, 0.162), (0.003, 0.005, 0.006))
    p.dab("button-2", "canopy", "switch", 6, (0.501, 0.032, 0.183), (0.003, 0.005, 0.006))
    p.dab("button-3", "canopy", "switch", 6, (0.501, 0.032, 0.204), (0.003, 0.005, 0.006))


def scale100(p):
    p.cloud("sloping-canopy", "canopy", "steel", 4, (0.251, 0.009, 0, 0.25, 0.45, 14), (0.251, 0.052, 0, 0.251, 0.449, 14), (0.124, 0.244, 0, 0.123, 0.16, 12))
    p.cloud("lower-chimney", "chimney", "steel", 5, (0.1245, 0.241, 0, 0.1225, 0.157, 16), (0.1245, 0.655, 0, 0.1225, 0.157, 16))
    p.cloud("upper-chimney", "chimney-top", "steel", 6, (0.122, 0.646, 0, 0.115, 0.15, 16), (0.122, 0.915, 0, 0.115, 0.15, 16))
    p.cloud("filter-0", "canopy", "filter", 5, (0.231, 0, -0.283, 0.192, 0.131, 16), (0.231, 0.012, -0.283, 0.192, 0.131, 16))
    p.cloud("filter-1", "canopy", "filter", 5, (0.231, 0, 0, 0.192, 0.131, 16), (0.231, 0.012, 0, 0.192, 0.131, 16))
    p.cloud("filter-2", "canopy", "filter", 5, (0.231, 0, 0.283, 0.192, 0.131, 16), (0.231, 0.012, 0.283, 0.192, 0.131, 16))
    p.dab("lamp-r", "canopy", "lamp", 6, (0.461, 0.01, -0.343), (0.026, 0.009, 0.026))
    p.dab("lamp-l", "canopy", "lamp", 6, (0.461, 0.01, 0.343), (0.026, 0.009, 0.026))
    p.dab("button-0", "canopy", "switch", 6, (0.501, 0.032, 0.141), (0.003, 0.005, 0.006))
    p.dab("button-1", "canopy", "switch", 6, (0.501, 0.032, 0.162), (0.003, 0.005, 0.006))
    p.dab("button-2", "canopy", "switch", 6, (0.501, 0.032, 0.183), (0.003, 0.005, 0.006))
    p.dab("button-3", "canopy", "switch", 6, (0.501, 0.032, 0.204), (0.003, 0.005, 0.006))


def scale200(p):
    p.cloud("sloping-canopy", "canopy", "steel", 4, (0.251, 0.009, 0, 0.25, 0.45, 14), (0.251, 0.052, 0, 0.251, 0.449, 14), (0.124, 0.244, 0, 0.123, 0.16, 12))
    p.cloud("lower-chimney", "chimney", "steel", 5, (0.1245, 0.241, 0, 0.1225, 0.157, 16), (0.1245, 0.655, 0, 0.1225, 0.157, 16))
    p.cloud("upper-chimney", "chimney-top", "steel", 6, (0.122, 0.646, 0, 0.115, 0.15, 16), (0.122, 0.915, 0, 0.115, 0.15, 16))
    p.cloud("filter-0", "canopy", "filter", 5, (0.231, 0, -0.283, 0.192, 0.131, 16), (0.231, 0.012, -0.283, 0.192, 0.131, 16))
    p.cloud("filter-1", "canopy", "filter", 5, (0.231, 0, 0, 0.192, 0.131, 16), (0.231, 0.012, 0, 0.192, 0.131, 16))
    p.cloud("filter-2", "canopy", "filter", 5, (0.231, 0, 0.283, 0.192, 0.131, 16), (0.231, 0.012, 0.283, 0.192, 0.131, 16))
    p.dab("lamp-r", "canopy", "lamp", 6, (0.461, 0.01, -0.343), (0.026, 0.009, 0.026))
    p.dab("lamp-l", "canopy", "lamp", 6, (0.461, 0.01, 0.343), (0.026, 0.009, 0.026))


def scale500(p):
    p.cloud("sloping-canopy", "canopy", "steel", 4, (0.251, 0.009, 0, 0.25, 0.45, 14), (0.251, 0.052, 0, 0.251, 0.449, 14), (0.124, 0.244, 0, 0.123, 0.16, 12))
    p.cloud("lower-chimney", "chimney", "steel", 5, (0.1245, 0.241, 0, 0.1225, 0.157, 16), (0.1245, 0.655, 0, 0.1225, 0.157, 16))
    p.cloud("upper-chimney", "chimney-top", "steel", 6, (0.122, 0.646, 0, 0.115, 0.15, 16), (0.122, 0.915, 0, 0.115, 0.15, 16))
    p.cloud("filter-0", "canopy", "filter", 5, (0.231, 0, -0.283, 0.192, 0.131, 16), (0.231, 0.012, -0.283, 0.192, 0.131, 16))
    p.cloud("filter-1", "canopy", "filter", 5, (0.231, 0, 0, 0.192, 0.131, 16), (0.231, 0.012, 0, 0.192, 0.131, 16))
    p.cloud("filter-2", "canopy", "filter", 5, (0.231, 0, 0.283, 0.192, 0.131, 16), (0.231, 0.012, 0.283, 0.192, 0.131, 16))
    p.dab("lamp-r", "canopy", "lamp", 6, (0.461, 0.01, -0.343), (0.026, 0.009, 0.026))
    p.dab("lamp-l", "canopy", "lamp", 6, (0.461, 0.01, 0.343), (0.026, 0.009, 0.026))


draw("🔌️appliances/kitchen-extractor-hood", "canopy", PALETTE, [["A stainless canopy flares beneath a telescoping chimney","Eine Edelstahlhaube weitet sich unter einem Teleskopschacht"],["Three filter cassettes line the underside","Drei Filterkassetten gliedern die Unterseite"]], [
    (50, scale50, [0.25,0,0.233,0.423,0.004], ["Two lamps flank the front underside","Zwei Leuchten rahmen die vordere Unterseite"], ["Fine mesh fades into filter strips","Feine Maschen gehen in Filterstreifen auf"]),
    (100, scale100, [0.25,0,0.233,0.423,0.004], ["The upper chimney nests inside the lower","Der obere Schacht steckt im unteren"], ["Fine mesh fades into filter strips","Feine Maschen gehen in Filterstreifen auf"]),
    (200, scale200, [0.25,0,0.233,0.423,0.004], ["Three filter cassettes line the underside","Drei Filterkassetten gliedern die Unterseite"], ["Fine mesh fades into filter strips","Feine Maschen gehen in Filterstreifen auf"]),
    (500, scale500, [0.25,0,0.233,0.423,0.004], ["A stainless canopy flares beneath a telescoping chimney","Eine Edelstahlhaube weitet sich unter einem Teleskopschacht"], ["Fine mesh fades into filter strips","Feine Maschen gehen in Filterstreifen auf"]),
])
