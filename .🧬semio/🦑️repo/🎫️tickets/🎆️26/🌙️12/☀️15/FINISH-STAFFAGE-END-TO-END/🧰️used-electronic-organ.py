"""used-electronic-organ 1:500: the realistic drawing and the five styled drawings, every number authored here. Run: python3 <this> [--write]"""
import sys, importlib.util, os
spec = importlib.util.spec_from_file_location("lib", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b11_lib.py")); L = importlib.util.module_from_spec(spec); spec.loader.exec_module(L)
T = L.T2
SLUG = "used-electronic-organ"; K = "500"; VALID = {"minDenominator": 350, "maxDenominator": 1000}

# ---- realistic (2.0 x 2.2 x 2.2 mm): console with its sloped top and overhanging key desk, keys band, grille field, folded pedalboard, dolly under it, bench before it ----
def S(z0, z1): return {"kind": "extruded", "sweep": "w", "z0": z0, "z1": z1}
def sh(i, bone, z, tone, mat, reg, pts, solid=None):
    o = {"id": i, "bone": bone, "role": "body", "z": z, "filled": True, "tone": tone, "material": mat}
    o.update({"regions": reg} if isinstance(reg, list) else {"region": reg}); o.update({"kind": "poly", "points": pts, "closed": True})
    if solid: o["solid"] = solid
    return o
def box(x0, y0, x1, y1): return [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
# cabinet bone: origin (0, 0.125), u up, v = -x
CONSOLE = [[0, 0.275], [0, -0.255], [0.05, -0.255], [0.09, -0.215], [0.6, -0.215], [0.6, -0.275], [0.735, -0.275], [0.983, 0.03], [0.983, 0.275]]
KEYS = box(0.6, -0.275, 0.735, -0.1); GRILLE = box(0.025, 0.031, 0.6, 0.05); PEDALS = box(0, 0, 0.25, 0.085)
BENCH_E = [[0, -0.145], [0.45, -0.145], [0.45, -0.16], [0.575, -0.16], [0.575, 0.16], [0.45, 0.16], [0.45, 0.145], [0, 0.145], [0, 0.07], [0.45, 0.07], [0.45, -0.07], [0, -0.07]]
BENCH_F = [[-0.41, 0], [-0.335, 0], [-0.335, 0.45], [0.275, 0.45], [0.275, 0], [0.35, 0], [0.35, 0.45], [0.37, 0.45], [0.37, 0.575], [-0.43, 0.575], [-0.43, 0.45], [-0.41, 0.45]]
CR = ["cabinet-veneer", "back-panel", "control-panels"]
REAL = {
    "status": "authored", "denominator": 500, "validRange": VALID,
    "pens": {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, "hatches": [],
    "geometry": {
        "elevation": [
            sh("dolly", "dolly", 1, 0.6, "dolly-beech", "dolly", box(0, -0.111, 0.45, 0.014)),
            sh("pedalboard", "pedalboard", 2, 0.5, "pedal-beech", "pedals", PEDALS, S(-0.42, 0.08)),
            sh("bench", "bench", 3, 0.4, "bench-beech", "bench", BENCH_E),
            sh("console", "cabinet", 4, 0.45, "veneer-aged", CR + ["grille-panel", "keys"], CONSOLE, S(-0.55, 0.55)),
        ],
        "front": [
            sh("dolly", "dolly", 1, 0.6, "dolly-beech", "dolly", box(-0.3, 0, 0.3, 0.125)),
            sh("console", "cabinet", 2, 0.45, "veneer-aged", CR, CONSOLE, S(-0.55, 0.55)),
            sh("grille", "cabinet", 3, 0.25, "grille-cloth", "grille-panel", GRILLE, S(-0.475, 0.475)),
            sh("keys", "cabinet", 4, 0.85, "key-acrylic-yellowed", "keys", KEYS, S(-0.475, 0.475)),
            sh("pedalboard", "pedalboard", 5, 0.5, "pedal-beech", "pedals", PEDALS, S(-0.42, 0.08)),
            sh("bench", "bench", 6, 0.4, "bench-beech", "bench", BENCH_F),
        ],
        "plan": [
            sh("dolly", "dolly", 1, 0.6, "dolly-beech", "dolly", box(-0.345, -0.3, 0.105, 0.3)),
            sh("pedalboard", "pedalboard", 2, 0.5, "pedal-beech", "pedals", PEDALS, S(-0.42, 0.08)),
            sh("bench", "bench", 3, 0.4, "bench-vinyl", "bench", box(0.33, -0.43, 0.65, 0.37)),
            sh("console", "cabinet", 4, 0.45, "veneer-aged", CR + ["grille-panel"], CONSOLE, S(-0.55, 0.55)),
            sh("keys", "cabinet", 5, 0.85, "key-acrylic-yellowed", "keys", KEYS, S(-0.475, 0.475)),
        ],
    },
    "decisions": {
        "silhouette": T("Organ sign 2.0 x 2.2 mm: the console with its sloped top and the key desk overhanging the front, the dolly as a slab under it and the bench as a small portal before it; from above the light key band tells the organ from a cupboard.", "Orgelzeichen 2,0 x 2,2 mm: die Konsole mit ihrer geneigten Oberseite und dem vorn überkragenden Spieltisch, der Rollwagen als Scheibe darunter und die Bank als kleines Portal davor; von oben unterscheidet das helle Tastenband die Orgel von einem Schrank."),
        "retained": T("Overall 0.995 x 1.10 x 1.108 m, console depth 0.55 m, key desk at 0.725 m, the grille field between the cheeks, the pedalboard folded up on its hinge, the bench 0.575 m high.", "Gesamtmaß 0,995 x 1,10 x 1,108 m, Konsolentiefe 0,55 m, Spieltisch auf 0,725 m, das Grillfeld zwischen den Wangen, das an seinem Scharnier hochgeklappte Pedal, die Bank 0,575 m hoch."),
        "merged": T("Cabinet, cheeks, back and control panels into one console; both manuals into one key band; thirteen pedals into one board; bench top and four legs into one portal; dolly frame and castors into one slab.", "Gehäuse, Wangen, Rückwand und Bedienfelder zu einer Konsole; beide Manuale zu einem Tastenband; dreizehn Pedale zu einem Brett; Bankplatte und vier Beine zu einem Portal; Rollwagenrahmen und Rollen zu einer Scheibe."),
        "omitted": T("Swell shoe, key cover, single keys, tabs, castors and every edge below 75 mm.", "Schwelltritt, Tastendeckel, einzelne Tasten, Registerwippen, Rollen und jede Kante unter 75 mm."),
        "thinElements": T("The 75 mm bench legs and the 85 mm pedalboard (0.15 and 0.17 mm) print at 0.33 and 0.35 mm with the 0.18 mm outline; the 19 mm grille slab is seen on its 0.95 m face only.", "Die 75-mm-Bankbeine und das 85-mm-Pedal (0,15 und 0,17 mm) drucken mit der 0,18-mm-Kontur mit 0,33 und 0,35 mm; die 19-mm-Grillscheibe ist nur auf ihrer 0,95-m-Fläche zu sehen."),
        "hatching": T("No hatches.", "Keine Schraffuren."),
        "styles": T("Body pen 0.18 mm.", "Körperstift 0,18 mm."),
        "overlays": T("Overlays colour the console with the area-weighted value of its merged regions (labelled merged); keys, grille, pedals, dolly and bench keep their own where they are drawn.", "Überlagerungen färben die Konsole mit dem flächengewichteten Wert ihrer verschmolzenen Regionen (als verschmolzen bezeichnet); Tasten, Grill, Pedale, Rollwagen und Bank behalten ihren eigenen, wo sie gezeichnet sind."),
    },
}

RZ = {"axis": "z", "exponent": 2}
def four(n, bone, sw, Xa, Xb, Y, Za, Zb, o=None):
    return [((n + "-" + s, bone, sw, X, Y, Z) + ((o,) if o else ())) for s, X, Z in (("rear-near", Xa, Za), ("rear-far", Xa, Zb), ("front-near", Xb, Za), ("front-far", Xb, Zb))]
PARTS = {
    "goofy": four("wheel", "dolly", "ink", (-0.309, -0.223), (0.094, 0.18), (0, 0.092), (-0.458, -0.412), (0.412, 0.458), RZ) + [
        ("dolly", "dolly", "sunflower", (-0.339, 0.219), (0.073, 0.139), (-0.51, 0.51)),
        ("cabinet", "cabinet", "shade", (-0.289, 0.079), (0.145, 0.937), (-0.523, 0.523)),
        ("speaker", "cabinet", "cream", (0.072, 0.09), (0.33, 0.728), (-0.403, 0.403)),
        ("manual-lower", "cabinet", "cream", (0.017, 0.171), (0.804, 0.844), (-0.494, 0.494)),
        ("manual-upper", "cabinet", "cream", (-0.132, 0.022), (0.917, 0.957), (-0.494, 0.494)),
        ("cheek-near", "cabinet", "shade", (-0.295, -0.017), (0.883, 1.045), (-0.525, -0.485)),
        ("cheek-far", "cabinet", "shade", (-0.295, -0.017), (0.883, 1.045), (0.485, 0.525)),
        ("cover", "key-cover", "shade", (-0.319, -0.001), (1.013, 1.113), (-0.535, 0.535)),
        ("pedalbase", "pedalboard", "shade", (-0.078, 0.308), (0.133, 0.197), (-0.347, 0.347)),
        ("pedals", "pedalboard", "sunflower", (0.028, 0.282), (0.193, 0.215), (-0.313, 0.313)),
        ("swell", "swell-pedal", "ink", (0.079, 0.235), (0.192, 0.242), (0.306, 0.414)),
    ] + four("bench-leg", "bench", "shade", (0.353, 0.391), (0.591, 0.629), (0.001, 0.473), (-0.265, -0.227), (0.227, 0.265)) + [
        ("cushion", "bench", "cherry", (0.33, 0.65), (0.434, 0.506), (-0.298, 0.298)),
    ],
    "aquarell": four("wheel", "dolly", "neutral-tint", (-0.345, -0.255), (0.015, 0.105), (0, 0.098), (-0.262, -0.218), (0.218, 0.262), RZ) + [
        ("dollyrear", "dolly", "yellow-ochre-pale", (-0.345, -0.255), (0.091, 0.125), (-0.3, 0.3)),
        ("dollyfront", "dolly", "yellow-ochre-pale", (0.015, 0.105), (0.091, 0.125), (-0.3, 0.3)),
        ("back", "cabinet", "burnt-sienna", (-0.278, -0.258), (0.125, 1.108), (-0.533, 0.533)),
        ("grille", "cabinet", "sepia", (-0.05, -0.03), (0.15, 0.721), (-0.529, 0.529)),
        ("key-bed", "cabinet", "burnt-sienna", (-0.05, 0.275), (0.724, 0.803), (-0.532, 0.532)),
        ("lower-whites", "cabinet", "paper", (0.115, 0.265), (0.807, 0.829), (-0.387, 0.223)),
        ("upper-whites", "cabinet", "paper", (0.035, 0.17), (0.89, 0.93), (-0.223, 0.387)),
        ("top-board", "cabinet", "burnt-sienna", (-0.274, -0.03), (1.09, 1.108), (-0.533, 0.533)),
        ("cover", "key-cover", "burnt-sienna", (-0.031, 0.282), (0.86, 1.11), (-0.55, 0.55), {"profile": [(-0.031, 1.092), (-0.015, 1.11), (0.282, 0.878), (0.27, 0.86)]}),
        ("endr", "cabinet", "burnt-sienna", (-0.275, 0.274), (0.125, 1.108), (-0.55, -0.532)),
        ("endl", "cabinet", "burnt-sienna", (-0.275, 0.274), (0.125, 1.108), (0.532, 0.55)),
        ("pedalboard", "pedalboard", "yellow-ochre-pale", (0.012, 0.054), (0.126, 0.372), (-0.42, 0.08)),
        ("swell", "swell-pedal", "sepia", (-0.02, 0.246), (0.158, 0.22), (0.155, 0.25)),
    ] + four("bench-leg", "bench", "burnt-sienna", (0.347, 0.385), (0.597, 0.635), (0, 0.522), (-0.41, -0.37), (0.31, 0.35)) + [
        ("bench-seat", "bench", "burnt-sienna", (0.331, 0.65), (0.52, 0.545), (-0.43, 0.37)),
        ("bench-pad", "bench", "sepia", (0.34, 0.64), (0.545, 0.575), (-0.42, 0.36)),
    ],
    "manga": four("caster", "carriage", "black", (-0.308, -0.22), (0.149, 0.237), (0, 0.088), (-0.428, -0.398), (0.398, 0.428), RZ) + [
        ("dolly", "dolly", "tone-light", (-0.345, 0.269), (0.087, 0.125), (-0.487, 0.487)),
        ("back", "cabinet", "white", (-0.295, -0.264), (0.145, 1.096), (-0.513, 0.513)),
        ("speaker", "cabinet", "tone-dark", (-0.213, -0.177), (0.219, 0.747), (-0.505, 0.505)),
        ("top", "cabinet", "white", (-0.296, -0.014), (1.079, 1.108), (-0.549, 0.549)),
        ("manual-low", "cabinet", "white", (0.079, 0.204), (0.799, 0.811), (-0.483, 0.482)),
        ("manual-high", "cabinet", "white", (-0.031, 0.094), (0.873, 0.885), (-0.483, 0.482)),
        ("panel", "cabinet", "tone-light", (-0.148, -0.038), (0.959, 0.998), (-0.482, 0.483)),
        ("cover", "key-cover", "white", (-0.037, 0.182), (0.928, 1.117), (-0.512, 0.512), {"profile": [(-0.037, 1.102), (-0.028, 1.117), (0.182, 0.943), (0.173, 0.928)]}),
        ("cheek-near", "cabinet", "white", (-0.294, 0.238), (0.125, 0.904), (-0.55, -0.516)),
        ("cheek-far", "cabinet", "white", (-0.294, 0.238), (0.125, 0.904), (0.516, 0.55)),
        ("console-end-near", "cabinet", "white", (-0.289, 0.224), (0.807, 1.101), (-0.55, -0.516), {"profile": [(-0.289, 0.807), (0.224, 0.812), (0.224, 0.92), (-0.052, 1.101), (-0.289, 1.101)]}),
        ("console-end-far", "cabinet", "white", (-0.289, 0.224), (0.807, 1.101), (0.516, 0.55), {"profile": [(-0.289, 0.807), (0.224, 0.812), (0.224, 0.92), (-0.052, 1.101), (-0.289, 1.101)]}),
        ("pedal-base", "pedalboard", "black", (-0.049, 0.199), (0.127, 0.158), (-0.473, 0.034)),
        ("pedals", "pedalboard", "white", (0.034, 0.217), (0.155, 0.175), (-0.464, 0.018)),
        ("swell", "swell-pedal", "tone-dark", (0.071, 0.206), (0.171, 0.209), (0.196, 0.28)),
    ] + four("bench-leg", "bench", "white", (0.356, 0.386), (0.606, 0.636), (0, 0.478), (-0.362, -0.332), (0.332, 0.362)) + [
        ("bench-top", "bench", "black", (0.342, 0.65), (0.475, 0.525), (-0.383, 0.383)),
    ],
    "futuristic": [
        ("dolly", "dolly", "hull-deep", (-0.345, 0.105), (0, 0.125), (-0.3, 0.3), {"chamfer": 0.015}),
        ("console", "cabinet", "hull", (-0.278, 0.275), (0.125, 1.108), (-0.55, 0.55), {"profile": [(-0.278, 0.125), (-0.138, 0.125), (-0.097, 0.685), (0.275, 0.734), (0.275, 0.834), (0.144, 0.91), (-0.016, 1.108), (-0.266, 1.108)]}),
        ("grille", "cabinet", "visor", (-0.133, -0.092), (0.211, 0.639), (-0.417, 0.417), {"chamfer": 0.03}),
        ("manual", "cabinet", "hull-lift", (0.029, 0.279), (0.746, 0.832), (-0.501, 0.501), {"chamfer": 0.03}),
        ("playing-key", "lower-key", "cyan", (0.115, 0.283), (0.745, 0.83), (-0.129, -0.106), {"chamfer": 0.01}),
        ("fallboard", "key-cover", "hull-deep", (-0.03, 0.283), (0.86, 1.108), (-0.55, 0.55), {"profile": [(-0.03, 1.085), (-0.012, 1.108), (0.283, 0.878), (0.265, 0.86)]}),
        ("pedals", "pedalboard", "hull-lift", (-0.031, 0.054), (0.125, 0.375), (-0.42, 0.08), {"chamfer": 0.02}),
        ("swell", "swell-pedal", "hull-deep", (-0.022, 0.248), (0.156, 0.224), (0.155, 0.25), {"chamfer": 0.015}),
        ("left-leg", "bench", "hull-deep", (0.369, 0.598), (0, 0.529), (-0.407, -0.371), {"chamfer": 0.04}),
        ("right-leg", "bench", "hull-deep", (0.369, 0.598), (0, 0.529), (0.312, 0.351), {"chamfer": 0.04}),
        ("seat", "bench", "hull", (0.33, 0.65), (0.514, 0.575), (-0.43, 0.37), {"chamfer": 0.015}),
    ],
    "retro": four("dolly-wheel", "dolly", "brown-black", (-0.335, -0.261), (0.02, 0.094), (0, 0.074), (-0.268, -0.232), (0.232, 0.268), RZ) + [
        ("dolly-end-0", "dolly", "mustard-flat", (-0.345, -0.25), (0.1, 0.125), (-0.3, 0.3)),
        ("dolly-end-1", "dolly", "mustard-flat", (0.01, 0.105), (0.1, 0.125), (-0.3, 0.3)),
        ("back-panel", "cabinet", "teal-flat", (-0.275, -0.264), (0.153, 1.089), (-0.532, 0.532)),
        ("grille", "cabinet", "brown-black", (-0.043, -0.031), (0.185, 0.685), (-0.5, 0.5)),
        ("key-bed", "cabinet", "mustard-flat", (-0.216, 0.275), (0.766, 0.808), (-0.53, 0.53)),
        ("lower-keys", "cabinet", "cream", (0.115, 0.265), (0.808, 0.83), (-0.387, 0.223)),
        ("upper-keys", "cabinet", "cream", (0.035, 0.17), (0.891, 0.93), (-0.223, 0.387)),
        ("tab-panel", "cabinet", "teal-flat", (-0.008, 0.018), (0.956, 1.027), (-0.476, 0.481)),
        ("top", "cabinet", "burnt-orange-flat", (-0.275, -0.03), (1.09, 1.108), (-0.532, 0.532)),
        ("hinged-key-cover", "key-cover", "burnt-orange-flat", (-0.03, 0.283), (0.86, 1.117), (-0.531, 0.531), {"profile": [(-0.03, 1.108), (-0.022, 1.117), (0.283, 0.869), (0.275, 0.86)]}),
        ("organ-cheek-0", "cabinet", "burnt-orange-flat", (-0.275, 0.275), (0.125, 1.108), (-0.55, -0.532), {"profile": [(-0.275, 0.125), (0.013, 0.125), (0.03, 0.205), (0.028, 0.716), (0.275, 0.771), (0.275, 0.863), (-0.027, 1.108), (-0.275, 1.108)]}),
        ("organ-cheek-1", "cabinet", "burnt-orange-flat", (-0.275, 0.275), (0.125, 1.108), (0.532, 0.55), {"profile": [(-0.275, 0.125), (0.013, 0.125), (0.03, 0.205), (0.028, 0.716), (0.275, 0.771), (0.275, 0.863), (-0.027, 1.108), (-0.275, 1.108)]}),
        ("pedal-rail", "pedalboard", "brown-black", (0.002, 0.048), (0.161, 0.189), (-0.42, 0.08)),
        ("pedal-keys", "pedalboard", "mustard-flat", (0.009, 0.034), (0.185, 0.37), (-0.385, 0.047)),
        ("swell-shoe", "swell-pedal", "teal-flat", (-0.022, 0.248), (0.162, 0.224), (0.155, 0.25)),
    ] + four("bench-leg", "bench", "burnt-orange-flat", (0.344, 0.384), (0.587, 0.627), (0, 0.522), (-0.408, -0.367), (0.313, 0.354)) + [
        ("bench-seat", "bench", "mustard-flat", (0.33, 0.65), (0.52, 0.545), (-0.43, 0.37)),
        ("bench-cushion", "bench", "teal-flat", (0.34, 0.64), (0.545, 0.575), (-0.42, 0.36)),
    ],
}
DEC = {
    "goofy": (T("A dumpy dark organ with two cream manuals rides a sunflower dolly on four ink wheels.", "Eine gedrungene dunkle Orgel mit zwei hellen Manualen fährt auf einem sonnengelben Rollwagen mit vier tintenschwarzen Rädern."), T("Pedal base and bench with its cherry cushion keep their swollen 1:200 girth.", "Pedalsockel und Bank mit ihrem kirschroten Kissen behalten ihren geschwollenen Umfang aus 1:200."), T("Three pedals as one bar, the manuals without their sharps.", "Drei Pedale als ein Balken, die Manuale ohne ihre Obertasten."), T("Sharps on both manuals.", "Obertasten auf beiden Manualen.")),
    "aquarell": (T("A burnt-sienna organ case with paper-white keys on two ochre dolly boards", "Ein siennabraunes Orgelgehäuse mit papierweißen Tasten auf zwei ockerfarbenen Rollbrettern"), T("The sepia grille fills the front below the key bed", "Der sepiafarbene Grill füllt die Front unter dem Tastenbett"), T("Each manual as one white wash, the cover as one sloped stroke", "Jedes Manual als eine weiße Lasur, der Deckel als ein geneigter Strich"), T("Sharps and the single playing key sink into the paper", "Obertasten und die einzelne gespielte Taste versinken im Papier")),
    "manga": (T("White organ with a dark speaker on a toned dolly.", "Weiße Orgel mit dunklem Lautsprecher auf getöntem Rollwagen."), T("Black bench top and black pedal base before the white cheeks.", "Schwarze Bankplatte und schwarzer Pedalsockel vor den weißen Wangen."), T("Thirteen pedals as one white bar.", "Dreizehn Pedale als ein weißer Balken."), T("Pedal gaps.", "Pedalzwischenräume.")),
    "futuristic": (T("Organ console hull with a visor grille on a dolly block", "Orgelkonsolen-Rumpf mit Visiergrill auf einem Rollwagenblock"), T("One cyan playing key in the lifted manual under a dark fallboard", "Eine cyanfarbene gespielte Taste im aufgehellten Manual unter einem dunklen Deckel"), T("Chamfered blocks for pedals, swell and bench", "Gefaste Blöcke für Pedale, Schweller und Bank"), T("Facet steps of the blocks", "Facettenstufen der Blöcke")),
    "retro": (T("Second-hand electronic organ with bench on a furniture dolly.", "Gebrauchte elektronische Orgel mit Bank auf einem Möbelroller."), T("Burnt-orange cheeks and cover around cream manuals, a teal tab panel and a dark grille.", "Gebrannt orange Wangen und Deckel um cremefarbene Manuale, ein petrolfarbenes Registerfeld und ein dunkler Grill."), T("Each manual as 1 cream bar, 4 pedal keys as 1 bar.", "Jedes Manual als 1 cremefarbener Balken, 4 Pedaltasten als 1 Balken."), T("Sharps, rhythm tabs, grille stripes, castor forks and dolly rails are omitted.", "Obertasten, Rhythmuswippen, Grillstreifen, Rollengabeln und Rollwagenholme entfallen.")),
}
if __name__ == "__main__":
    L.main(SLUG, K, VALID, REAL, PARTS, DEC, sys.argv)
