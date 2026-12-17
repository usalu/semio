"""🚲 City bicycle at 1:500, realistic: 3.7 mm long and 2.2 mm tall on paper.

Two wheel rings under their mudguard arcs, the step-through frame as tubes at their true width, chain case, saddle, rack, fork, stem and handlebar.
Every tube is stated once in its bone frame (as the finer scales do), so steering, cranks, pedals, wheels and the side stand still move.
Against 1:200: no spokes, the loop tube two straight tubes, each fork blade two, each handlebar half three, saddle and chain case with fewer corners.
Every number of the realistic drawing is typed by hand here; the styled drawings restate each rendition's own body (see 🧰️b04_kit.py).
Usage: python3 🧰️city-bicycle.py [--png <dir>] [--write]
"""
from importlib import import_module
import json, math, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
kit = import_module("🧰️b04_kit")
FRAMES = kit.frames(json.loads(kit.read(kit.asset_path("🚜️vehicles", "city-bicycle")))["asset"])

def tube(id, bone, tone, region, material, a, b, d, near, top):
    """A tube from a to b (bone frame, metres) of diameter d; near and top are its stations for the paint order of front view and plan."""
    return ({"id": id, "bone": bone, "role": "body", "filled": True, "tone": tone, "region": region, "material": material, "penMm": 0.2 if d <= 0.013 else 0.18, "kind": "member",
             "from": dict(zip("xyz", a)), "to": dict(zip("xyz", b)), "section": {"kind": "circle", "d": d}}, near, top)

def flat(id, bone, tone, region, material, shape, z0, z1, near, top, pen=0.18):
    """An outline in the bone frame with its depth from z0 to z1."""
    regions = {"regions": region} if isinstance(region, list) else {"region": region}
    return ({"id": id, "bone": bone, "role": "body", "filled": True, "tone": tone, **regions, "material": material, **({"penMm": pen} if pen else {}), **shape,
             "solid": {"kind": "extruded", "sweep": "w", "z0": z0, "z1": z1}}, near, top)

def ring(outer, inner, n=24):
    turn = lambda r: " L".join(f"{round(r * math.cos(2 * math.pi * k / n), 4)} {round(r * math.sin(2 * math.pi * k / n), 4)}" for k in range(n))
    return {"kind": "path", "d": f"M{turn(outer)} Z M{turn(inner)} Z"}

def arc(bone, centre, inner, outer, start, end, n=9):
    """A mudguard: the band between two radii around a wheel centre (world, metres) from one angle to the other (degrees), stated in the bone frame."""
    at = lambda r, k: [centre[0] + r * math.cos(math.radians(start + (end - start) * k / (n - 1))), centre[1] + r * math.sin(math.radians(start + (end - start) * k / (n - 1))), 0]
    world = [at(outer, k) for k in range(n)] + [at(inner, k) for k in reversed(range(n))]
    return {"kind": "poly", "points": [[round(v, 3) for v in kit.to_local(FRAMES[bone], p)[:2]] for p in world], "closed": True}

def poly(points):
    return {"kind": "poly", "points": points, "closed": True}

def disc(cx, cy, r):
    return {"kind": "ellipse", "cx": cx, "cy": cy, "rx": r, "ry": r}

P, CH = "paint", "chrome"
parts = [  # far to near in the side view
    *[tube(f"handlebar-l-{n}", "steer", 0.45, "steer-assembly", CH, a, b, d, 0.32, 1.07) for n, (a, b, d) in enumerate([((-0.095, 0.045, 0), (-0.1, 0.047, 0.125), 0.024), ((-0.1, 0.047, 0.125), (-0.134, -0.028, 0.233), 0.024), ((-0.134, -0.028, 0.233), (-0.214, -0.23, 0.292), 0.03)], 1)],
    flat("pedal-f", "pedal-f", 0.15, "drivetrain", "rubber", poly([[-0.04, -0.015], [0.04, -0.015], [0.04, 0.015], [-0.04, 0.015]]), 0.095, 0.195, -0.23, 0.315, None),
    flat("crank-arm-f", "crank", 0.35, "drivetrain", P, poly([[0.011, 0.011], [0.011, -0.011], [-0.181, -0.011], [-0.181, 0.011]]), 0.073, 0.095, -0.09, 0.311),
    tube("rack-rail-l", "frame", 0.3, "frame-tubes", P, (-0.86, 0.795, 0.07), (-0.435, 0.795, 0.07), 0.01, -0.435, 0.8),
    tube("rack-leg-a-l", "frame", 0.3, "frame-tubes", P, (-0.59, 0.795, 0.07), (-0.59, 0.36, 0.073), 0.01, -0.58, 0.8),
    tube("rack-leg-b-l", "frame", 0.3, "frame-tubes", P, (-0.79, 0.795, 0.07), (-0.59, 0.36, 0.073), 0.01, -0.58, 0.8),
    tube("rack-strut-l", "frame", 0.3, "frame-tubes", P, (-0.44, 0.795, 0.05), (-0.318, 0.79, 0.018), 0.012, -0.31, 0.8),
    tube("fork-l-1", "steer", 0.3, "steer-assembly", P, (0.258, 0, 0.042), (0.5, 0.002, 0.047), 0.022, 0.46, 0.69),
    tube("fork-l-2", "steer", 0.3, "steer-assembly", P, (0.5, 0.002, 0.047), (0.641, 0.045, 0.052), 0.022, 0.57, 0.48),
    tube("chainstay-l", "frame", 0.3, "frame-tubes", P, (-0.12, 0.302, 0.03), (-0.58, 0.345, 0.064), 0.018, -0.11, 0.354),
    tube("stand-leg-l", "stand", 0.3, "frame-tubes", P, (0, 0, 0.03), (0.223, 0, 0.09), 0.018, -0.2, 0.254),
    tube("seatstay-l", "frame", 0.3, "frame-tubes", P, (-0.298, 0.791, 0.022), (-0.576, 0.359, 0.064), 0.015, -0.29, 0.799),
    *[tube(f"rack-bar-{n}", "frame", 0.3, "frame-tubes", P, (x, 0.795, -0.07), (x, 0.795, 0.07), 0.01, x, 0.8) for n, x in enumerate((-0.44, -0.58, -0.72, -0.855), 1)],
    tube("rack-spine", "frame", 0.3, "frame-tubes", P, (-0.855, 0.795, 0), (-0.44, 0.795, 0), 0.01, -0.44, 0.8),
    flat("stem", "steer", 0.7, "steer-assembly", CH, poly([[-0.004, -0.01], [0.004, 0.01], [-0.101, 0.046], [-0.108, 0.025]]), -0.011, 0.011, 0.321, 1.049),
    tube("seat-tube", "frame", 0.3, "frame-tubes", P, (-0.1, 0.3, 0), (-0.36, 0.944, 0), 0.029, -0.09, 0.95),
    tube("loop-tube-1", "frame", 0.3, "frame-tubes", P, (0.318, 0.88, 0), (-0.02, 0.567, 0), 0.028, 0.33, 0.89),
    tube("loop-tube-2", "frame", 0.3, "frame-tubes", P, (-0.02, 0.567, 0), (-0.175, 0.486, 0), 0.028, -0.01, 0.58),
    tube("down-tube", "frame", 0.3, "frame-tubes", P, (0.367, 0.744, 0), (-0.1, 0.3, 0), 0.032, 0.378, 0.756),
    flat("wheel-r", "wheel-r", 0.15, ["tyres", "rims-spokes"], "rubber", ring(0.345, 0.297), -0.018, 0.018, -0.235, 0.69, None),
    flat("wheel-f", "wheel-f", 0.15, ["tyres", "rims-spokes"], "rubber", ring(0.345, 0.297), -0.018, 0.018, 0.905, 0.69, None),
    tube("head-tube", "frame", 0.3, "frame-tubes", P, (0.298, 0.936, 0), (0.383, 0.701, 0), 0.037, 0.4, 0.942),
    flat("tail-lamp", "frame", 0.3, "lamps", "plastic", poly([[-0.915, 0.494], [-0.953, 0.507], [-0.97, 0.46], [-0.932, 0.447]]), -0.022, 0.022, -0.915, 0.507, None),
    flat("fender-r", "frame", 0.55, "mudguards", P, arc("frame", (-0.58, 0.345), 0.348, 0.366, 0, 200), -0.024, 0.024, -0.214, 0.711),
    flat("fender-f", "steer", 0.55, "mudguards", P, arc("steer", (0.56, 0.345), 0.348, 0.366, 62, 215), -0.024, 0.024, 0.732, 0.711),
    tube("head-lamp", "steer", 0.3, "lamps", "plastic", (0.202, 0.048, 0), (0.229, 0.106, 0), 0.074, 0.481, 0.791),
    flat("hub-r", "wheel-r", 0.7, "hub-brakes", CH, disc(0, 0, 0.045), -0.076, 0.076, -0.535, 0.39, None),
    flat("hub-f", "wheel-f", 0.7, "hub-brakes", CH, disc(0, 0, 0.045), -0.066, 0.066, 0.605, 0.39, None),
    flat("chaincase", "frame", 0.6, "drivetrain", P, poly([[-0.117, 0.207], [-0.025, 0.243], [-0.006, 0.291], [-0.05, 0.38], [-0.099, 0.394], [-0.58, 0.397], [-0.628, 0.35], [-0.589, 0.294]]), -0.066, -0.036, -0.006, 0.397, None),
    flat("fork-crown", "steer", 0.3, "steer-assembly", P, disc(0.258, 0, 0.013), -0.071, 0.071, 0.4, 0.703),
    tube("fork-r-1", "steer", 0.3, "steer-assembly", P, (0.258, 0, -0.042), (0.5, 0.002, -0.047), 0.022, 0.46, 0.69),
    tube("fork-r-2", "steer", 0.3, "steer-assembly", P, (0.5, 0.002, -0.047), (0.641, 0.045, -0.052), 0.022, 0.57, 0.48),
    tube("chainstay-r", "frame", 0.3, "frame-tubes", P, (-0.12, 0.302, -0.03), (-0.58, 0.345, -0.064), 0.018, -0.11, 0.354),
    tube("stand-leg-r", "stand", 0.3, "frame-tubes", P, (0, 0, -0.03), (0.223, 0, -0.09), 0.018, -0.2, 0.254),
    tube("seatstay-r", "frame", 0.3, "frame-tubes", P, (-0.298, 0.791, -0.022), (-0.576, 0.359, -0.064), 0.015, -0.29, 0.799),
    tube("rack-rail-r", "frame", 0.3, "frame-tubes", P, (-0.86, 0.795, -0.07), (-0.435, 0.795, -0.07), 0.01, -0.435, 0.8),
    tube("rack-leg-a-r", "frame", 0.3, "frame-tubes", P, (-0.59, 0.795, -0.07), (-0.59, 0.36, -0.073), 0.01, -0.58, 0.8),
    tube("rack-leg-b-r", "frame", 0.3, "frame-tubes", P, (-0.79, 0.795, -0.07), (-0.59, 0.36, -0.073), 0.01, -0.58, 0.8),
    tube("rack-strut-r", "frame", 0.3, "frame-tubes", P, (-0.44, 0.795, -0.05), (-0.318, 0.79, -0.018), 0.012, -0.31, 0.8),
    flat("stand-bracket", "frame", 0.3, "frame-tubes", P, poly([[-0.253, 0.197], [-0.177, 0.197], [-0.177, 0.3], [-0.253, 0.3]]), -0.037, 0.037, -0.177, 0.3, None),
    flat("crank-arm-n", "crank", 0.35, "drivetrain", P, poly([[-0.011, 0.011], [-0.011, -0.011], [0.181, -0.011], [0.181, 0.011]]), -0.095, -0.073, 0.081, 0.311),
    flat("crank-axle", "crank", 0.3, "frame-tubes", P, disc(0, 0, 0.02), -0.095, 0.095, -0.08, 0.32),
    flat("pedal-n", "pedal-n", 0.15, "drivetrain", "rubber", poly([[-0.04, -0.015], [0.04, -0.015], [0.04, 0.015], [-0.04, 0.015]]), -0.195, -0.095, 0.11, 0.315, None),
    *[tube(f"handlebar-r-{n}", "steer", 0.45, "steer-assembly", CH, a, b, d, 0.32, 1.07) for n, (a, b, d) in enumerate([((-0.095, 0.045, 0), (-0.1, 0.047, -0.125), 0.024), ((-0.1, 0.047, -0.125), (-0.134, -0.028, -0.233), 0.024), ((-0.134, -0.028, -0.233), (-0.214, -0.23, -0.292), 0.03)], 1)],
]
SADDLE = {"id": "saddle", "bone": "frame", "role": "body", "filled": True, "tone": 0.2, "region": "saddle", "material": "saddle-skin"}
saddle = {
    "elevation": ({**SADDLE, **poly([[-0.222, 0.995], [-0.49, 1.006], [-0.49, 0.95], [-0.4, 0.941], [-0.222, 0.955]])}, -0.221, 1.006),
    "front": ({**SADDLE, **poly([[0.098, 0.974], [0.088, 0.992], [0.058, 1.002], [-0.058, 1.002], [-0.088, 0.992], [-0.098, 0.974], [-0.088, 0.956], [-0.058, 0.946], [0.058, 0.946], [0.088, 0.956]])}, -0.221, 1.006),
    "plan": ({**SADDLE, **poly([[-0.222, 0.016], [-0.4, 0.098], [-0.49, 0.09], [-0.49, -0.09], [-0.4, -0.098], [-0.222, -0.016]])}, -0.221, 1.006),
}
geometry = {}
for view, key in (("elevation", None), ("front", 1), ("plan", 2)):
    row = parts[:-2] + [saddle[view]] + parts[-2:]
    if key:
        row = sorted(row, key=lambda item: item[key])
    geometry[view] = [{**shape, "z": n + 1} for n, (shape, _, _) in enumerate(row)]
    geometry[view] = [{k: s[k] for k in ("id", "bone", "role", "z", "filled", "tone") } | {k: v for k, v in s.items() if k not in ("id", "bone", "role", "z", "filled", "tone")} for s in geometry[view]]

texts = kit.decisions(
    silhouette=("A bicycle 3.7 mm long and 2.2 mm tall, drawn as what it is: two wheel rings under their mudguard arcs, the low step-through frame, the chain case as the one flat plate, saddle, rack, fork, stem and the swept handlebar. Front: the wheels on edge, the handlebar and the pedals reaching out. Plan: the line of wheels and frame with handlebar, saddle, rack and pedals across it.",
                "Ein Fahrrad, 3,7 mm lang und 2,2 mm hoch, gezeichnet als das, was es ist: zwei Radringe unter ihren Schutzblechbögen, der tiefe Durchstiegsrahmen, der Kettenkasten als die eine flache Platte, Sattel, Gepäckträger, Gabel, Vorbau und der geschwungene Lenker. Vorderansicht: die Räder hochkant, Lenker und Pedale ragen seitlich heraus. Grundriss: die Linie aus Rädern und Rahmen, quer dazu Lenker, Sattel, Gepäckträger und Pedale."),
    retained=("Wheel rings, hubs, mudguards, every frame tube, stays, fork, stem, handlebar, saddle, chain case, cranks, pedals, rack, side stand and both lamps.",
              "Radringe, Naben, Schutzbleche, jedes Rahmenrohr, Streben, Gabel, Vorbau, Lenker, Sattel, Kettenkasten, Kurbeln, Pedale, Gepäckträger, Seitenständer und beide Leuchten."),
    merged=("Tyre and rim are one ring per wheel; the curved loop tube is two straight tubes, each fork blade two, each half of the handlebar three.",
            "Reifen und Felge sind je Rad ein Ring; das gebogene Schleifenrohr besteht aus zwei geraden Rohren, jede Gabelscheide aus zwei, jede Lenkerhälfte aus drei."),
    omitted=("Spokes and nipples, grips, bell, brake parts, saddle rails and the curves of saddle and chain case.",
             "Speichen und Nippel, Griffe, Klingel, Bremsteile, Sattelgestell und die Rundungen von Sattel und Kettenkasten."),
    thinElements=("The tubes keep their true width (10 to 37 mm, 0.02 to 0.07 mm on paper) and print through their outline: tubes under 30 mm carry a 0.18 mm pen, the 10 to 13 mm rack tubes 0.2 mm. Where tubes pass the tyres closer than a printed gap the lines merge, as they do at this size.",
                  "Die Rohre behalten ihre wahre Breite (10 bis 37 mm, auf Papier 0,02 bis 0,07 mm) und drucken über ihren Umriss: Rohre unter 30 mm tragen einen 0,18-mm-Stift, die 10 bis 13 mm dicken Trägerrohre 0,2 mm. Wo Rohre die Reifen enger passieren als eine druckbare Lücke, verschmelzen die Linien, wie es bei dieser Größe geschieht."),
    hatching=("None.", "Keine."),
    styles=("Dark tyres, a dark frame, lighter mudguards and chain case, chrome parts light, the saddle dark; body pen 0.15 mm, no detail pen, ground 0.25 mm.",
            "Dunkle Reifen, ein dunkler Rahmen, hellere Schutzbleche und Kettenkasten, Chromteile hell, der Sattel dunkel; Körperstift 0,15 mm, kein Detailstift, Boden 0,25 mm."),
    overlays=("Tyres and rims share the wheel rings; every other region keeps its own parts: frame tubes, steering assembly, mudguards, saddle, drivetrain, hubs and lamps.",
              "Reifen und Felgen teilen sich die Radringe; jede andere Region behält ihre eigenen Teile: Rahmenrohre, Lenkung, Schutzbleche, Sattel, Antrieb, Naben und Leuchten."),
)
drawings = {500: kit.representation(500, {"body": 0.15, "detail": None, "texture": None, "glazing": 0.13, "ground": 0.25}, geometry, texts, [])}
if __name__ == "__main__":
    kit.run("🚜️vehicles", "city-bicycle", drawings, 0.004, sys.argv)
