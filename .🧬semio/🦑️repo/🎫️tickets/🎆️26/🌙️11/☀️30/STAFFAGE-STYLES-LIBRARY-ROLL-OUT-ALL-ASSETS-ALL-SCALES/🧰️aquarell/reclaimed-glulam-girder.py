"""🎨 Recovered glulam girder with its steel shoe."""
from garden import draw

PALETTE = {
    "grain": ("glulam-weathered", "yellow-ochre", .8),
    "timber": ("glulam-weathered", "burnt-sienna-pale", .8),
    "shoe": ("steel-primed", "shadow-blue", .8),
    "band": ("polyester-sling", "alizarin", .8),
    "foot": ("softwood-bearer", "yellow-ochre-pale", .8),
}


def scale50(p):
    p.cloud("lamella-0", "girder", "timber", 4, (6, 0.12, 0, 6, 0.08, 16), (6, 0.19692, 0, 6, 0.08, 16))
    p.cloud("lamella-1", "girder", "grain", 4, (6, 0.19692, 0, 6, 0.08, 16), (6, 0.27385, 0, 6, 0.08, 16))
    p.cloud("lamella-2", "girder", "grain", 4, (6, 0.27385, 0, 6, 0.08, 16), (6, 0.35077, 0, 6, 0.08, 16))
    p.cloud("lamella-3", "girder", "timber", 4, (6, 0.35077, 0, 6, 0.08, 16), (6, 0.42769, 0, 6, 0.08, 16))
    p.cloud("lamella-4", "girder", "grain", 4, (6, 0.42769, 0, 6, 0.08, 16), (6, 0.50462, 0, 6, 0.08, 16))
    p.cloud("lamella-5", "girder", "grain", 4, (6, 0.50462, 0, 6, 0.08, 16), (6, 0.58154, 0, 6, 0.08, 16))
    p.cloud("lamella-6", "girder", "timber", 4, (6, 0.58154, 0, 6, 0.08, 16), (6, 0.65846, 0, 6, 0.08, 16))
    p.cloud("lamella-7", "girder", "grain", 4, (6, 0.65846, 0, 6, 0.08, 16), (6, 0.73538, 0, 6, 0.08, 16))
    p.cloud("lamella-8", "girder", "grain", 4, (6, 0.73538, 0, 6, 0.08, 16), (6, 0.81231, 0, 6, 0.08, 16))
    p.cloud("lamella-9", "girder", "timber", 4, (6, 0.81231, 0, 6, 0.08, 16), (6, 0.88923, 0, 6, 0.08, 16))
    p.cloud("lamella-10", "girder", "grain", 4, (6, 0.88923, 0, 6, 0.08, 16), (6, 0.96615, 0, 6, 0.08, 16))
    p.cloud("lamella-11", "girder", "grain", 4, (6, 0.96615, 0, 6, 0.08, 16), (6, 1.04308, 0, 6, 0.08, 16))
    p.cloud("lamella-12", "girder", "timber", 4, (6, 1.04308, 0, 6, 0.08, 16), (6, 1.12, 0, 6, 0.08, 16))
    p.cloud("shoe-bed", "shoe", "shoe", 5, (0.15, 0.1, 0, 0.15, 0.13, 16), (0.15, 0.132, 0, 0.15, 0.13, 16))
    p.cloud("shoe-cheek-minus-13", "shoe", "shoe", 6, (0.15, 0.12, -0.108, 0.15, 0.022, 16), (0.15, 0.52, -0.108, 0.15, 0.022, 16))
    p.cloud("shoe-cheek-9", "shoe", "shoe", 6, (0.15, 0.12, 0.107, 0.15, 0.022, 16), (0.15, 0.52, 0.107, 0.15, 0.022, 16))
    p.cloud("timber-0", "bearer-1", "foot", 2, (1, 0, 0, 0.06, 0.5, 16), (1, 0.12, 0, 0.06, 0.5, 16))
    p.cloud("timber-1", "bearer-2", "foot", 2, (6, 0, 0, 0.06, 0.5, 16), (6, 0.12, 0, 0.06, 0.5, 16))
    p.cloud("timber-2", "bearer-3", "foot", 2, (11, 0, 0, 0.06, 0.5, 16), (11, 0.12, 0, 0.06, 0.5, 16))
    p.cloud("choker-a-minus-11", "choker-a", "band", 7, (2.77, 0.085, -0.0975, 0.017, 0.0175, 16), (2.77, 1.155, -0.0975, 0.017, 0.0175, 16))
    p.cloud("choker-a-8", "choker-a", "band", 7, (2.77, 0.085, 0.0975, 0.017, 0.0175, 16), (2.77, 1.155, 0.0975, 0.017, 0.0175, 16))
    p.cloud("loose-a", "sling-leg-a", "band", 7, (4.77, 1.12, 0.0405, 2, 0.0175, 16), (4.77, 1.155, 0.0405, 2, 0.0175, 16))
    p.cloud("choker-b-minus-11", "choker-b", "band", 7, (8.77, 0.085, -0.0975, 0.017, 0.0175, 16), (8.77, 1.155, -0.0975, 0.017, 0.0175, 16))
    p.cloud("choker-b-8", "choker-b", "band", 7, (8.77, 0.085, 0.0975, 0.017, 0.0175, 16), (8.77, 1.155, 0.0975, 0.017, 0.0175, 16))
    p.cloud("loose-b", "sling-leg-b", "band", 7, (6.77, 1.12, -0.0395, 2, 0.0175, 16), (6.77, 1.155, -0.0395, 2, 0.0175, 16))


def scale100(p):
    p.cloud("lamella-0", "girder", "timber", 4, (6, 0.12, 0, 6, 0.08, 16), (6, 0.23111, 0, 6, 0.08, 16))
    p.cloud("lamella-1", "girder", "grain", 4, (6, 0.23111, 0, 6, 0.08, 16), (6, 0.34222, 0, 6, 0.08, 16))
    p.cloud("lamella-2", "girder", "grain", 4, (6, 0.34222, 0, 6, 0.08, 16), (6, 0.45333, 0, 6, 0.08, 16))
    p.cloud("lamella-3", "girder", "timber", 4, (6, 0.45333, 0, 6, 0.08, 16), (6, 0.56444, 0, 6, 0.08, 16))
    p.cloud("lamella-4", "girder", "grain", 4, (6, 0.56444, 0, 6, 0.08, 16), (6, 0.67556, 0, 6, 0.08, 16))
    p.cloud("lamella-5", "girder", "grain", 4, (6, 0.67556, 0, 6, 0.08, 16), (6, 0.78667, 0, 6, 0.08, 16))
    p.cloud("lamella-6", "girder", "timber", 4, (6, 0.78667, 0, 6, 0.08, 16), (6, 0.89778, 0, 6, 0.08, 16))
    p.cloud("lamella-7", "girder", "grain", 4, (6, 0.89778, 0, 6, 0.08, 16), (6, 1.00889, 0, 6, 0.08, 16))
    p.cloud("lamella-8", "girder", "grain", 4, (6, 1.00889, 0, 6, 0.08, 16), (6, 1.12, 0, 6, 0.08, 16))
    p.cloud("shoe-bed", "shoe", "shoe", 5, (0.15, 0.1, 0, 0.15, 0.13, 16), (0.15, 0.132, 0, 0.15, 0.13, 16))
    p.cloud("shoe-cheek-minus-13", "shoe", "shoe", 6, (0.15, 0.12, -0.108, 0.15, 0.022, 16), (0.15, 0.52, -0.108, 0.15, 0.022, 16))
    p.cloud("shoe-cheek-9", "shoe", "shoe", 6, (0.15, 0.12, 0.107, 0.15, 0.022, 16), (0.15, 0.52, 0.107, 0.15, 0.022, 16))
    p.cloud("timber-0", "bearer-1", "foot", 2, (1, 0, 0, 0.06, 0.5, 16), (1, 0.12, 0, 0.06, 0.5, 16))
    p.cloud("timber-1", "bearer-2", "foot", 2, (6, 0, 0, 0.06, 0.5, 16), (6, 0.12, 0, 0.06, 0.5, 16))
    p.cloud("timber-2", "bearer-3", "foot", 2, (11, 0, 0, 0.06, 0.5, 16), (11, 0.12, 0, 0.06, 0.5, 16))
    p.cloud("choker-a-minus-11", "choker-a", "band", 7, (2.77, 0.085, -0.0975, 0.017, 0.0175, 16), (2.77, 1.155, -0.0975, 0.017, 0.0175, 16))
    p.cloud("choker-a-8", "choker-a", "band", 7, (2.77, 0.085, 0.0975, 0.017, 0.0175, 16), (2.77, 1.155, 0.0975, 0.017, 0.0175, 16))
    p.cloud("loose-a", "sling-leg-a", "band", 7, (4.77, 1.12, 0.0405, 2, 0.0175, 16), (4.77, 1.155, 0.0405, 2, 0.0175, 16))
    p.cloud("choker-b-minus-11", "choker-b", "band", 7, (8.77, 0.085, -0.0975, 0.017, 0.0175, 16), (8.77, 1.155, -0.0975, 0.017, 0.0175, 16))
    p.cloud("choker-b-8", "choker-b", "band", 7, (8.77, 0.085, 0.0975, 0.017, 0.0175, 16), (8.77, 1.155, 0.0975, 0.017, 0.0175, 16))
    p.cloud("loose-b", "sling-leg-b", "band", 7, (6.77, 1.12, -0.0395, 2, 0.0175, 16), (6.77, 1.155, -0.0395, 2, 0.0175, 16))


def scale200(p):
    p.cloud("lamella-0", "girder", "timber", 4, (6, 0.12, 0, 6, 0.08, 16), (6, 0.32, 0, 6, 0.08, 16))
    p.cloud("lamella-1", "girder", "grain", 4, (6, 0.32, 0, 6, 0.08, 16), (6, 0.52, 0, 6, 0.08, 16))
    p.cloud("lamella-2", "girder", "grain", 4, (6, 0.52, 0, 6, 0.08, 16), (6, 0.72, 0, 6, 0.08, 16))
    p.cloud("lamella-3", "girder", "timber", 4, (6, 0.72, 0, 6, 0.08, 16), (6, 0.92, 0, 6, 0.08, 16))
    p.cloud("lamella-4", "girder", "grain", 4, (6, 0.92, 0, 6, 0.08, 16), (6, 1.12, 0, 6, 0.08, 16))
    p.cloud("shoe-bed", "shoe", "shoe", 5, (0.15, 0.1, 0, 0.15, 0.13, 16), (0.15, 0.132, 0, 0.15, 0.13, 16))
    p.cloud("shoe-cheek-minus-13", "shoe", "shoe", 6, (0.15, 0.12, -0.108, 0.15, 0.022, 16), (0.15, 0.52, -0.108, 0.15, 0.022, 16))
    p.cloud("shoe-cheek-9", "shoe", "shoe", 6, (0.15, 0.12, 0.107, 0.15, 0.022, 16), (0.15, 0.52, 0.107, 0.15, 0.022, 16))
    p.cloud("timber-0", "bearer-1", "foot", 2, (1, 0, 0, 0.06, 0.5, 16), (1, 0.12, 0, 0.06, 0.5, 16))
    p.cloud("timber-1", "bearer-2", "foot", 2, (6, 0, 0, 0.06, 0.5, 16), (6, 0.12, 0, 0.06, 0.5, 16))
    p.cloud("timber-2", "bearer-3", "foot", 2, (11, 0, 0, 0.06, 0.5, 16), (11, 0.12, 0, 0.06, 0.5, 16))
    p.cloud("choker-a-minus-11", "choker-a", "band", 7, (2.77, 0.085, -0.0975, 0.017, 0.0175, 16), (2.77, 1.155, -0.0975, 0.017, 0.0175, 16))
    p.cloud("choker-a-8", "choker-a", "band", 7, (2.77, 0.085, 0.0975, 0.017, 0.0175, 16), (2.77, 1.155, 0.0975, 0.017, 0.0175, 16))
    p.cloud("loose-a", "sling-leg-a", "band", 7, (4.77, 1.12, 0.0405, 2, 0.0175, 16), (4.77, 1.155, 0.0405, 2, 0.0175, 16))
    p.cloud("choker-b-minus-11", "choker-b", "band", 7, (8.77, 0.085, -0.0975, 0.017, 0.0175, 16), (8.77, 1.155, -0.0975, 0.017, 0.0175, 16))
    p.cloud("choker-b-8", "choker-b", "band", 7, (8.77, 0.085, 0.0975, 0.017, 0.0175, 16), (8.77, 1.155, 0.0975, 0.017, 0.0175, 16))
    p.cloud("loose-b", "sling-leg-b", "band", 7, (6.77, 1.12, -0.0395, 2, 0.0175, 16), (6.77, 1.155, -0.0395, 2, 0.0175, 16))


def scale500(p):
    p.cloud("lamella-0", "girder", "timber", 4, (6, 0.12, 0, 6, 0.08, 16), (6, 0.45333, 0, 6, 0.08, 16))
    p.cloud("lamella-1", "girder", "grain", 4, (6, 0.45333, 0, 6, 0.08, 16), (6, 0.78667, 0, 6, 0.08, 16))
    p.cloud("lamella-2", "girder", "grain", 4, (6, 0.78667, 0, 6, 0.08, 16), (6, 1.12, 0, 6, 0.08, 16))
    p.cloud("shoe-bed", "shoe", "shoe", 5, (0.15, 0.1, 0, 0.15, 0.13, 16), (0.15, 0.132, 0, 0.15, 0.13, 16))
    p.cloud("shoe-cheek-minus-13", "shoe", "shoe", 6, (0.15, 0.12, -0.108, 0.15, 0.022, 16), (0.15, 0.52, -0.108, 0.15, 0.022, 16))
    p.cloud("shoe-cheek-9", "shoe", "shoe", 6, (0.15, 0.12, 0.107, 0.15, 0.022, 16), (0.15, 0.52, 0.107, 0.15, 0.022, 16))
    p.cloud("timber-0", "bearer-1", "foot", 2, (1, 0, 0, 0.06, 0.5, 16), (1, 0.12, 0, 0.06, 0.5, 16))
    p.cloud("timber-1", "bearer-2", "foot", 2, (6, 0, 0, 0.06, 0.5, 16), (6, 0.12, 0, 0.06, 0.5, 16))
    p.cloud("timber-2", "bearer-3", "foot", 2, (11, 0, 0, 0.06, 0.5, 16), (11, 0.12, 0, 0.06, 0.5, 16))
    p.cloud("choker-a-minus-11", "choker-a", "band", 7, (2.77, 0.085, -0.0975, 0.017, 0.0175, 16), (2.77, 1.155, -0.0975, 0.017, 0.0175, 16))
    p.cloud("choker-a-8", "choker-a", "band", 7, (2.77, 0.085, 0.0975, 0.017, 0.0175, 16), (2.77, 1.155, 0.0975, 0.017, 0.0175, 16))
    p.cloud("loose-a", "sling-leg-a", "band", 7, (4.77, 1.12, 0.0405, 2, 0.0175, 16), (4.77, 1.155, 0.0405, 2, 0.0175, 16))
    p.cloud("choker-b-minus-11", "choker-b", "band", 7, (8.77, 0.085, -0.0975, 0.017, 0.0175, 16), (8.77, 1.155, -0.0975, 0.017, 0.0175, 16))
    p.cloud("choker-b-8", "choker-b", "band", 7, (8.77, 0.085, 0.0975, 0.017, 0.0175, 16), (8.77, 1.155, 0.0975, 0.017, 0.0175, 16))
    p.cloud("loose-b", "sling-leg-b", "band", 7, (6.77, 1.12, -0.0395, 2, 0.0175, 16), (6.77, 1.155, -0.0395, 2, 0.0175, 16))


draw("🧱️components/reclaimed-glulam-girder", "girder", PALETTE, [["Recovered glulam girder with its steel shoe","Geborgener Brettschichtträger mit Stahlschuh"],["Twelve metre span resting on three bearers","Zwölf Meter Spannweite auf drei Unterlagen"]], [
    (50, scale50, [6,0,6,0.5,0.022], ["Weathered lamella edges","Verwitterte Lamellenkanten"], ["Glue-line hair cracks","Feine Risse der Leimfugen"]),
    (100, scale100, [6,0,6,0.5,0.022], ["Grouped ochre laminations","Gruppierte Ockerlamellen"], ["Glue-line hair cracks","Feine Risse der Leimfugen"]),
    (200, scale200, [6,0,6,0.5,0.022], ["Shoe and choker straps","Schuh und Schlinggurte"], ["Glue-line hair cracks","Feine Risse der Leimfugen"]),
    (500, scale500, [6,0,6,0.5,0.022], ["Long timber silhouette","Lange Holzsilhouette"], ["Glue-line hair cracks","Feine Risse der Leimfugen"]),
])
