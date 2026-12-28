"""🏡 Garden veranda house in retro: the reed-green L bungalow as a cream paper cut-out with a bold harlequin of petrol rhombi, burnt-orange roof and boomerang larch veranda, teal glass, a stair up the north face to the roof terrace, and the one mustard pipe that rises plumb from the lawn, bends over the corner of the cantilever and runs round the terrace as its railing."""
import sys

from retro_h_house import House, bent, bez, decisions, lattice, rect, rhombus, soft

SLUG = "garden-veranda-house"
NOTES = {"en": "Handcrafted retro rendition: a mid-century print of the reed-green bungalow, every wall, pane, rhombus field, the veranda, the roof stair and the one pipe set by hand per scale on the rig of the house.", "de": "Handgefertigte Retro-Wiedergabe: ein Druck der Jahrhundertmitte des schilfgrünen Bungalows, jede Wand, Scheibe, jedes Rautenfeld, die Veranda, die Dachtreppe und das eine Rohr von Hand je Massstab auf das Rig des Hauses gesetzt."}


def build(s):
    L = {50: 3, 100: 2, 200: 1, 500: 0}[s]
    h = House(SLUG, s)
    dark = "brown-black" if L >= 2 else "teal-flat"
    glass = {3: 0.02, 2: 0.03, 1: 0.05, 0: 0.08}[L]
    S, HO, C = "site", "house", "cantilever"

    # ── plot ──
    plot = soft(-17, 17, -16, 16, 2.4, n=(5, 4, 3, 2)[3 - L])
    h.plate("soil", S, plot, -1.3, -0.15, dark, "soil", role3="ground")
    h.plate("lawn", S, plot, -0.15, 0.0, "mustard", "lawn", role3="ground")
    if L >= 1:
        h.plate("gravel", S, [(-9.9, -10.4), (-3.4, -10.4), (-3.4, -11.3), (1.3, -11.3), (1.3, -1.9), (5.8, -1.9), (5.8, 2.0), (9.9, 2.0), (9.9, 9.3), (2.8, 9.3), (2.8, 10.3), (-3.2, 10.3), (-3.2, 12.2), (-6.0, 12.2), (-6.0, 9.3), (-9.9, 9.3)], 0.0, 0.03, "cream", "gravel", role="detail", role3="ground")
    if L == 3:
        for i, z in enumerate((12.3, 13.23, 14.16, 15.09)):
            h.box(f"path-slab-{i + 1}", S, (-5.6, -3.6), (0.0, 0.04), (z, z + 0.83), "cream", "paving", role="detail", role3="ground")
    elif L >= 1:
        h.box("path", S, (-5.6, -3.6), (0.0, 0.04), (12.2, 16), "cream", "paving", role="detail", role3="ground")

    # ── plinth, floor and the walls, each one cut ──
    h.plate("plinth", HO, [(-9.47, -9.97), (-3.03, -9.97), (-3.03, 2.43), (4.5, 2.43), (4.5, 8.87), (-9.47, 8.87)], -0.8, 0.49, dark, "concrete", views=("elevation", "front"))
    h.plate("floor", HO, [(-9.1, -9.6), (-3.4, -9.6), (-3.4, 2.8), (9.1, 2.8), (9.1, 8.5), (-9.1, 8.5)], 0.49, 1.0, "cream", "skin", role="detail", views=("plan",))
    h.side("wall-north", HO, [(-9.5, 0.49), (9.5, 0.49), (9.5, 4.3), (9.2, 4.3), (9.2, 5.3), (2.34, 5.3), (2.34, 4.15), (1.34, 4.15), (1.34, 5.3), (0.8, 5.3), (0.8, 4.65), (-9.5, 4.65)], 8.5, 8.9, "cream", "skin", role="detail")
    h.side("wall-south", HO, [(-3.0, 0.49), (9.5, 0.49), (9.5, 4.3), (0.8, 4.3), (0.8, 4.65), (-3.0, 4.65)], 2.4, 2.8, "cream", "skin", role="detail")
    h.box("wall-west", HO, (-9.5, -9.1), (0.49, 4.65), (-9.6, 8.5), "cream", "skin", role="detail")
    h.plate("wall-wing", HO, [(-9.5, -10), (-3.0, -10), (-3.0, 2.8), (-3.4, 2.8), (-3.4, -9.6), (-9.5, -9.6)], 0.49, 4.65, "cream", "skin", role="detail", views=("plan",), d3=False)
    h.box("wall-wing-south", HO, (-9.5, -3.0), (0.49, 4.65), (-10, -9.6), "cream", "skin", role="detail", views=("elevation",))
    h.box("wall-wing-east", HO, (-3.4, -3.0), (0.49, 4.65), (-9.6, 2.8), "cream", "skin", role="detail", views=())
    h.box("wall-wing-face", HO, (-3.4, -3.0), (0.49, 4.65), (-10, 2.8), "cream", "skin", role="detail", views=("front",), d3=False)
    h.box("tip-soffit", HO, (9.1, 9.5), (0.49, 1.0), (2.8, 8.5), "cream", "skin", role="detail")
    h.box("tip-fascia", HO, (9.1, 9.5), (3.7, 4.3), (2.8, 8.5), "cream", "skin", role="detail")
    if L == 3:
        for id, x, y, z in (("north", (-9.5, 0.8), 4.65, (8.78, 8.9)), ("guard-west", (0.8, 1.34), 5.3, (8.78, 8.9)), ("guard-east", (2.34, 9.2), 5.3, (8.78, 8.9)), ("south", (-3.0, 0.8), 4.65, (2.4, 2.52)), ("terrace", (0.8, 9.5), 4.3, (2.4, 2.52)), ("tip", (9.38, 9.5), 4.3, (2.52, 8.5)), ("west", (-9.5, -9.38), 4.65, (-9.88, 8.78)), ("wing-south", (-9.5, -3.0), 4.65, (-10, -9.88)), ("wing-east", (-3.12, -3.0), 4.65, (-9.88, 2.4))):
            h.box(f"coping-{id}", HO, x, (y, y + 0.05), z, "brown-black", "coping", layer=2)
    h.plate("roof", HO, [(-9.1, -9.6), (-3.4, -9.6), (-3.4, 2.8), (0.8, 2.8), (0.8, 8.5), (-9.1, 8.5)], 3.7, 4.15, "burnt-orange", "roof-finish", views=("plan",))
    h.box("terrace", HO, (1.2 if L >= 2 else 0.8, 9.1), (3.7, 4.15), (2.8, 8.5), "cream", "paving", role="detail", views=("plan",))
    if L >= 2:
        h.box("terrace-kerb", HO, (0.8, 1.2), (3.7, 4.3), (2.8, 8.5), "burnt-orange-flat", "skin", views=("plan",))

    # ── the rhombi: one harlequin round the whole house, whole figures only ──
    if L >= 1:
        figure, pitch, rows = {3: (rhombus(0.68, 1.08), 0.84, (1.16, 1.88, 2.60, 3.32, 4.04)), 2: (rhombus(0.84, 1.3), 1.04, (1.31, 2.17, 3.03, 3.89)), 1: (rhombus(1.02, 1.6), 1.28, (1.42, 2.60, 3.78))}[L]
        t = {3: 0.02, 2: 0.02, 1: 0.04}[L]
        fields = [
            ("south-wing", (-10.0, -1, "z"), -5.25, (-9.42, -3.08), [(-6.55, -3.95, 1.0, 3.4)]),
            ("east-wing", (-3.0, 1, "x"), -4.05, (-9.92, 2.32), [(-10, 2.4, 0, 0.98), (-8.6, -7.0, 1.0, 3.4), (-5.05, -3.05, 1.0, 3.4), (-2.05, -1.05, 1.0, 3.4), (-0.05, 1.95, 1.0, 3.4)]),
            ("south-bar", (2.4, -1, "z"), 6.25, (-2.92, 9.42), [(-3, 4.5, 0, 0.98), (-2.0, 3.5, 1.0, 3.4), (0.8, 9.5, 4.24, 5), (5.95, 6.55, 2.2, 2.6), (8.2, 8.8, 1.6, 2.2)]),
        ] + ([
            ("north-bar", (8.9, 1, "z"), 7.25, (-9.42, 9.42), [(-3.6, 2.4, 0, 5.3), (-5.7, -3.5, 0, 3.6), (-8.2, -6.8, 1.8, 3.4), (6.95, 7.55, 1.6, 2.2)]),
            ("west", (-9.5, -1, "x"), 0.7, (-9.92, 8.82), [(-7.2, -6.4, 2.2, 3.4), (-4.2, -3.4, 2.2, 3.4), (-3.0, -1.6, 1.8, 3.4), (0.0, 1.4, 1.8, 3.4), (3.8, 4.6, 2.2, 3.4), (6.5, 7.9, 1.8, 3.4)]),
        ] if L >= 1 else [])
        for id, face, axis, span, keep in fields:
            centres = lattice(figure, axis, pitch, rows, span, keep)
            if centres:
                h.ornament(f"rhombi-{id}", HO, face, figure, centres, "teal-flat", t=t)

    # ── stair along the north face up to the roof terrace ──
    n = {3: 18, 2: 9, 1: 6, 0: 0}[L]
    flight = [q for k in range(n) for q in ((-3.6 + k * 5.04 / n, 0.98 + (k + 1) * 3.17 / n), (-3.6 + (k + 1) * 5.04 / n, 0.98 + (k + 1) * 3.17 / n))] if n else [(-3.45, 1.2), (1.44, 4.15)]
    h.side("roof-stair", HO, [(-3.6, 0.0), (-3.6, 0.98)] + flight + [(2.36, 4.15), (2.36, 3.95), (1.57, 3.95), (-3.15, 0.98), (-3.15, 0.0)], 8.9, 9.9, "cream", "concrete", role="detail")
    h.side("roof-stair-guard", HO, [(-3.6, 0.98), (-3.3, 0.98), (1.55, 4.03), (2.38, 4.03), (2.38, 5.15), (1.16, 5.15), (-3.6, 2.16)], 9.9, 9.9 + glass, "teal-flat", "rail-glass", role="detail")

    # ── the lamp-lit room behind the openings: one mustard heart in the L of the storey ──
    h.room("room", HO, [(-8.2, -8.7), (-4.3, -8.7), (-4.3, 3.7), (7.55, 3.7), (7.55, 8.15), (-8.2, 8.15)], 1.0, 3.7, "mustard-flat", "gypsum", views=("elevation", "front"), drawn=[(-9.1, -9.6), (7.55, -9.6), (7.55, 8.5), (-9.1, 8.5)])

    # ── chosen windows ──
    south_wing, south_bar, north, west, east_wing = (-10.0, -1, "z"), (2.4, -1, "z"), (8.9, 1, "z"), (-9.5, -1, "x"), (-3.0, 1, "x")
    h.pane("window-master", HO, south_wing, -6.55, -3.95, 1.0, 3.4, big=True)
    h.pane("glass-fixed", HO, south_bar, -2.0, 0.75, 1.0, 3.4, big=True)
    h.pane("glass-sliding", "slider", south_bar, 0.7, 3.5, 1.0, 3.4, big=True, slides=True)
    grow = {3: 0.0, 2: 0.0, 1: 0.05, 0: 0.15}[L]
    for id, face, a, y, w, k in (("armchair-north", north, 7.25, 1.9, 0.6, 0.6), ("reading", south_bar, 6.25, 2.4, 0.6, 0.4), ("bench", south_bar, 8.5, 1.9, 0.6, 0.6)):
        h.pane(f"window-{id}", HO, face, a - w / 2 - grow, a + w / 2 + grow, y - k / 2 - grow, y + k / 2 + grow)
    for id, a0, a1, y0 in (("master-bath", -7.2, -6.4, 2.2), ("bath", -4.2, -3.4, 2.2), ("child-2", -3.0, -1.6, 1.8), ("child-1", 0.0, 1.4, 1.8), ("technical", 3.8, 4.6, 2.2), ("study-west", 6.5, 7.9, 1.8)):
        if L >= 2 or (L == 1 and a1 - a0 > 1):
            h.pane(f"window-{id}", HO, west, a0, a1, y0, 3.4)
    if L >= 1:
        h.pane("window-study-north", HO, north, -8.2, -6.8, 1.8, 3.4)
        h.pane("door", HO, (8.9, 1, "z"), -5.3, -4.2, 1.0, 3.4, sw="burnt-orange-flat", mat="larch", framed=False)
        h.box("canopy", HO, (-5.7, -3.5), (3.46, 3.6), (8.9, 10.3), "cream", "concrete", role="detail")
    if L >= 2:
        h.pane("window-door-light", HO, north, -4.2, -3.7, 1.0, 3.4)
    for id, a0, a1 in (("bed", -8.6, -7.0), ("gallery-south", -5.05, -3.05), ("gallery-door", -2.05, -1.05), ("gallery-north", -0.05, 1.95)):
        if L >= 1 or id != "gallery-door":
            h.pane(f"window-{id}", HO, east_wing, a0, a1, 1.0, 3.4, big=True)

    # ── loggia: glass front with its sliding middle pane, glass railing ──
    t = 0.05 if L >= 1 else 0.08
    if L == 0:
        h.box("glass-front", C, (7.92, 8.0), (1.0, 3.7), (2.8, 8.5), "teal-flat", "glass", role="glazing")
    for i, z in enumerate((2.8, 4.7, 6.6) if L else ()):
        h.box(f"glass-front-{i + 1}", "loggia-slider" if i == 1 else C, (8.0 - 2 * t, 8.0 - t) if i == 1 else (8.0 - t, 8.0), (1.0, 3.7), (z, z + 1.9), "teal", "glass", role="glazing")
    if L >= 2:
        for i, z in enumerate((4.7, 6.6)):
            h.box(f"glass-fin-{i + 1}", C, (8.0, 8.06), (1.0, 3.7), (z - 0.03, z + 0.03), "brown-black", "frame")
        h.box("loggia-deck", C, (8.06, 9.1), (1.0, 1.03), (2.8, 8.5), "burnt-orange-flat", "larch", views=("plan",))
    if L == 3:
        h.box("rail-loggia", C, (9.28, 9.3), (1.0, 2.06), (2.8, 8.5), "teal-flat", "rail-glass", role="detail")
        h.box("rail-loggia-cap", C, (9.26, 9.32), (2.06, 2.1), (2.8, 8.5), "brown-black", "steel")
    else:
        h.box("rail-loggia", C, (9.3 - glass, 9.3), (1.0, 2.1), (2.8, 8.5), "teal-flat", "rail-glass", role="detail")

    # ── the one pipe: plumb out of the lawn, over the corner of the tip, round the terrace to the wall plate ──
    n = {3: 14, 2: 10, 1: 7, 0: 4}[L]
    h.tube("pipe", C, bent([(9.3, 0.0, 10.1), (9.3, 5.15, 10.1), (9.3, 5.15, 2.6), (1.0, 5.15, 2.6), (1.0, 5.15, 8.5)], 1.6, n), (0.1, 0.1, 0.11, 0.12)[3 - L], "mustard-flat", "pipe-steel", layer={"front": 3, "plan": 3})
    if L >= 2:
        h.box("pipe-plate", S, (9.05, 9.55), (0.0, 0.05), (9.85, 10.35), "brown-black", "steel")
    if L >= 1:
        turn = lambda x, u: bez((x, 4.2), (x, 3.43), (x + u * 0.83, 2.6), (x + u * 1.6, 2.6), n=(6, 5, 3)[3 - L], last=True)
        outer = [(1.0, 8.48)] + turn(1.0, 1) + turn(9.3, -1)[::-1] + [(9.3, 8.48)]
        inner = [(1.0 + glass, 8.48)] + [(x + glass, z + glass) for x, z in turn(1.0, 1)] + [(x - glass, z + glass) for x, z in turn(9.3, -1)[::-1]] + [(9.3 - glass, 8.48)]
        h.plate("rail-terrace", C, outer + inner[::-1], 4.3, 5.07, "teal-flat", "rail-glass", role="detail")

    # ── boomerang veranda, its seating tier and the two flights ──
    elbow = lambda x, z, r: bez((x, z - r), (x, z - r * 0.45), (x + r * 0.45, z), (x + r, z), n=(6, 5, 3, 2)[3 - L], last=True)
    h.plate("deck", S, [(-3, -10), (0, -10)] + elbow(0, -0.6, 1.8) + [(4.5, -0.6), (4.5, 2.4), (-3, 2.4)], 0.79 if L >= 2 else 0.0, 0.98, "burnt-orange", "larch", layer=2, **({"hatch": "rule"} if L == 3 else {}))
    if L >= 2:
        h.plate("deck-base", S, [(-3, -10), (0, -10)] + elbow(0, -0.6, 1.8) + [(4.5, -0.6), (4.5, 2.4), (-3, 2.4)], 0.0, 0.79, dark, "larch", layer=1)
    if L >= 1:
        h.plate("tier", S, [(-3, -10.9), (0.9, -10.9)] + elbow(0.9, -1.5, 1.8) + [(5.4, -1.5), (5.4, 2.4), (-3, 2.4)], 0.3 if L == 3 else 0.0, 0.49, "burnt-orange", "larch")
        if L == 3:
            h.plate("tier-base", S, [(-3, -10.9), (0.9, -10.9)] + elbow(0.9, -1.5, 1.8) + [(5.4, -1.5), (5.4, 2.4), (-3, 2.4)], 0.0, 0.3, dark, "larch")
        h.box("step-east", S, (4.5, 5.1), (0.49, 0.82), (0.0, 1.8), "burnt-orange-flat", "larch")
        h.box("step-east-low", S, (5.4, 6.0), (0.0, 0.33), (0.0, 1.8), "burnt-orange-flat", "larch")
        h.box("step-south", S, (-2.4, -0.6), (0.49, 0.82), (-10.6, -10.0), "burnt-orange-flat", "larch")
        h.box("step-south-low", S, (-2.4, -0.6), (0.0, 0.33), (-11.5, -10.9), "burnt-orange-flat", "larch")
    else:
        h.side("step-east", S, [(4.5, 0.0), (6.0, 0.0), (4.5, 0.98)], 0.0, 1.8, "burnt-orange-flat", "larch")
        h.cross("step-south", S, [(-10.0, 0.0), (-11.5, 0.0), (-10.0, 0.98)], -2.4, -0.6, "burnt-orange-flat", "larch")

    # ── entrance podium, heat pump ──
    n = {3: 5, 2: 4, 1: 2, 0: 0}[L]
    steps = [q for k in range(n) for q in ((11.8 - k * 1.5 / n, (k + 1) * 0.98 / n), (11.8 - (k + 1) * 1.5 / n, (k + 1) * 0.98 / n))] if n else [(10.3, 0.98)]
    h.cross("entrance-stair", S, [(8.9, 0.0), (11.8, 0.0)] + steps + [(8.9, 0.98)], -5.6, -3.62, "cream", "concrete", role="detail")
    if L >= 1:
        h.box("heat-pump", S, (-10.05, -9.6), (0.0, 1.05), (3.15, 4.25), dark, "unit-steel")
    if L == 3:
        h.bead("heat-pump-fan", S, (-10.06, 0.56, 3.7), (0.02, 0.32, 0.32), "cream", "unit-steel", role="detail")

    # ── glints of the print ──
    if L >= 2:
        h.mark("elevation", "glint-master", HO, [(-6.0, 3.25), (-5.4, 3.25), (-6.4, 1.6), (-6.4, 2.5)], "cream", "window-master")
        h.mark("elevation", "glint-sliding", "slider", [(1.7, 3.25), (2.3, 3.25), (1.1, 1.5), (1.1, 2.4)], "cream", "glass-sliding")
        h.mark("front", "glint-front", C, [(7.4, 3.55), (6.8, 3.55), (8.3, 2.25), (8.3, 2.95)], "cream", "glass-front-3")

    en = {3: "full print", 2: "poster", 1: "stencil", 0: "pictogram"}[L]
    de = {3: "Volldruck", 2: "Plakat", 1: "Schablone", 0: "Piktogramm"}[L]
    simplified = {
        3: ("Every wall is one cream cut with its parapet; the layers of the sandwich, of floor and of roof are one plate each; the pressed rhombi are petrol figures of 0.68 x 1.08 m pasted on, about twice their true size and whole everywhere; the panes stand back in brown-black frames in cut openings.", "Jede Wand ist ein cremefarbener Schnitt samt Brüstung; die Schichten von Sandwich, Boden und Dach sind je eine Platte; die eingedrückten Rauten sind aufgeklebte Figuren in Petrol von 0,68 x 1,08 m, etwa doppelt so gross wie wahr und überall ganz; die Scheiben stehen zurückgesetzt in braunschwarzen Rahmen in geschnittenen Öffnungen."),
        2: ("Against 1:50: rhombi of 0.84 x 1.3 m in four rows instead of five, the roof stair with nine steps, four entrance steps; the board ruling, the paving joints, the dark base of the seating tier and the rail cap are gone.", "Gegenüber 1:50: Rauten von 0,84 x 1,3 m in vier statt fünf Reihen, die Dachtreppe mit neun Stufen, vier Eingangsstufen; Dielenraster, Plattenfugen, dunkler Fuss der Sitzstufe und Geländerkappe entfallen."),
        1: ("Against 1:100: rhombi of 1.02 x 1.6 m in three rows, frames merge into their panes, brown-black is replaced by solid teal (three inks), veranda and seating tier are one block each, the roof stair has six steps, rail glass is drawn 50 mm thick.", "Gegenüber 1:100: Rauten von 1,02 x 1,6 m in drei Reihen, Rahmen gehen in den Scheiben auf, Braunschwarz wird durch Petrol-Vollton ersetzt (drei Farben), Veranda und Sitzstufe sind je ein Block, die Dachtreppe hat sechs Stufen, Geländerglas ist 50 mm stark gezeichnet."),
        0: ("Against 1:200: smooth cream walls, stairs as ramps, rail glass and panes 80 mm thick, the small windows 0.9 m wide, the pipe 240 mm thick.", "Gegenüber 1:200: glatte cremefarbene Wände, Treppen als Rampen, Geländerglas und Scheiben 80 mm stark, die kleinen Fenster 0,9 m breit, das Rohr 240 mm stark."),
    }[L]
    omitted = {
        3: ("The furnished interior (behind every opening lies an empty room that ends on a mustard, lamp-lit heart), layers of the walls, window linings, footing of the pipe, handrail of the roof stair, furniture of the veranda.", "Der möblierte Innenraum (hinter jeder Öffnung liegt ein leerer Raum, der auf einem senfgelben, erleuchteten Kern endet), Wandschichten, Fensterlaibungen, Fundament des Rohrs, Handlauf der Dachtreppe, Möbel der Veranda."),
        2: ("As 1:50, and the fan of the heat pump.", "Wie 1:50, dazu der Ventilator der Wärmepumpe."),
        1: ("As 1:100, and the three small west windows, the side light of the door, the loggia deck, the base plate of the pipe, all glints.", "Wie 1:100, dazu die drei kleinen Westfenster, das Seitenlicht der Tür, der Loggiabelag, die Fussplatte des Rohrs, alle Glanzlichter."),
        0: ("As 1:200, and the rhombi, the gravel, the path, the heat pump, the division of the loggia glass, the west and study windows, the door with its canopy, the glazed door of the gallery, the seating tier, the glass under the terrace rail.", "Wie 1:200, dazu die Rauten, der Kies, der Weg, die Wärmepumpe, die Teilung des Loggiaglases, die West- und Arbeitszimmerfenster, die Tür mit Vordach, die Glastür der Galerie, die Sitzstufe, das Glas unter dem Terrassengeländer."),
    }[L]
    proportions = {
        3: ("True sizes of the house; the plot has television-screen corners of 2.4 m, the inner corner of the veranda is rounded into a boomerang, the pipe is drawn 200 mm thick.", "Wahre Masse des Hauses; das Grundstück hat Fernsehschirm-Ecken von 2,4 m, die Innenecke der Veranda ist zum Bumerang gerundet, das Rohr ist 200 mm stark gezeichnet."),
        2: ("As 1:50.", "Wie 1:50."),
        1: ("As 1:100; the three windows of the cantilever 0.7 m wide, the pipe 220 mm.", "Wie 1:100; die drei Fenster der Auskragung 0,7 m breit, das Rohr 220 mm."),
        0: ("As 1:200; every thin part at least 80 mm.", "Wie 1:200; jedes dünne Teil mindestens 80 mm."),
    }[L]
    d = decisions(
        (f"Retro {en}: the L bungalow of reed-green concrete as a cream cut-out{' under a petrol harlequin of rhombi' if L else ''}, its bar reaching 5 m over the lawn between two bridge walls with three windows, each placed for a seat, a glazed loggia at the tip, the larch veranda in the angle, and one mustard pipe that rises from the lawn, bends over the corner and runs round the roof terrace as its railing.", f"Retro-{de}: der L-Bungalow aus schilfgrünem Beton als cremefarbener Scherenschnitt{' unter einem Harlekin aus Petrol-Rauten' if L else ''}, sein Riegel ragt 5 m zwischen zwei Wandscheiben mit drei Fenstern, jedes für einen Sitzplatz gesetzt, über den Rasen, eine verglaste Loggia an der Spitze, die Lärchenveranda im Winkel und ein senfgelbes Rohr, das aus dem Rasen steigt, sich über die Ecke biegt und als Geländer um die Dachterrasse läuft."),
        proportions, simplified, omitted)
    h.write(d, d, NOTES if s == 50 else None)


if __name__ == "__main__":
    for s in [int(a) for a in sys.argv[1:]] or (50, 100, 200, 500):
        build(s)
