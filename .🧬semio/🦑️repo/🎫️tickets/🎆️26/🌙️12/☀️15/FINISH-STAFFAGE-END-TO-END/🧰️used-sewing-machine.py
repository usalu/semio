"""used-sewing-machine 1:500: the realistic drawing and the five styled drawings, every number authored here. Run: python3 <this> [--write]"""
import sys, importlib.util, os
spec = importlib.util.spec_from_file_location("lib", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b11_lib.py")); L = importlib.util.module_from_spec(spec); spec.loader.exec_module(L)
T = L.T2
SLUG = "used-sewing-machine"; K = "500"; VALID = {"minDenominator": 350, "maxDenominator": 1000}

# ---- realistic (1.6 x 1.2 x 2.3 mm): the table as a portal with the blanket in its top, the machine as a stepped block (side) / C-shaped arm (front), the hood with its handle, the pedal ----
def sh(i, bone, z, tone, mat, reg, pts):
    o = {"id": i, "bone": bone, "role": "body", "z": z, "filled": True, "tone": tone, "material": mat}
    o.update({"regions": reg} if isinstance(reg, list) else {"region": reg}); o.update({"kind": "poly", "points": pts, "closed": True})
    return o
def box(x0, y0, x1, y1): return [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
TR = ["table-top", "table-frame", "blanket"]
MR = ["housing", "lamp-cover", "handwheel", "dials", "needle-foot", "thread-spool", "fabric", "base-board"]
PR = ["pedal", "cable"]
REAL = {
    "status": "authored", "denominator": 500, "validRange": VALID,
    "pens": {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, "hatches": [],
    "geometry": {
        # elevation: bone-local (u, v); table origin (-0.44, 0.75), case (-0.12, 0.778), hood (-0.385, 0.937), pedal (0.15, 0.779)
        "elevation": [
            sh("table", "table", 1, 0.55, "beech-lacquered", TR, [[0.03, -0.75], [0.105, -0.75], [0.105, -0.115], [0.695, -0.115], [0.695, -0.75], [0.77, -0.75], [0.77, -0.025], [0.8, -0.025], [0.8, 0], [0.76, 0], [0.76, 0.012], [0.04, 0.012], [0.04, 0], [0, 0], [0, -0.025], [0.03, -0.025]]),
            sh("machine", "case", 2, 0.8, "cast-aluminium", MR, [[0, -0.016], [0.24, -0.016], [0.24, 0.083], [0.19, 0.083], [0.19, 0.2985], [0.04, 0.2985], [0.04, 0.083], [0, 0.083]]),
            sh("hood", "hood", 3, 0.9, "abs-ivory", "hood", [[0, -0.175], [0.24, -0.175], [0.24, 0.175], [0.1575, 0.175], [0.1575, 0.207], [0.0825, 0.207], [0.0825, 0.175], [0, 0.175]]),
            sh("pedal", "pedal", 4, 0.3, "abs-brown", PR, box(0, -0.017, 0.12, 0.058)),
        ],
        # front: paper x = world z, y = world y
        "front": [
            sh("table", "table", 1, 0.55, "beech-lacquered", TR, [[-0.27, 0], [-0.195, 0], [-0.195, 0.635], [0.195, 0.635], [0.195, 0], [0.27, 0], [0.27, 0.725], [0.3, 0.725], [0.3, 0.75], [0.28, 0.75], [0.28, 0.762], [-0.28, 0.762], [-0.28, 0.75], [-0.3, 0.75], [-0.3, 0.725], [-0.27, 0.725]]),
            sh("hood", "hood", 2, 0.9, "abs-ivory", "hood", [[-0.225, 0.762], [0.225, 0.762], [0.225, 1.112], [0.08, 1.112], [0.08, 1.144], [-0.08, 1.144], [-0.08, 1.112], [-0.225, 1.112]]),
            sh("machine", "case", 3, 0.8, "cast-aluminium", MR, [[-0.225, 0.762], [0.225, 0.762], [0.225, 0.861], [0.185, 0.861], [0.185, 1.0765], [-0.2, 1.0765], [-0.2, 0.9115], [-0.105, 0.9115], [-0.105, 1.0015], [0.06, 1.0015], [0.06, 0.861], [-0.225, 0.861]]),
            sh("pedal", "pedal", 4, 0.3, "abs-brown", PR, box(-0.073, 0.762, 0.028, 0.837)),
        ],
        # plan: x = world x, y = world z
        "plan": [
            sh("table", "table", 1, 0.55, "laminate-chipboard", TR, box(-0.44, -0.3, 0.36, 0.3)),
            sh("machine", "case", 2, 0.8, "cast-aluminium", MR, box(-0.12, -0.225, 0.12, 0.225)),
            sh("hood", "hood", 3, 0.9, "abs-ivory", "hood", box(-0.385, -0.225, -0.145, 0.225)),
            sh("pedal", "pedal", 4, 0.3, "abs-brown", PR, box(0.15, -0.073, 0.27, 0.028)),
        ],
    },
    "decisions": {
        "silhouette": T("Sewing-table sign 1.6 x 2.3 mm: the table as a portal on two leg pairs, on it the lifted hood with its handle bump, the machine (a stepped block from the side, its free arm as a C from the front) and the pedal block.", "Nähtischzeichen 1,6 x 2,3 mm: der Tisch als Portal auf zwei Beinpaaren, darauf die abgehobene Haube mit ihrem Griffhöcker, die Maschine (von der Seite ein gestufter Block, von vorn ihr Freiarm als C) und der Pedalblock."),
        "retained": T("Overall 0.80 x 0.60 x 1.144 m, table height 0.75 m, the free arm with its throat of 0.165 x 0.14 m, the hood beside the machine, the pedal on the table; machine, hood and pedal stay on their own bones.", "Gesamtmaß 0,80 x 0,60 x 1,144 m, Tischhöhe 0,75 m, der Freiarm mit seinem Durchgang von 0,165 x 0,14 m, die Haube neben der Maschine, das Pedal auf dem Tisch; Maschine, Haube und Pedal bleiben an ihren eigenen Knochen."),
        "merged": T("Top, apron, four legs and blanket into one table; base board, pillar, arm, head, handwheel, dials, needle foot, spool and fabric into one machine; hood and handle; pedal and cable.", "Platte, Zarge, vier Beine und Decke zu einem Tisch; Grundbrett, Säule, Arm, Kopf, Handrad, Wähler, Nähfuß, Spule und Stoff zu einer Maschine; Haube und Griff; Pedal und Kabel."),
        "omitted": T("Needle, presser foot, take-up lever, dials, handwheel, spool, cable and every edge below 75 mm.", "Nadel, Nähfuß, Fadenhebel, Wähler, Handrad, Spule, Kabel und jede Kante unter 75 mm."),
        "thinElements": T("The 12 mm blanket and the 25 mm top are part of the table shape; the 75 mm legs and the 75 mm pedal (0.15 mm) print at 0.33 mm with the 0.18 mm outline.", "Die 12-mm-Decke und die 25-mm-Platte sind Teil der Tischform; die 75-mm-Beine und das 75-mm-Pedal (0,15 mm) drucken mit der 0,18-mm-Kontur mit 0,33 mm."),
        "hatching": T("No hatches.", "Keine Schraffuren."),
        "styles": T("Body pen 0.18 mm.", "Körperstift 0,18 mm."),
        "overlays": T("Overlays colour table, machine and pedal with the area-weighted value of their merged regions (labelled merged); the hood keeps its own.", "Überlagerungen färben Tisch, Maschine und Pedal mit dem flächengewichteten Wert ihrer verschmolzenen Regionen (als verschmolzen bezeichnet); die Haube behält ihren eigenen."),
    },
}

TX = (-0.44, 0.36); TZ = (-0.3, 0.3)
def legs(sw, x0, x1, z0, z1, top, w):
    return [("leg-" + n, "table", sw, X, (0, top), Z) for n, X, Z in (("rear-near", (x0, x0 + w), (z0, z0 + w)), ("rear-far", (x0, x0 + w), (z1 - w, z1)), ("front-near", (x1 - w, x1), (z0, z0 + w)), ("front-far", (x1 - w, x1), (z1 - w, z1)))]
PARTS = {
    "goofy": legs("shade", -0.406, 0.327, -0.264, 0.264, 0.738, 0.034) + [
        ("tabletop", "table", "sunflower", TX, (0.712, 0.75), TZ),
        ("blanket", "blanket", "cherry", (-0.393, 0.303), (0.75, 0.762), (-0.258, 0.258)),
        ("case-base", "case", "shade", (-0.111, 0.249), (0.775, 0.811), (-0.105, 0.105)),
        ("bed", "machine", "cream", (-0.08, 0.238), (0.816, 0.866), (-0.078, 0.078)),
        ("column", "machine", "cream", (0.142, 0.234), (0.855, 1.035), (-0.071, 0.071)),
        ("arm", "machine", "cream", (-0.012, 0.227), (0.951, 1.085), (-0.069, 0.069)),
        ("flywheel", "handwheel", "shade", (0.216, 0.26), (0.982, 1.086), (-0.054, 0.054), {"axis": "x", "exponent": 2}),
        ("spool", "machine", "cherry", (0.128, 0.166), (1.072, 1.136), (-0.018, 0.018)),
        ("hood", "hood", "shade", (-0.403, -0.117), (0.78, 1.084), (-0.093, 0.093)),
        ("hood-handle", "hood", "ink", (-0.31, -0.205), (1.084, 1.118), (-0.013, 0.013)),
        ("pedal", "pedal", "cherry", (0.172, 0.304), (0.769, 0.811), (0.127, 0.219)),
    ],
    "aquarell": legs("burnt-sienna-pale", -0.409, 0.329, -0.269, 0.269, 0.727, 0.044) + [
        ("apron", "table", "burnt-sienna-pale", (-0.4, 0.32), (0.639, 0.725), (-0.268, 0.268)),
        ("tabletop", "table", "yellow-ochre-pale", TX, (0.725, 0.75), TZ),
        ("blanket", "blanket", "ultramarine-pale", (-0.4, 0.32), (0.75, 0.762), (-0.28, 0.28)),
        ("machine-case", "case", "sepia", (-0.12, 0.12), (0.762, 0.786), (-0.225, 0.225)),
        ("bed", "machine", "sap-green-pale", (-0.09, 0.09), (0.786, 0.861), (-0.2, 0.185)),
        ("pillar", "machine", "sap-green-pale", (-0.08, 0.072), (0.86, 1.01), (0.06, 0.188)),
        ("upper-arm", "machine", "sap-green-pale", (-0.07, 0.05), (1.001, 1.076), (-0.11, 0.185)),
        ("needle-head", "machine", "sap-green-pale", (-0.074, 0.064), (0.911, 1.076), (-0.192, -0.108)),
        ("handwheel", "handwheel", "neutral-tint-pale", (-0.045, 0.025), (1.001, 1.071), (0.186, 0.206), {"axis": "z", "exponent": 2}),
        ("hood", "hood", "paper", (-0.385, -0.145), (0.762, 1.111), (-0.225, 0.225)),
        ("hood-grip", "hood", "sepia", (-0.275, -0.255), (1.11, 1.144), (-0.08, 0.08)),
        ("foot-pedal", "pedal", "sepia", (0.15, 0.27), (0.762, 0.806), (-0.07, 0.025)),
    ],
    "manga": legs("white", -0.408, 0.329, -0.273, 0.273, 0.727, 0.038) + [
        ("top", "table", "white", TX, (0.726, 0.75), TZ),
        ("blanket", "blanket", "tone-light", (-0.401, 0.315), (0.75, 0.762), (-0.255, 0.255)),
        ("base", "case", "tone-dark", (-0.12, 0.305), (0.768, 0.802), (-0.105, 0.105)),
        ("bed", "machine", "white", (-0.093, 0.293), (0.804, 0.85), (-0.087, 0.087)),
        ("pillar", "machine", "white", (0.144, 0.291), (0.839, 1.106), (-0.081, 0.081)),
        ("arm", "machine", "white", (-0.05, 0.221), (0.972, 1.126), (-0.064, 0.064)),
        ("handwheel", "handwheel", "tone-dark", (0.177, 0.261), (0.996, 1.08), (-0.091, -0.065), {"axis": "z", "exponent": 2}),
        ("hood", "hood", "white", (-0.41, -0.164), (0.762, 1.074), (-0.098, 0.098)),
        ("hood-handle", "hood", "black", (-0.324, -0.245), (1.071, 1.095), (-0.013, 0.013)),
        ("pedal", "pedal", "tone-dark", (0.142, 0.274), (0.773, 0.813), (0.109, 0.199)),
    ],
    "futuristic": [
        ("leg-l", "table", "hull-deep", (-0.403, 0.316), (0, 0.712), (-0.266, -0.235), {"chamfer": 0.03}),
        ("leg-r", "table", "hull-deep", (-0.403, 0.316), (0, 0.712), (0.235, 0.266), {"chamfer": 0.03}),
        ("top", "table", "hull-lift", TX, (0.707, 0.75), TZ, {"chamfer": 0.01}),
        ("blanket", "blanket", "hull-deep", (-0.4, 0.319), (0.75, 0.762), (-0.28, 0.28), {"chamfer": 0.002}),
        ("lower-case", "case", "hull", (-0.12, 0.12), (0.762, 0.786), (-0.225, 0.225), {"chamfer": 0.005}),
        ("bed", "machine", "hull-lift", (-0.09, 0.09), (0.786, 0.861), (-0.2, 0.185), {"chamfer": 0.015}),
        ("pillar", "machine", "hull", (-0.065, 0.069), (0.853, 1.095), (0.082, 0.177), {"chamfer": 0.02}),
        ("arm", "machine", "hull-lift", (-0.066, 0.068), (1.012, 1.116), (-0.177, 0.157), {"chamfer": 0.02}),
        ("presser", "presser", "cyan", (-0.014, 0.026), (0.863, 1.012), (-0.157, -0.142), {"chamfer": 0.004}),
        ("wheel", "handwheel", "holo", (-0.045, 0.025), (1.001, 1.071), (0.185, 0.205), {"axis": "z", "exponent": 2}),
        ("hood", "hood", "hull", (-0.385, -0.145), (0.762, 1.144), (-0.225, 0.225), {"chamfer": 0.04}),
        ("pedal", "pedal", "hull-deep", (0.15, 0.27), (0.762, 0.806), (-0.07, 0.025), {"chamfer": 0.008}),
    ],
    "retro": legs("burnt-orange-flat", -0.41, 0.33, -0.27, 0.27, 0.725, 0.045) + [
        ("apron", "table", "mustard-flat", (-0.405, 0.318), (0.652, 0.725), (-0.262, 0.259)),
        ("table-top", "table", "mustard-flat", TX, (0.725, 0.75), TZ),
        ("folded-blanket", "blanket", "teal-flat", (-0.4, 0.32), (0.75, 0.762), (-0.28, 0.28)),
        ("case-board", "case", "brown-black", (-0.12, 0.12), (0.762, 0.786), (-0.225, 0.225)),
        ("machine-bed", "machine", "cream", (-0.09, 0.09), (0.786, 0.861), (-0.1995, 0.1845)),
        ("right-pillar", "machine", "cream", (-0.075, 0.073), (0.858, 1.009), (0.059, 0.185)),
        ("cross-arm", "machine", "cream", (-0.07, 0.05), (1.001, 1.076), (-0.109, 0.185)),
        ("needle-head", "machine", "mustard-flat", (-0.075, 0.065), (0.911, 1.076), (-0.192, -0.105)),
        ("side-flywheel", "handwheel", "brown-black", (-0.045, 0.025), (1.001, 1.071), (0.185, 0.205), {"axis": "z", "exponent": 2}),
        ("carry-case", "hood", "mustard-flat", (-0.385, -0.145), (0.762, 1.112), (-0.225, 0.225)),
        ("case-handle", "hood", "brown-black", (-0.272, -0.258), (1.109, 1.144), (-0.083, 0.083)),
        ("pedal-casing", "pedal", "teal-flat", (0.15, 0.27), (0.762, 0.806), (-0.07, 0.025)),
    ],
}
DEC = {
    "goofy": (T("A chubby cream sewing machine with a cherry spool sits on a sunflower table over a cherry blanket.", "Eine pummelige helle Nähmaschine mit kirschroter Spule sitzt auf einem sonnengelben Tisch über einer kirschroten Decke."), T("Fat flywheel, dark hood with its ink handle and the cherry pedal keep their 1:200 girth.", "Dickes Handrad, dunkle Haube mit ihrem tintenschwarzen Griff und das kirschrote Pedal behalten ihren Umfang aus 1:200."), T("Bed, column and arm as three blobs.", "Bett, Säule und Arm als drei Kleckse."), T("Needle, presser, take-up, cloth, treads and cord.", "Nadel, Nähfuß, Fadenhebel, Stoff, Trittrillen und Kabel.")),
    "aquarell": (T("A sap-green sewing machine beside its paper-white hood on an ochre table", "Eine saftgrüne Nähmaschine neben ihrer papierweißen Haube auf einem ockerfarbenen Tisch"), T("The free arm reaches over the pale ultramarine blanket", "Der Freiarm reicht über die blass ultramarinblaue Decke"), T("Bed, pillar, arm and head as four green washes, pedal and tread as one sepia stroke", "Bett, Säule, Arm und Kopf als vier grüne Lasuren, Pedal und Tritt als ein Sepiastrich"), T("Needle, foot and spool sink into the paper", "Nadel, Fuß und Spule versinken im Papier")),
    "manga": (T("White sewing machine with a dark handwheel beside its white hood on a white table.", "Weiße Nähmaschine mit dunklem Handrad neben ihrer weißen Haube auf einem weißen Tisch."), T("Toned blanket, dark base and dark pedal set the machine off.", "Getönte Decke, dunkler Sockel und dunkles Pedal heben die Maschine ab."), T("Bed, pillar and arm as three blocks.", "Bett, Säule und Arm als drei Blöcke."), T("Needle, foot and cable.", "Nadel, Fuß und Kabel.")),
    "futuristic": (T("Sewing pod with a chamfered hood hull on a slab table", "Näh-Kapsel mit gefastem Haubenrumpf auf einem Scheibentisch"), T("Cyan presser under the lifted arm, holo wheel at its end", "Cyanfarbener Nähfuß unter dem aufgehellten Arm, Holo-Rad an seinem Ende"), T("Two leg panels, four machine blocks", "Zwei Beinscheiben, vier Maschinenblöcke"), T("Needle", "Nadel")),
    "retro": (T("Second-hand sewing machine with its carry case on a beech table.", "Gebrauchte Nähmaschine mit ihrem Tragekoffer auf einem Buchentisch."), T("Cream machine with a mustard needle head, mustard case and teal pedal on a teal blanket.", "Cremefarbene Maschine mit senffarbenem Nadelkopf, senffarbenem Koffer und petrolfarbenem Pedal auf einer petrolfarbenen Decke."), T("4 apron rails as 1 box, 5 case panels as 1 box.", "4 Zargen als 1 Kasten, 5 Kofferwände als 1 Kasten."), T("Dials, spool, needle, presser, take-up lever, cloth and cord are omitted.", "Wähler, Spule, Nadel, Nähfuß, Fadenhebel, Stoff und Kabel entfallen.")),
}
if __name__ == "__main__":
    L.main(SLUG, K, VALID, REAL, PARTS, DEC, sys.argv)
