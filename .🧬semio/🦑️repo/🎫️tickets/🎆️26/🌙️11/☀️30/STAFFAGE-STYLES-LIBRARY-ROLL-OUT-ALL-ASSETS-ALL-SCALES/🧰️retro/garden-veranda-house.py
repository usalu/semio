"""🏡 Garden veranda house in retro: the white L bungalow as a paper cut-out on a television-screen plot, burnt-orange roof and boomerang larch veranda on turned legs, teal glass, the mustard pipe leaning out of the lawn and running round the roof balcony."""
import sys

from retro_h_house import House, bez, decisions, soft

SLUG = "garden-veranda-house"
NOTES = {"en": "Handcrafted retro rendition: a mid-century print of the bungalow, every wall, pane, leg and the pipe set by hand per scale on the rig of the house.", "de": "Handgefertigte Retro-Wiedergabe: ein Druck der Jahrhundertmitte des Bungalows, jede Wand, Scheibe, jedes Bein und das Rohr je Massstab von Hand auf das Rig des Hauses gesetzt."}


def build(s):
    L = {50: 3, 100: 2, 200: 1, 500: 0}[s]
    h = House(SLUG, s)
    dark = "brown-black" if L >= 2 else "teal-flat"
    thin = {3: 0.02, 2: 0.02, 1: 0.04, 0: 0.08}[L]
    S, HO, C = "site", "house", "cantilever"

    # ── plot ──
    h.plate("soil", S, soft(-16, 16, -14, 14, 2.4, n=(5, 4, 3, 2)[3 - L]), -2.0, -0.15, dark, "soil", role3="ground")
    h.plate("lawn", S, soft(-16, 16, -14, 14, 2.4, n=(5, 4, 3, 2)[3 - L]), -0.15, 0.0, "teal", "lawn", role3="ground")
    if L >= 1:
        elbow = bez((1.0, -3.4), (1.0, -2.0), (1.0, -2.0), (2.4, -2.0), n=(5, 4, 3)[3 - L])
        h.plate("gravel", S, [(-3.1, -8.4), (1.0, -8.4)] + elbow + [(4.5, -2.0), (4.5, 1.9), (-3.1, 1.9)], 0.0, 0.03, "cream", "gravel", role="detail", role3="ground", **({"hatch": "shade"} if L >= 2 else {}))
    if L == 3:
        for i, x in enumerate((-15.4, -14.5, -13.6, -12.7)):
            h.box(f"path-slab-{i + 1}", S, (x, x + 0.8), (0.0, 0.04), (5.0, 7.0), "cream", "paving", role="detail", role3="ground")
    elif L >= 1:
        h.box("path", S, (-16, -11.9), (0.0, 0.04), (5.0, 7.0), "cream", "paving", role="detail", role3="ground")

    # ── the house on its recessed plinth ──
    h.plate("plinth", HO, [(-8.5, -7.5), (-3.0, -7.5), (-3.0, 2.0), (3.5, 2.0), (3.5, 7.5), (-8.5, 7.5)], -0.8, 0.55, dark, "concrete")
    h.plate("floor", HO, [(-9, -8), (-2.5, -8), (-2.5, 1.5), (4, 1.5), (4, 8), (-9, 8)], 0.55, 1.0, "cream", "concrete", role="detail")
    h.box("floor-tip", C, (4, 9), (0.55, 1.0), (1.5, 8), "cream", "concrete", role="detail")
    h.box("wall-north", HO, (-9, 4), (1.0, 4.65), (7.6, 8.0), "cream", "render", role="detail")
    h.box("wall-north-tip", C, (4, 9), (1.0, 5.2), (7.6, 8.0), "cream", "render", role="detail")
    h.box("wall-south", HO, (-2.5, 4), (1.0, 4.65), (1.5, 1.9), "cream", "render", role="detail")
    h.box("wall-south-tip", C, (4, 9), (1.0, 4.3), (1.5, 1.9), "cream", "render", role="detail")
    h.box("wall-west", HO, (-9, -8.6), (1.0, 4.65), (-8, 7.6), "cream", "render", role="detail")
    h.box("wall-wing-south", HO, (-8.6, -2.5), (1.0, 4.65), (-8, -7.6), "cream", "render", role="detail")
    h.box("wall-wing-east", HO, (-2.9, -2.5), (1.0, 4.65), (-7.6, 1.9), "cream", "render", role="detail")
    h.box("tip-fascia", C, (8.6, 9.0), (3.7, 4.3), (1.9, 7.6), "cream", "render", role="detail")
    if L == 3:
        for id, bone, x, y, z in (("north", HO, (-9, 4), 4.65, (7.88, 8.0)), ("north-tip", C, (4, 9), 5.2, (7.88, 8.0)), ("south", HO, (-2.5, 4), 4.65, (1.5, 1.62)), ("south-tip", C, (4, 9), 4.3, (1.5, 1.62)), ("west", HO, (-9, -8.88), 4.65, (-8, 7.88)), ("wing-south", HO, (-8.88, -2.5), 4.65, (-8, -7.88)), ("wing-east", HO, (-2.62, -2.5), 4.65, (-7.88, 1.5)), ("tip", C, (8.88, 9.0), 4.3, (1.62, 7.88))):
            h.box(f"coping-{id}", bone, x, (y, y + 0.05), z, "brown-black", "aluminium")
    h.plate("roof", HO, [(-8.6, -7.6), (-2.9, -7.6), (-2.9, 1.9), (4, 1.9), (4, 7.6), (-8.6, 7.6)], 3.7, 4.15, "burnt-orange", "roof-finish", views=("plan",))
    h.box("roof-tip", C, (4, 8.6), (3.7, 4.15), (1.9, 7.6), "burnt-orange", "roof-finish", views=("plan",))

    # ── roof hatch with its sliding lid ──
    h.box("hatch-upstand", HO, (-0.05, 4.05), (4.15, 4.45), (6.35, 7.6), dark, "aluminium")
    if L >= 2:
        h.box("hatch-lid-frame", "hatch-lid", (-0.05, 4.05), (4.45, 4.5), (6.35, 7.6), "brown-black", "aluminium")
        h.box("hatch-lid", "hatch-lid", (0.05, 3.95), (4.5, 4.55), (6.45, 7.5), "teal-flat", "glass", role="glazing")
    else:
        h.box("hatch-lid", "hatch-lid", (-0.05, 4.05), (4.45, 4.55), (6.35, 7.6), "teal-flat", "glass", role="glazing")

    # ── openings: panes pasted on the walls ──
    def pane(id, bone, face, a0, a1, y0, y1, big=False, frame=0.07, out=0.0):
        at, sign, axis = face
        views = ("elevation",) if axis == "z" else ("front",)
        t = 0.02 if L >= 1 else 0.04
        d0, d1, d2 = at + sign * out, at + sign * (out + t), at + sign * (out + 2 * t)
        span = lambda lo, hi, a, b: dict(zip(("x", "y", "z"), ((a, b), (y0, y1), (lo, hi)) if axis == "z" else ((lo, hi), (y0, y1), (a, b))))
        if L == 3 or (L == 2 and big):
            h.box(id + "-frame", bone, **span(d0, d1, a0, a1), sw="brown-black", mat="aluminium", views=views)
            h.box(id, bone, **{k: v if k != "y" else (y0 + frame, y1 - frame) for k, v in span(d1, d2, a0 + frame, a1 - frame).items()}, sw="teal" if big else "teal-flat", mat="glass", role="glazing", views=views)
        else:
            h.box(id, bone, **span(d0, d1, a0, a1), sw="teal" if big and L == 1 else "teal-flat", mat="glass", role="glazing", views=views)

    south_wing, south_bar, north, west, east_wing = (-8.0, -1, "z"), (1.5, -1, "z"), (8.0, 1, "z"), (-9.0, -1, "x"), (-2.5, 1, "x")
    pane("window-wing-south", HO, south_wing, -7.5, -4.0, 1.0, 3.4, big=True)
    pane("glass-fixed", HO, south_bar, -1.7, 0.85, 1.0, 3.4, big=True)
    pane("glass-sliding", "slider", south_bar, 0.75, 3.3, 1.0, 3.4, big=True, out=0.05 if L >= 1 else 0.09)
    half = (0.25, 0.22, 0.18, 0.18)[L]
    for i, x in enumerate((4.85, 5.85, 6.85, 7.85)):
        pane(f"tiny-south-{i + 1}", C, south_bar, x - half, x + half, 2.75 - half, 2.75 + half)
        pane(f"tiny-north-{i + 1}", C, north, x - half, x + half, 2.75 - half, 2.75 + half)
    if L >= 1:
        pane("window-north-kitchen", HO, north, -8.0, -6.5, 2.5, 3.0)
        pane("window-west-bed", HO, west, -7.0, -5.4, 1.9, 3.4)
        pane("window-west-bath", HO, west, -3.5, -1.5, 2.4, 3.0)
        if L >= 2:
            h.box("door-frame", HO, (-9.02, -9.0), (1.0, 3.2), (5.5, 6.6), "brown-black", "aluminium", views=("front",))
            h.box("door", HO, (-9.04, -9.02), (1.0, 3.13), (5.57, 6.53), "burnt-orange-flat", "larch", views=("front",))
        else:
            h.box("door", HO, (-9.04, -9.0), (1.0, 3.2), (5.5, 6.6), "burnt-orange-flat", "larch", views=("front",))
    if L >= 2:
        pane("window-north-tech", HO, north, -2.0, -1.5, 2.5, 3.0)
        pane("window-west-hall", HO, west, 0.1, 1.1, 2.4, 3.0)
    pane("window-wing-east-1", HO, east_wing, -7.1, -4.9, 1.0, 3.4, big=True)
    pane("window-wing-east-2", HO, east_wing, -3.5, -1.3, 1.0, 3.4, big=True)
    if L >= 1:
        pane("window-wing-east-3", HO, east_wing, 0.0, 0.8, 2.2, 3.0)

    # ── loggia: glass front, glass railing, roof balcony ──
    t = 0.05 if L >= 1 else 0.08
    if L >= 2:
        for i, z in enumerate((1.9, 3.8, 5.7)):
            h.box(f"glass-front-{i + 1}", C, (7.5 - t, 7.5), (1.0, 3.7), (z, z + 1.9), "teal", "glass", role="glazing")
    else:
        h.box("glass-front", C, (7.5 - t, 7.5), (1.0, 3.7), (1.9, 7.6), "teal", "glass", role="glazing")
    if L == 3:
        for i, z in enumerate((3.8, 5.7)):
            h.box(f"glass-fin-{i + 1}", C, (7.5, 7.56), (1.0, 3.7), (z - 0.02, z + 0.02), "brown-black", "aluminium")
    if L >= 2:
        h.box("loggia-deck", C, (7.56, 8.6), (1.0, 1.03), (1.9, 7.6), "burnt-orange-flat", "larch", views=("plan",))
    h.box("rail-loggia", C, (8.8 - thin, 8.8), (1.0, 2.1), (1.9, 7.6), "teal-flat", "rail-glass", role="detail")
    h.box("rail-roof-east", C, (8.8 - thin, 8.8), (4.3, 5.2), (1.9, 7.6), "teal-flat", "rail-glass", role="detail")
    if L >= 1:
        h.box("rail-roof-south", C, (4.7, 8.5), (4.3, 5.07), (1.7 - thin / 2, 1.7 + thin / 2), "teal-flat", "rail-glass", role="detail")
        h.box("rail-roof-west", C, (4.0 - thin / 2, 4.0 + thin / 2), (4.15, 5.07), (2.3, 5.5), "teal-flat", "rail-glass", role="detail")

    # ── the pipe: column of the tip out of the lawn, then handrail of the roof balcony ──
    r = (0.11, 0.1, 0.1, 0.1)[L]
    lean = [(9.15, 0.0, 0.62), (9.15, 0.95, 1.12), (9.15, 2.0, 1.52), (9.15, 3.0, 1.7)] if L >= 1 else [(9.15, 0.0, 0.62), (9.15, 1.5, 1.36), (9.15, 3.0, 1.7)]
    turn1 = [(9.15, 4.5, 1.7), (9.0, 4.95, 1.7), (8.55, 5.15, 1.7)] if L >= 1 else [(9.15, 4.6, 1.7), (8.6, 5.15, 1.7)]
    turn2 = [(4.65, 5.15, 1.7), (4.2, 5.15, 1.88), (4.0, 5.15, 2.35)] if L >= 1 else [(4.55, 5.15, 1.7), (4.0, 5.15, 2.25)]
    turn3 = [(4.0, 5.15, 5.5), (4.0, 4.95, 5.97), (4.0, 4.5, 6.15)] if L >= 1 else [(4.0, 5.15, 5.6), (4.0, 4.6, 6.15)]
    h.pipe("pipe", C, [(*p, r) for p in lean + turn1 + turn2 + turn3 + [(4.0, 4.15, 6.15)]], "mustard-flat", "pipe-steel")
    if L >= 2:
        h.bead("pipe-foot", C, (9.15, 0.03, 0.62), (0.27, 0.035, 0.27), "mustard-flat", "pipe-steel")
    if L == 3:
        h.box("pipe-fin", C, (9.0, 9.1), (3.45, 3.95), (1.67, 1.73), "mustard-flat", "pipe-steel")

    # ── boomerang veranda on turned legs, steps ──
    inner = bez((0.5, -3.3), (0.5, -1.5), (0.5, -1.5), (2.3, -1.5), n=(6, 5, 3, 2)[3 - L])
    h.plate("deck", S, [(-2.5, -8), (0.5, -8)] + inner + [(4, -1.5), (4, 1.5), (-2.5, 1.5)], 0.8, 0.98, "burnt-orange", "larch", **({"hatch": "rule"} if L == 3 else {}))
    legs = {3: [(3.7, -1.2), (1.95, -1.2), (0.3, -3.3), (0.2, -5.5), (0.2, -7.7), (-2.2, -7.7), (-2.2, -4.6), (-2.2, -1.5), (-2.2, 1.2), (0.8, 1.2), (3.7, 1.2)], 2: [(3.7, -1.2), (1.95, -1.2), (0.3, -3.3), (0.2, -7.7), (-2.2, -7.7), (-2.2, -1.5), (3.7, 1.2)], 1: [(3.7, -1.2), (0.3, -3.3), (0.2, -7.7), (-2.2, -7.7)], 0: [(3.65, -1.15), (0.25, -7.65)]}[L]
    top, foot = {3: (0.11, 0.045), 2: (0.11, 0.045), 1: (0.12, 0.05), 0: (0.15, 0.06)}[L]
    for i, (x, z) in enumerate(legs):
        h.post(f"leg-{i + 1}", S, x, z, [(0.0, foot), (0.8, top)], dark, "larch")
    rise = {3: 5, 2: 4, 1: 2, 0: 0}[L]
    if rise:
        go, up = 1.72 / rise, 0.8 / rise
        east = [(4.0, 0.0), (5.72, 0.0)] + [q for k in range(rise) for q in ((5.72 - k * go, (k + 1) * up), (5.72 - (k + 1) * go, (k + 1) * up))]
        south = [(-8.0, 0.0), (-9.72, 0.0)] + [q for k in range(rise) for q in ((-9.72 + k * go, (k + 1) * up), (-9.72 + (k + 1) * go, (k + 1) * up))]
    else:
        east, south = [(4.0, 0.0), (5.72, 0.0), (4.0, 0.8)], [(-8.0, 0.0), (-9.72, 0.0), (-8.0, 0.8)]
    h.side("steps-east", S, east, -1.5, 1.5, dark if L >= 2 else "burnt-orange-flat", "larch")
    h.cross("steps-south", S, south, -2.5, 0.5, dark if L >= 2 else "burnt-orange-flat", "larch")
    if L >= 2:
        for k in range(rise):
            h.box(f"tread-east-{k + 1}", S, (5.72 - (k + 1) * go, 5.76 - k * go), ((k + 1) * up, (k + 1) * up + 0.04), (-1.5, 1.5), "burnt-orange-flat", "larch")
            h.box(f"tread-south-{k + 1}", S, (-2.5, 0.5), ((k + 1) * up, (k + 1) * up + 0.04), (-9.76 + k * go, -9.72 + (k + 1) * go), "burnt-orange-flat", "larch")

    # ── entrance stair and heat pump ──
    n = {3: 5, 2: 4, 1: 2, 0: 0}[L]
    flight = [q for k in range(n) for q in ((-11.9 + k * 1.5 / n, (k + 1) * 1.0 / n), (-11.9 + (k + 1) * 1.5 / n, (k + 1) * 1.0 / n))] if n else [(-10.4, 1.0)]
    if L >= 2:
        h.side("entrance-stair", S, [(-10.4, 0.0), (-11.9, 0.0)] + flight, 5.0, 7.0, "cream", "concrete", role="detail")
        h.box("entrance-podium", S, (-10.4, -9.0), (0.0, 1.0), (5.0, 7.0), "cream", "concrete", role="detail")
    else:
        h.side("entrance-stair", S, [(-9.0, 0.0), (-11.9, 0.0)] + flight + [(-9.0, 1.0)], 5.0, 7.0, "cream", "concrete", role="detail")
    if L >= 1:
        h.box("heat-pump", S, (-9.55, -9.1), (0.08 if L == 3 else 0.0, 1.05), (-1.1, 0.0), "teal-flat", "unit-steel")
    if L == 3:
        for i, z in enumerate((-1.0, -0.1)):
            h.box(f"heat-pump-foot-{i + 1}", S, (-9.5, -9.15), (0.0, 0.08), (z - 0.06, z + 0.06), "brown-black", "unit-steel")
        h.bead("heat-pump-fan", S, (-9.56, 0.56, -0.55), (0.02, 0.32, 0.32), "cream", "unit-steel", role="detail")

    # ── print marks ──
    if L >= 2:
        h.mark("elevation", "glint-wing", HO, [(-6.9, 3.25), (-6.3, 3.25), (-7.35, 1.6), (-7.35, 2.5)], "cream", "window-wing-south")
        h.mark("elevation", "glint-sliding", "slider", [(1.5, 3.25), (2.1, 3.25), (0.9, 1.5), (0.9, 2.4)], "cream", "glass-sliding")
        h.mark("front", "glint-front", C, [(6.3, 3.5), (5.5, 3.5), (7.4, 1.4), (7.4, 2.4)], "cream", "glass-front-3")

    en = {3: "full print", 2: "poster", 1: "stencil", 0: "pictogram"}[L]
    de = {3: "Volldruck", 2: "Plakat", 1: "Schablone", 0: "Piktogramm"}[L]
    simplified = {
        3: ("Walls are single cream plates with the panes pasted on in brown-black frames; the three wall layers, the floor build-up and the roof layers are one plate each; the veranda is one boomerang plate with ruled boards on eleven turned legs.", "Wände sind einzelne cremefarbene Platten mit aufgeklebten Scheiben in braunschwarzen Rahmen; die drei Wandschichten, der Bodenaufbau und die Dachschichten sind je eine Platte; die Veranda ist eine Bumerangplatte mit linierten Dielen auf elf gedrechselten Beinen."),
        2: ("Against 1:50: seven legs instead of eleven, four risers instead of five, the board ruling, the paving joints and the fan of the heat pump are gone, the path runs to the plot edge.", "Gegenüber 1:50: sieben statt elf Beine, vier statt fünf Stufen, Dielenraster, Plattenfugen und Ventilator der Wärmepumpe entfallen, der Weg läuft bis zum Grundstücksrand."),
        1: ("Against 1:100: frames merge into their panes, the three panes of the glass front are one, brown-black is replaced by solid teal (three inks), four legs drawn 100 mm thick at the foot, two risers, rail glass drawn 40 mm thick so it prints.", "Gegenüber 1:100: Rahmen gehen in den Scheiben auf, die drei Scheiben der Glasfront sind eine, Braunschwarz wird durch Petrol-Vollton ersetzt (drei Farben), vier Beine am Fuss 100 mm stark, zwei Stufen, Geländerglas 40 mm stark gezeichnet, damit es druckt."),
        0: ("Against 1:200: steps and entrance stair are ramps, two legs drawn 120 mm thick at the foot, rail glass and panes drawn 80 mm thick, the pipe 220 mm thick with single-cut bends.", "Gegenüber 1:200: Treppen und Eingangstreppe sind Rampen, zwei Beine am Fuss 120 mm stark, Geländerglas und Scheiben 80 mm stark, das Rohr 220 mm stark mit einfach geschnittenen Bögen."),
    }[L]
    omitted = {
        3: ("Interior partitions, the roof stair below the hatch, joists and beams of the veranda, stringers, fin plate and footing of the pipe.", "Innenwände, die Dachtreppe unter dem Ausstieg, Balken und Träger der Veranda, Treppenwangen, Fahnenblech und Fundament des Rohrs."),
        2: ("As 1:50, and the glints on the small panes.", "Wie 1:50, dazu die Glanzlichter der kleinen Scheiben."),
        1: ("As 1:100, and the two smallest windows (technical room, hall), the foot plate of the pipe, all glints and hatches.", "Wie 1:100, dazu die zwei kleinsten Fenster (Technik, Diele), die Fussplatte des Rohrs, alle Glanzlichter und Raster."),
        0: ("As 1:200, and the gravel bed, the path, the heat pump, the west and north windows of the house, the door, the south and west rail glass of the roof balcony.", "Wie 1:200, dazu das Kiesbett, der Weg, die Wärmepumpe, die West- und Nordfenster des Hauses, die Tür, das Süd- und Westglas des Dachbalkongeländers."),
    }[L]
    proportions = {
        3: ("True sizes of the house within the 10 % envelope; the plot is cut with television-screen corners of 2.4 m, the veranda elbow is rounded into a boomerang, the legs taper from 220 mm at the deck to 90 mm at the ground, the pipe is drawn 200 mm thick.", "Wahre Masse des Hauses innerhalb der 10-%-Hülle; das Grundstück ist mit Fernsehschirm-Ecken von 2,4 m geschnitten, der Verandawinkel zum Bumerang gerundet, die Beine verjüngen sich von 220 mm am Deck auf 90 mm am Boden, das Rohr ist 200 mm stark gezeichnet."),
        2: ("As 1:50.", "Wie 1:50."),
        1: ("As 1:100; legs 240 mm at the deck and 100 mm at the ground, rail glass 40 mm thick so it prints.", "Wie 1:100; Beine 240 mm am Deck und 100 mm am Boden, Geländerglas 40 mm stark, damit es druckt."),
        0: ("As 1:200; legs 300 mm at the deck and 120 mm at the ground, rail glass and panes 80 mm thick, the pipe 220 mm.", "Wie 1:200; Beine 300 mm am Deck und 120 mm am Boden, Geländerglas und Scheiben 80 mm stark, das Rohr 220 mm."),
    }[L]
    d = decisions(
        (f"Retro {en}: the white L bungalow floating on its dark recessed plinth, the bar cantilevering 5 m over the lawn between two wall beams with four tiny windows each, glazed loggia with glass railing, roof balcony, and the one mustard pipe that leans out of the lawn and runs on as the handrail.", f"Retro-{de}: der weisse L-Bungalow schwebt auf dunklem, zurückgesetztem Sockel, der Riegel kragt 5 m zwischen zwei Wandscheiben mit je vier winzigen Fenstern über den Rasen, verglaste Loggia mit Glasbrüstung, Dachbalkon und das eine senfgelbe Rohr, das sich aus dem Rasen lehnt und als Handlauf weiterläuft."),
        proportions,
        simplified, omitted)
    h.write(d, d, NOTES if s == 50 else None)


if __name__ == "__main__":
    for s in [int(a) for a in sys.argv[1:]] or (50, 100, 200, 500):
        build(s)
