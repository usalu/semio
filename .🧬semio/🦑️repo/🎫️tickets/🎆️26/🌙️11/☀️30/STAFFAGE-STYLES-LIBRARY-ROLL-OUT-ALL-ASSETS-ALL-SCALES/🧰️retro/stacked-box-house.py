"""📚 Stacked box house in retro: three cream boxes fanned 15 degrees each over a teal slope, burnt-orange balcony roofs behind teal glass, the larch veranda and the pool on the garden terrace, and the one mustard pipe that runs round the middle balcony as its rail and then leans out to prop the top box."""
import math
import sys

from retro_h_house import House, decisions, soft

SLUG = "stacked-box-house"
NOTES = {"en": "Handcrafted retro rendition: a mid-century print of the three turned boxes, every plate, wall, pane, rail and the pipe set by hand per scale on the rig of the house.", "de": "Handgefertigte Retro-Wiedergabe: ein Druck der Jahrhundertmitte der drei gedrehten Boxen, jede Platte, Wand, Scheibe, jedes Geländer und das Rohr je Massstab von Hand auf das Rig des Hauses gesetzt."}
MIDDLE = [(-3.42, -3.17), (12.51, 1.10), (10.83, 7.37), (-5.11, 3.10)]
TOP = [(-6.23, -5.85), (6.76, 1.65), (3.76, 6.85), (-9.23, -0.65)]


def strip(box, edge, s0, s1, off, t):
    """📏 A strip along one edge of a turned box: from s0 to s1 metres along the edge (negative s1 counts from its end), off metres outside the face (negative inside), t thick."""
    p, q = box[edge], box[(edge + 1) % 4]
    length = math.hypot(q[0] - p[0], q[1] - p[1])
    e = ((q[0] - p[0]) / length, (q[1] - p[1]) / length)
    n = (e[1], -e[0])
    s1 = length + s1 if s1 <= 0 else s1
    at = lambda a, b: (round(p[0] + e[0] * a + n[0] * b, 4), round(p[1] + e[1] * a + n[1] * b, 4))
    return [at(s0, off), at(s1, off), at(s1, off + t), at(s0, off + t)]


def faces(box, edge):
    """👁️ The views that see the face on one edge of a turned box: the elevation looks from the valley, the front from the east, the plan always."""
    p, q = box[edge], box[(edge + 1) % 4]
    return tuple(v for v, shown in (("elevation", p[0] - q[0] < 0), ("front", q[1] - p[1] > 0), ("plan", True)) if shown)


def inset(box, d):
    """🔲 The outline of a turned box moved in by d on all sides."""
    return [strip(box, i, d, -d, -d, 0)[0] for i in range(4)]


def build(s):
    L = {50: 3, 100: 2, 200: 1, 500: 0}[s]
    h = House(SLUG, s)
    dark = "brown-black" if L >= 2 else "teal-flat"
    thin = (0.08, 0.04, 0.02, 0.02)[L]
    t = 0.05 if L >= 1 else 0.08
    S, HO = "site", "house"
    cream = dict(sw="cream", role="detail")
    render = dict(mat="render", **cream)
    hill = dict(sw="teal", mat="lawn", role3="ground")
    glaze = dict(sw="teal", mat="triple-glazing", role="glazing")
    rail = dict(sw="teal-flat", mat="glass", role="detail")
    pipe = dict(sw="mustard-flat", mat="violet-steel")

    # ── slope of 15 %: dark base, teal cuts, the garden terrace dug in between two retaining walls ──
    h.box("soil", S, (-15, 17), (-6.0, -5.4), (-20, 14), dark, "soil", role3="ground")
    side = [(-20, -5.4), (14, -5.4), (14, 1.5), (-20, -3.6)]
    h.cross("hill-west", S, side, -15, -10.25, **hill)
    h.cross("hill-east", S, side, 10.25, 17, **hill)
    h.cross("hill-front", S, [(-20, -5.4), (-1, -5.4), (-1, -3.05), (-16.33, -3.05), (-20, -3.6)], -10.25, 10.25, **hill)
    if L >= 2:
        back = [(-1, -5.4), (14, -5.4), (14, 1.5), (-1, -0.75)]
        h.cross("hill-back-west", S, back, -10.25, -7, **hill)
        h.cross("hill-back-east", S, back, 7, 10.25, **hill)
        h.cross("hill-back-house", S, [(4, -5.4), (14, -5.4), (14, 1.5), (4, 0.0)], -7, 7, **hill)
    else:
        h.cross("hill-back", S, [(4, -5.4), (14, -5.4), (14, 1.5), (4, 0.0)], -10.25, 10.25, **hill)
    wall = [(-16.33, -3.45), (-0.75, -3.45), (-0.75, -0.71), (-16.33, -3.05)]
    h.cross("retaining-wall-west", S, wall, -10.25, -10.0, mat="concrete", **cream)
    h.cross("retaining-wall-east", S, wall, 10.0, 10.25, mat="concrete", **cream)
    if L >= 2:
        h.box("retaining-wall-back-west", S, (-10, -7), (-3.15, -0.71), (-1.0, -0.75), mat="concrete", **cream)
        h.box("retaining-wall-back-east", S, (7, 10), (-3.15, -0.71), (-1.0, -0.75), mat="concrete", **cream)
    n = (1, 2, 3, 4)[L]
    h.plate("terrace", S, soft(-7.6, 7.6, -12.7, -1.0, 0.9, n=n), -3.05, -3.02, "cream", "paving", role="detail", role3="ground")
    if L >= 1:
        h.box("entrance-path", S, (-7, 17), (-0.1, 0.03), (4.0, 5.5), "cream", "paving", role="detail", role3="ground")

    # ── pool parallel to the bottom box, larch veranda cut on the skew ──
    h.box("pool-shell", S, (-6.75, 3.75), (-4.85, -3.0), (-11.75, -7.25), mat="concrete", **cream)
    h.plate("pool-water", "pool-water", soft(-6.5, 3.5, -11.5, -7.5, 0.35, n=n), -3.0, -2.97, "teal-flat", "water", role="glazing", role3="ground")
    if L >= 2:
        for i, (x, z) in enumerate(((-5.2, -9.9), (-1.6, -8.6), (1.2, -10.2))[: L]):
            h.mark("plan", f"pool-wave-{i + 1}", "pool-water", [(x, z), (x + 0.9, z + 0.22), (x + 1.8, z), (x + 0.9, z + 0.09)], "cream", "pool-water")
    h.plate("veranda-deck", S, [(-7, -1), (-7, -7), (7, -3.25), (7, -1)], -3.05, -2.75, "burnt-orange", "larch", **({"hatch": "rule"} if L == 3 else {}))
    if L >= 2:
        h.plate("veranda-step", S, [(-6.44, -7.16), (6.59, -3.67), (6.52, -3.38), (-6.52, -6.87)], -3.05, -2.9, "burnt-orange-flat", "larch")

    # ── garden level: cellar opening to the veranda with a sliding glass front ──
    south = (-1.0, -1, "z")
    h.box("cellar-floor", HO, (-7, 7), (-3.15, -2.75), (-1, 4), dark, "concrete")
    if L >= 2:
        h.box("cellar-wall-south", HO, (-7, 7), (-2.75, -0.25), (-1.0, -0.6), **render)
        h.box("cellar-wall-east", HO, (6.6, 7), (-2.75, -0.25), (-0.6, 4), **render)
        h.box("cellar-wall-west", HO, (-7, -6.6), (-2.75, -0.25), (-0.6, 4), **render)
    else:
        h.box("cellar", HO, (-7, 7), (-2.75, -0.25), (-1, 4), **render)
    h.pane("cellar-glass", HO, south, -6.0, 2.0, -2.75, -0.25, big=True, mat="triple-glazing")
    h.pane("slider-glass", "slider", south, -3.33, -0.67, -2.75, -0.25, big=True, mat="triple-glazing", out=0.05 if L >= 1 else 0.09)

    # ── ground-floor box reaching 3 m over the veranda, glazed to the valley ──
    front = (-4.0, -1, "z")
    if L >= 1:
        h.box("ground-floor", HO, (-7, 7), (-0.45, 0.15), (-4, 4), **render)
        h.box("ground-wall-east", HO, (6.6, 7), (0.15, 2.85), (-4, 4), **render)
        h.box("ground-wall-west", HO, (-7, -6.6), (0.15, 2.85), (-4, 4), **render)
        h.box("ground-wall-north", HO, (-6.6, 6.6), (0.15, 2.85), (3.6, 4), **render)
        h.box("ground-roof", HO, (-7, 7), (2.85, 3.25), (-4, 4), **render)
    else:
        h.box("ground-box", HO, (-7, 7), (-0.45, 3.25), (-4, 4), **render)
    if L >= 2:
        for i in range(4):
            h.pane(f"ground-glass-{i + 1}", HO, front, -6.5 + 3.25 * i, -3.25 + 3.25 * i, 0.15, 2.85, big=True, mat="triple-glazing")
    else:
        h.pane("ground-glass", HO, front, -6.5, 6.5, 0.15, 2.85, big=True, mat="triple-glazing")
    if L >= 1:
        h.plate("ground-balcony", HO, [(-6.6, -3.6), (6.6, -3.6), (6.6, 3.6), (-6.6, 3.6)], 3.25, 3.3, "burnt-orange-flat", "pavers", views=("plan",))

    # ── middle box, turned 15 degrees, flying 4.8 m east as a bridge wall, loggia at its end ──
    def glazing(id, box, edge, inside, y0, y1):
        if L == 0:
            return h.plate(id, HO, strip(box, edge, 0.5, -0.5, 0.0, t), y0, y1, layer=1, views=faces(box, edge), **glaze)
        if L == 1:
            return h.plate(id, HO, strip(box, edge, 0.5, -0.5, -inside, t), y0, y1, layer=1, views=faces(box, edge), **glaze)
        p, q = box[edge], box[(edge + 1) % 4]
        span, k = math.hypot(q[0] - p[0], q[1] - p[1]) - 1.0, (3 if L == 3 else 2)
        h.plate(id, HO, strip(box, edge, 0.5, -0.5, -inside, t), y0, y1, layer=1, views=faces(box, edge), **glaze)
        for i in range(1, k):
            h.plate(f"{id}-mullion-{i}", HO, strip(box, edge, 0.5 + span * i / k - 0.05, 0.5 + span * i / k + 0.05, -inside + t, t), y0, y1, "brown-black", "aluminium", layer=2, views=faces(box, edge))

    if L >= 1:
        h.plate("middle-floor", HO, MIDDLE, 2.65, 3.25, **render)
        h.plate("middle-wall-south", HO, strip(MIDDLE, 0, 0, 0, -0.5, 0.5), 3.25, 5.95, **render)
        h.plate("middle-wall-north", HO, strip(MIDDLE, 2, 0, 0, -0.5, 0.5), 3.25, 5.95, **render)
        h.plate("middle-roof", HO, MIDDLE, 5.95, 6.35, **render)
        h.plate("middle-loggia-railing", HO, strip(MIDDLE, 1, 0.5, -0.5, -0.3, thin), 3.25, 4.25, **rail)
        h.plate("middle-balcony", HO, inset(MIDDLE, 0.4), 6.35, 6.4, "burnt-orange-flat", "pavers", views=("plan",))
    else:
        h.plate("middle-box", HO, MIDDLE, 2.85, 6.35, **render)
    glazing("middle-loggia-glass", MIDDLE, 1, 1.75, 3.25, 5.95)
    glazing("middle-west-glass", MIDDLE, 3, 0.25, 3.25, 5.95)

    # ── top box, turned another 15 degrees, flying 4.3 m west on the pipe ──
    if L >= 1:
        h.plate("top-floor", HO, TOP, 5.75, 6.35, **render)
        h.plate("top-wall-south", HO, strip(TOP, 0, 0, 0, -0.55, 0.55), 6.35, 9.05, **render)
        h.plate("top-wall-north", HO, strip(TOP, 2, 0, 0, -0.55, 0.55), 6.35, 9.05, **render)
        h.plate("top-roof", HO, TOP, 9.05, 9.85, **render)
        h.plate("top-roof-gravel", HO, inset(TOP, 0.4), 9.85, 9.9, "burnt-orange", "gravel", views=("plan",))
    else:
        h.plate("top-box", HO, TOP, 5.95, 9.85, **render)
    glazing("top-east-glass", TOP, 1, 0.2, 6.35, 9.05)
    glazing("top-west-glass", TOP, 3, 0.2, 6.35, 9.05)
    # ── windows of the long walls: the row of five tiny ones at each end of the middle box, the few larger ones; the north walls face away from both elevations ──
    tiny = {"middle-south": (0, (12.3, 13.0, 13.7, 14.4, 15.5)), "middle-north": (2, (1.0, 2.1, 2.8, 3.5, 4.2))}
    for id, (e, at) in tiny.items():
        w = 0.38 if L >= 2 else 0.5 if L == 1 else 0.8
        for i, c in enumerate(at if L >= 1 else (at[0] + 0.2, (at[0] + at[-1]) / 2, at[-1] - 0.2)):
            h.plate(f"{id}-tiny-window-{i + 1}", HO, strip(MIDDLE, e, c - w / 2, c + w / 2, 0.0, t), 5.0 - w / 2, 5.0 + w / 2, "teal-flat", "triple-glazing", role="glazing", layer=1, views=faces(MIDDLE, e))
    larger = (("middle-south", MIDDLE, 0, 3.25, ((2.0, 1.08, 0.96), (9.0, 1.08, 0.96), (10.9, 0.68, 1.46))), ("middle-north", MIDDLE, 2, 3.25, ((6.9, 1.08, 0.96), (14.5, 1.08, 0.96))), ("top-south", TOP, 0, 6.35, ((2.5, 1.08, 0.96), (6.2, 0.68, 1.46), (13.3, 1.08, 0.96))), ("top-north", TOP, 2, 6.35, ((5.9, 1.08, 0.96), (12.5, 1.08, 0.96))))
    for id, box, e, y, row in larger:
        for i, (c, w, up) in enumerate(row):
            if L == 0 and w < 1:
                continue
            h.plate(f"{id}-window-{i + 1}", HO, strip(box, e, c - w / 2, c + w / 2, 0.0, t), y + up, y + 2.24, "teal-flat", "triple-glazing", role="glazing", layer=1, views=faces(box, e))
            if L == 3:
                h.plate(f"{id}-sill-{i + 1}", HO, strip(box, e, c - w / 2 - 0.08, c + w / 2 + 0.08, 0.0, 0.1), y + up - 0.08, y + up, "brown-black", "aluminium", layer=1, views=faces(box, e))
    if L == 3:
        for id, box, y in (("middle", MIDDLE, 6.35), ("top", TOP, 9.85)):
            for e in range(4):
                h.plate(f"{id}-coping-{e}", HO, strip(box, e, 0, 0, -0.12, 0.12), y, y + 0.05, "brown-black", "aluminium")
        for id, x, z in (("south", (-7, 7), (-4, -3.88)), ("north", (-7, 7), (3.88, 4)), ("east", (6.88, 7), (-3.88, 3.88)), ("west", (-7, -6.88), (-3.88, 3.88))):
            h.box(f"ground-coping-{id}", HO, x, (3.25, 3.3), z, "brown-black", "aluminium")

    # ── glass rails of the two balconies ──
    for id, x, z in () if L == 0 else (("east", (6.85 - thin / 2, 6.85 + thin / 2), (-3.05, -0.6)), ("south", (-6.05, 6.05), (-3.85 - thin / 2, -3.85 + thin / 2)), ("west", (-6.85 - thin / 2, -6.85 + thin / 2), (-3.05, 3.05)), ("north", (-6.05, -2.2), (3.85 - thin / 2, 3.85 + thin / 2))):
        h.box(f"middle-balcony-glass-{id}", HO, x, (3.25, 4.1), z, **rail)
    for id, a, b in () if L == 0 else (("south", (7.27, -0.2), (11.57, 0.96)), ("east", (12.12, 1.98), (10.93, 6.43)), ("north", (9.94, 7.0), (4.58, 5.57))):
        k = math.hypot(b[0] - a[0], b[1] - a[1])
        q = ((b[1] - a[1]) / k * thin, -(b[0] - a[0]) / k * thin)
        h.plate(f"top-balcony-glass-{id}", HO, [a, b, (round(b[0] + q[0], 4), round(b[1] + q[1], 4)), (round(a[0] + q[0], 4), round(a[1] + q[1], 4))], 6.35, 7.2, **rail)

    # ── the pipe: rail of the middle balcony, then the prop of the top box; thinner rails beside it ──
    r = (0.12, 0.1, 0.085, 0.085)[L]
    q = (0.09, 0.06, 0.05, 0.045)[L]
    run = [(6.85, 3.17, -0.9), (6.85, 3.69, -1.04), (6.85, 4.06, -1.42), (6.85, 4.2, -1.93), (6.85, 4.2, -3.05), (6.74, 4.2, -3.45), (6.45, 4.2, -3.74), (6.05, 4.2, -3.85), (-6.05, 4.2, -3.85), (-6.45, 4.2, -3.74), (-6.74, 4.2, -3.45), (-6.85, 4.2, -3.05), (-6.85, 4.2, -2.9), (-6.91, 4.26, -2.48), (-7.07, 4.42, -2.14), (-7.27, 4.69, -1.86), (-7.48, 5.04, -1.66), (-7.63, 5.48, -1.54), (-7.7, 6.0, -1.5)]
    if L <= 1:
        run = [run[i] for i in (0, 2, 3, 4, 6, 7, 8, 10, 11, 12, 14, 16, 18)]
    h.pipe("pipe", HO, [(*p, r) for p in run], **pipe)
    if L >= 2:
        h.post("pipe-post", HO, -6.85, -2.9, [(3.25, r), (4.2, r)], **pipe)
    if L == 3:
        for i, (x, z) in enumerate(((-6.85, -1.5), (-6.85, 0.0), (-6.85, 1.5), (-6.85, 3.05), (-6.05, 3.85), (-4.5, 3.85), (-2.9, 3.85), (-6.05, -3.85), (-3.0, -3.85), (0.0, -3.85), (3.0, -3.85), (6.05, -3.85), (6.85, -3.05), (6.85, -1.93))):
            h.post(f"rail-post-{i + 1:02d}", HO, x, z, [(3.25, q * 0.7), (4.16, q * 0.5)], **pipe)
    west = [(-6.85, 3.17, -2.6), (-6.85, 3.69, -2.46), (-6.85, 4.06, -2.08), (-6.85, 4.2, -1.57), (-6.85, 4.2, 3.05), (-6.74, 4.2, 3.45), (-6.45, 4.2, 3.74), (-6.05, 4.2, 3.85), (-2.9, 4.2, 3.85), (-2.38, 4.06, 3.85), (-2.01, 3.69, 3.85), (-1.87, 3.17, 3.85)]
    east = [(7.26, 6.27, -0.16), (7.39, 6.79, -0.12), (7.76, 7.16, -0.02), (8.25, 7.3, 0.11), (11.56, 7.3, 0.99), (11.92, 7.3, 1.2), (12.15, 7.3, 1.77), (10.93, 7.3, 6.42), (10.73, 7.3, 6.78), (10.16, 7.3, 7.01), (5.59, 7.3, 5.81), (5.1, 7.16, 5.68), (4.73, 6.79, 5.58), (4.6, 6.27, 5.55)]
    if L <= 1:
        west, east = [west[i] for i in (0, 2, 3, 4, 6, 7, 8, 9, 11)], [east[i] for i in (0, 2, 3, 4, 6, 7, 9, 10, 11, 13)]
    if L >= 2:
        h.pipe("rail-west", HO, [(*p, q) for p in west], **pipe)
        h.pipe("rail-east", HO, [(*p, q) for p in east], **pipe)

    en = {3: "full print", 2: "poster", 1: "stencil", 0: "pictogram"}[L]
    de = {3: "Volldruck", 2: "Plakat", 1: "Schablone", 0: "Piktogramm"}[L]
    proportions = {
        3: ("True sizes and turns of the three boxes, of the terrace and of the 15 % slope within the 10 % envelope; the pipe keeps its true 168 mm, the thin rails their 89 mm.", "Wahre Masse und Drehungen der drei Boxen, der Terrasse und des 15-%-Hangs innerhalb der 10-%-Hülle; das Rohr behält seine wahren 168 mm, die dünnen Geländer ihre 89 mm."),
        2: ("As 1:50, thin rails 100 mm.", "Wie 1:50, dünne Geländer 100 mm."),
        1: ("As 1:100, pipe 200 mm, thin rails 120 mm; rail glass 40 mm thick so it prints.", "Wie 1:100, Rohr 200 mm, dünne Geländer 120 mm; Geländerglas 40 mm stark, damit es druckt."),
        0: ("As 1:200, pipe 240 mm and thin rails 180 mm so they carry as colour; rail glass and panes 80 mm thick.", "Wie 1:200, Rohr 240 mm und dünne Geländer 180 mm, damit sie als Farbe tragen; Geländerglas und Scheiben 80 mm stark."),
    }[L]
    simplified = {
        3: ("Each box is a cream floor plate, two long walls and a roof plate with the end glazing pasted between, cut in three by brown-black mullions; the valley front is four framed panes; the balcony rail stands on fourteen turned posts, brown-black copings edge the roofs; the slope is six teal cuts on a dark base; the pool is a cream box with the water pasted in; brown-black copings run round the roofs of the two turned boxes; the long walls carry their few solid teal windows on brown-black sills and the row of five tiny ones at each end of the middle box.", "Jede Box ist eine cremefarbene Bodenplatte, zwei Längswände und eine Dachplatte mit dazwischen geklebter Stirnverglasung, von braunschwarzen Pfosten dreigeteilt; die Talfront besteht aus vier gerahmten Scheiben; das Balkongeländer steht auf vierzehn gedrechselten Pfosten, braunschwarze Abdeckungen fassen die Dächer; der Hang besteht aus sechs petrolfarbenen Schnitten auf dunklem Sockel; das Becken ist ein cremefarbener Kasten mit eingeklebtem Wasser; braunschwarze Abdeckungen laufen um die Dächer der zwei gedrehten Boxen; die Längswände tragen ihre wenigen vollflächig petrolfarbenen Fenster auf braunschwarzen Fensterbänken und an jedem Ende der mittleren Box die Reihe der fünf winzigen."),
        2: ("Against 1:50: end glazing with one mullion, window sills, rail posts and roof copings are gone, two water glints instead of three, no veranda boards.", "Gegenüber 1:50: Stirnverglasung mit einem Pfosten, Fensterbänke, Geländerpfosten und Dachabdeckungen entfallen, zwei statt drei Wasserglanzlichter, keine Verandabretter."),
        1: ("Against 1:100: frames merge into their panes, brown-black is replaced by solid teal (three inks), every glazing is one pane, the slope behind the house is one cut, the cellar is one mass, the pipe has single-cut bends; the thin pipe rails, the pipe post, the veranda step, the back retaining walls and glints are gone.", "Gegenüber 1:100: Rahmen gehen in den Scheiben auf, Braunschwarz wird durch Petrol-Vollton ersetzt (drei Farben), jede Verglasung ist eine Scheibe, der Hang hinter dem Haus ist ein Schnitt, der Keller eine Masse, das Rohr hat einfach geschnittene Bögen; die dünnen Rohrgeländer, der Rohrpfosten, die Verandastufe, die hinteren Stützmauern und Glanzlichter entfallen."),
        0: ("Against 1:200: each of the three boxes is one cream mass with its end glazing pasted on the face; only plot, terrace, pool, veranda, the three boxes, their glass, the pipe, the larger windows and the tiny rows as three enlarged windows each are left.", "Gegenüber 1:200: jede der drei Boxen ist eine cremefarbene Masse mit auf die Stirn geklebter Verglasung; es bleiben nur Grundstück, Terrasse, Becken, Veranda, die drei Boxen, ihr Glas, das Rohr, die grösseren Fenster und die winzigen Reihen als je drei vergrösserte Fenster."),
    }[L]
    omitted = {
        3: ("Interior walls and the common stair, foundations, the heat pump, the end cheeks of the turned boxes, and the frames of the small windows.", "Innenwände und die gemeinsame Treppe, Fundamente, die Wärmepumpe, die Stirnwangen der gedrehten Boxen, und die Rahmen der kleinen Fenster."),
        2: ("As 1:50.", "Wie 1:50."),
        1: ("As 1:100.", "Wie 1:100."),
        0: ("As 1:200, and the glass rails of the balconies, the loggia recess, the roof coverings and the entrance path.", "Wie 1:200, dazu die Glasgeländer der Balkone, der Loggiarücksprung, die Dachbeläge und der Eingangsweg."),
    }[L]
    d = decisions(
        (f"Retro {en}: three cream boxes stacked on a teal slope, each turned 15 degrees against the one below; the ground-floor box reaches 3 m over the burnt-orange veranda of the garden level, the middle box flies 4.8 m east as a bridge wall with a loggia at its end, the top box 4.3 m west, propped by the one mustard pipe that first runs round the middle balcony as its rail; every cantilever roof is a balcony behind glass; the pool lies parallel to the bottom box on the garden terrace.", f"Retro-{de}: drei cremefarbene Boxen auf einem petrolfarbenen Hang gestapelt, jede um 15 Grad gegen die untere gedreht; die Erdgeschossbox greift 3 m über die Veranda in gebranntem Orange des Gartengeschosses, die mittlere Box fliegt als Wandscheibe mit einer Loggia am Ende 4,8 m nach Osten, die obere 4,3 m nach Westen, gestützt vom einen senfgelben Rohr, das zuerst als Geländer um den mittleren Balkon läuft; jedes Kragdach ist ein Balkon hinter Glas; das Becken liegt parallel zur untersten Box auf der Gartenterrasse."),
        proportions, simplified, omitted)
    h.write(d, d, NOTES if s == 50 else None)


if __name__ == "__main__":
    for s in [int(a) for a in sys.argv[1:]] or (50, 100, 200, 500):
        build(s)
