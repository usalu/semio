"""🌀 used-insulated-copper-coils at 1:500: one coil ring of 0.69 m standing in its cradle on the pallet slab (1.6 x 1.2 x 1.7 mm on paper)."""
import importlib.util, math, os, sys
_s = importlib.util.spec_from_file_location("kit", os.path.join(os.path.dirname(os.path.abspath(__file__)), "🧰️b06_kit.py")); kit = importlib.util.module_from_spec(_s); _s.loader.exec_module(kit)
PENS = {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}

SLUG = "used-insulated-copper-coils"
def ring(radius, corners=48):
    """The corners of the circle about the coil centre (0.085, 0.332) of bone seg-00."""
    return [(round(0.085 + radius * math.cos(2 * math.pi * i / corners), 5), round(0.332 + radius * math.sin(2 * math.pi * i / corners), 5)) for i in range(corners)]
def real():
    s = kit.Sheet(SLUG, 500, PENS)
    s.box("pallet-slab", "pallet", 0.6, "pallet-spruce", "pallet", 0, 0.8, 0, 0.144, -0.3, 0.3)
    s.box("cradle", "pallet", 0.66, "pallet-spruce", "pallet", 0.25, 0.55, 0.144, 0.219, -0.076, 0.072)
    s.part("coil", "seg-00", 0.18, "elastomer-foam", ["liquid-line", "suction-line", "copper-ends"], ring(0.345), -0.0375, 0.0375, holes=[ring(0.2)])
    return s.rep(kit.decisions(
        silhouette=("Side elevation 1.6 x 1.7 mm: one dark ring of 1.4 mm with a 0.8 mm eye standing in a cradle block on the pallet slab; front and plan: the coil edge-on as a 0.15 mm bar across the 1.2 mm slab.", "Seitenansicht 1,6 x 1,7 mm: ein dunkler Ring von 1,4 mm mit einem 0,8-mm-Auge, stehend in einem Lagerklotz auf der Palettenplatte; Vorderansicht und Draufsicht: der Ring in Kantenansicht als 0,15-mm-Balken über der 1,2 mm breiten Platte."),
        retained=("The ring with its eye, the cradle and the pallet.", "Der Ring mit seinem Auge, das Lager und die Palette."),
        merged=("The two insulated lines and all their turns are one ring of the coil's outer and inner diameter, 75 mm wide; the two cradle battens are one block; deck, blocks and runners are one 144 mm slab.", "Die zwei gedämmten Leitungen und alle ihre Windungen sind ein Ring mit Außen- und Innendurchmesser des Bunds, 75 mm breit; die zwei Lagerleisten sind ein Block; Deck, Klötze und Kufen sind eine 144-mm-Platte."),
        omitted=("Single turns, the pair split, the bare copper ends, the tape and the runner gaps.", "Einzelne Windungen, die Paartrennung, die blanken Kupferenden, das Band und die Kufenlücken."),
        thinElements=("The 32 and 36 mm lines cannot print apart (0.07 mm): they are one 75 mm ring, as in the body; the cradle is 75 mm high.", "Die 32 und 36 mm starken Leitungen sind getrennt nicht druckbar (0,07 mm): sie sind ein 75-mm-Ring, wie im Körper; das Lager ist 75 mm hoch."),
        hatching=("None.", "Keine."),
        styles=("The black foam ring is the darkest tone, the spruce mid grey; body pen 0.13 mm, ground 0.18 mm.", "Der schwarze Schaumring ist der dunkelste Ton, die Fichte mittelgrau; Körperstift 0,13 mm, Boden 0,18 mm."),
        overlays=("Liquid line, suction line and copper ends are one merged ring; cradle and slab share the pallet region.", "Flüssigkeitsleitung, Saugleitung und Kupferenden sind ein verschmolzener Ring; Lager und Platte teilen die Region Palette.")))

# futuristic: the bench kit draws a tube (`tube` of T2/🧰️futuristic/bench_c.py) as one half profile turned about its bone, while its body holds one tapered
# octagon prism per profile step (`coil-7`, `coil-7-1`): the two prisms of a tube are read back into that one profile here, as the kit wrote the finer sheets.
import json
def tubes(k):
    body = json.load(open(kit.path(SLUG, "futuristic"), encoding="utf8"))["rendition"]["volumes"][str(k)]["body"]
    ids = {b["id"] for b in body}; groups = {}
    for b in body:
        head, _, tail = b["id"].rpartition("-")
        base = head if tail.isdigit() and head in ids and b["id"] not in ("coil-1",) and (head == "starter" or head.count("-") == 1) else b["id"]
        if b["kind"] == "extrude" and b["plane"] == "yz" and (base != b["id"] or b["id"] + "-1" in ids): groups.setdefault(base, []).append(b)
    return groups
def profile(steps):
    points = [[steps[0]["from"], 0.0]]
    for i, b in enumerate(steps):
        big = max(p[0] for p in b["profile"]); t0, t1 = b.get("taperTo", [1.0, 1.0])
        if i == 0: points.append([b["from"], round(big * t0, 4)])
        points.append([b["to"], round(big * t1, 4)])
    return points + [[steps[-1]["to"], 0.0]]
def futuristic(k, finer="200"):
    groups = tubes(k); drop = {b["id"] for steps in groups.values() for b in steps}
    def post(rep):
        fine = json.load(open(kit.path(SLUG, "futuristic"), encoding="utf8"))["rendition"]["representations"][finer]["geometry"]
        for view, rows in rep["geometry"].items():
            made = {s["id"]: s for s in rows}
            for id, steps in groups.items():
                like = next(s for s in fine[view] if s["id"] == id); shape = json.loads(json.dumps(like)); shape["points"] = profile(steps); shape["penMm"] = 0.08 if k == 500 else like["penMm"]; made[id] = shape
            order = [s["id"] for s in fine[view] if s["id"] in made]; rep["geometry"][view] = [made[i] for i in order] + [s for i, s in made.items() if i not in order]
        return rep
    return {"drop": drop, "post": post}
if __name__ == "__main__":
    if "check" in sys.argv:  # the 1:200 sheet read back the same way must be the 1:200 drawing of the file
        rep = futuristic(200)["post"](kit.style_rep(SLUG, "futuristic", 200, pen=0.09, drop=futuristic(200)["drop"], valid={}))
        have = json.load(open(kit.path(SLUG, "futuristic"), encoding="utf8"))["rendition"]["representations"]["200"]["geometry"]
        for view in have:
            diff = [a["id"] for a, b in zip(have[view], rep["geometry"][view]) if kit.sheet.flat(a) != kit.sheet.flat(b) and max(abs(p - q) for p, q in zip(kit.sheet.flat(a), kit.sheet.flat(b))) > 1.1e-3 or a["id"] != b["id"]]
            print(view, len(have[view]), len(rep["geometry"][view]), "differing", diff)
    else: kit.run(SLUG, real, {"goofy": 0.04, "futuristic": 0.08, "retro": 0.0016}, futuristic=futuristic(500))

