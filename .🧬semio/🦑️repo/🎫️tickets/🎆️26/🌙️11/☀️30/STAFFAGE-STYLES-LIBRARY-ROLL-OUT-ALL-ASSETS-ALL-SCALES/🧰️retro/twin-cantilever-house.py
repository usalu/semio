"""🏘️ Twin cantilever house in retro: two crossing cream bars as a paper cut-out, the upper bar with its rows of tiny windows flying 7 m over the boomerang veranda and 4 m over the entrance, burnt-orange roofs, teal glass and pool, the swing under the garden cantilever and the mustard pipe round the roof balcony."""
import sys

from retro_h_house import House, arc, bez, decisions, soft

SLUG = "twin-cantilever-house"
NOTES = {"en": "Handcrafted retro rendition: a mid-century print of the two crossing bars, every wall, pane, post, the swing and the pipe set by hand per scale on the rig of the house.", "de": "Handgefertigte Retro-Wiedergabe: ein Druck der Jahrhundertmitte der zwei gekreuzten Riegel, jede Wand, Scheibe, jeder Pfosten, die Schaukel und das Rohr je Massstab von Hand auf das Rig des Hauses gesetzt."}


def build(s):
    L = {50: 3, 100: 2, 200: 1, 500: 0}[s]
    h = House(SLUG, s)
    h.frame_mat = "frame"
    dark = "brown-black" if L >= 2 else "teal-flat"
    thin = (0.08, 0.04, 0.02, 0.02)[L]
    S, HO = "site", "house"
    cream = dict(sw="cream", role="detail")

    # ── plot: street edge straight, garden corners cut round ──
    n = (2, 3, 4, 5)[L]
    plot = [(-6, -17.5), (22, -17.5)] + arc(19.6, 15.1, 2.4, 2.4, 0, 90, n=n) + arc(-3.6, 15.1, 2.4, 2.4, 90, 180, n=n)
    h.plate("soil", S, plot, -3.0, -0.1, dark, "soil", role3="ground")
    h.plate("lawn", S, plot, -0.1, 0.0, "teal", "lawn", role3="ground")
    h.box("street", S, (-6, 22), (0.0, 0.03), (-17.5, -16.5 if L >= 1 else -15.0), dark, "asphalt", role="body" if L >= 2 else "detail", role3="ground")
    if L >= 1:
        h.box("sidewalk", S, (-6, 22), (0.0, 0.05), (-16.5, -15.0), "cream", "paving", role="detail", role3="ground")
    h.box("path", S, (5.2, 6.6), (0.0, 0.05), (-15.0, -10.05 if L >= 1 else -8.5), "cream", "paving", role="detail", role3="ground")
    if L >= 1:
        h.cross("entrance-step", S, [(-10.05, 0.0), (-10.05, 0.14), (-9.7, 0.14), (-9.7, 0.28), (-8.5, 0.28), (-8.5, 0.0)] if L >= 2 else [(-10.05, 0.0), (-9.7, 0.28), (-8.5, 0.28), (-8.5, 0.0)], 5.0, 6.8, "cream", "paving", role="detail", role3="ground")

    # ── pool: cream pad with the water pasted in ──
    h.plate("pool-coping", S, soft(1.65, 14.35, 10.25, 14.55, 0.6, n=(1, 2, 3, 4)[L]), 0.0, 0.05, "cream", "stone", role="detail", role3="ground")
    h.plate("pool-water", "pool-water", soft(2.0, 14.0, 10.6, 14.2, 0.35, n=(1, 2, 3, 4)[L]), 0.05, 0.08, "teal-flat", "water", role="glazing", role3="ground")
    if L >= 2:
        for i, (x, z) in enumerate(((4.0, 12.9), (7.4, 11.6), (10.6, 13.1))[: L]):
            h.mark("plan", f"pool-wave-{i + 1}", "pool-water", [(x, z), (x + 0.9, z + 0.22), (x + 1.8, z), (x + 0.9, z + 0.09)], "cream", "pool-water")
    h.box("pool-box", S, (14.8, 15.6), (0.0, 0.6), (10.8, 11.6), "burnt-orange-flat", "larch")

    # ── veranda: a T with rounded armpits, low steps ──
    k = (2, 3, 5, 6)[L]
    deck = [(0, 2.5), (16, 2.5), (16, 5.7)] + bez((12.3, 5.7), (11, 5.7), (11, 5.7), (11, 7.0), n=k) + [(11, 7.0), (11, 9.8), (4, 9.8)] + bez((4, 7.0), (4, 5.7), (4, 5.7), (2.7, 5.7), n=k) + [(2.7, 5.7), (0, 5.7)]
    h.plate("veranda", S, deck, 0.0, 0.28, "burnt-orange", "larch", **({"hatch": "rule"} if L == 3 else {}))
    if L == 3:
        h.box("veranda-step-east", S, (0, 2.7), (0.0, 0.14), (5.7, 6.05), "burnt-orange-flat", "larch")
        h.box("veranda-step-west", S, (12.3, 16), (0.0, 0.14), (5.7, 6.05), "burnt-orange-flat", "larch")
    if L >= 1:
        h.box("veranda-step-pool", S, (4, 11), (0.0, 0.14), (9.8, 10.25), "burnt-orange-flat", "larch")

    # ── ground bar and entrance block ──
    if L >= 1:
        h.box("wall-ground-north", HO, (0, 16), (0.0, 3.0), (-5.5, -5.1), mat="render", **cream)
        h.box("wall-ground-south", HO, (0, 16), (0.0, 3.0), (2.1, 2.5), mat="render", **cream)
        h.box("wall-ground-east", HO, (0, 0.4), (0.0, 3.0), (-5.1, 2.1), mat="render", **cream)
        h.box("wall-ground-west", HO, (15.6, 16), (0.0, 3.0), (-5.1, 2.1), mat="render", **cream)
    else:
        h.box("ground-bar", HO, (0, 16), (0.0, 3.0), (-5.5, 2.5), mat="render", **cream)
    if L >= 2:
        h.box("wall-entrance-north", HO, (4, 11), (0.0, 3.0), (-8.5, -8.1), mat="render", **cream)
        h.box("wall-entrance-east", HO, (4, 4.4), (0.0, 3.0), (-8.1, -5.5), mat="render", **cream)
        h.box("wall-entrance-west", HO, (10.6, 11), (0.0, 3.0), (-8.1, -5.5), mat="render", **cream)
    else:
        h.box("entrance-block", HO, (4, 11), (0.0, 3.0), (-8.5, -5.5), mat="render", **cream)
    h.plate("slab-upper", HO, [(0, -5.5), (4, -5.5), (4, -12.5), (11, -12.5), (11, -5.5), (16, -5.5), (16, 2.5), (11, 2.5), (11, 9.5), (4, 9.5), (4, 2.5), (0, 2.5)], 3.0, 3.25, mat="concrete", **cream)
    if L >= 1:
        h.box("soffit-garden", HO, (4, 11), (2.85, 3.0), (2.5, 9.5), dark, "mineral-wool")
        h.box("soffit-street", HO, (4, 11), (2.85, 3.0), (-12.5, -8.5), dark, "mineral-wool")
    h.plate("parapet-ground-east", HO, [(0, -5.5), (4, -5.5), (4, -5.1), (0.4, -5.1), (0.4, 2.1), (4, 2.1), (4, 2.5), (0, 2.5)], 3.25, 3.75, mat="render", **cream)
    h.plate("parapet-ground-west", HO, [(16, -5.5), (16, 2.5), (11, 2.5), (11, 2.1), (15.6, 2.1), (15.6, -5.1), (11, -5.1), (11, -5.5)], 3.25, 3.75, mat="render", **cream)
    h.box("roof-ground-east", HO, (0.4, 4), (3.25, 3.45), (-5.1, 2.1), "burnt-orange", "roofing", views=("plan",))
    h.box("roof-ground-west", HO, (11, 15.6), (3.25, 3.45), (-5.1, 2.1), "burnt-orange", "roofing", views=("plan",))

    # ── upper bar: two bridge walls, glazed street end, open garden end ──
    h.box("wall-upper-east", HO, (4, 4.4), (3.25, 6.85), (-12.5, 9.5), mat="render", **cream)
    h.box("wall-upper-west", HO, (10.6, 11), (3.25, 6.85), (-12.5, 9.5), mat="render", **cream)
    h.box("wall-upper-street", HO, (4.4, 10.6), (3.25, 6.85), (-12.5, -12.1), mat="render", **cream)
    h.box("fascia-garden", HO, (4.4, 10.6), (6.1, 6.85), (9.1, 9.5), mat="render", **cream)
    h.box("roof-upper", HO, (4.4, 10.6), (6.1, 6.55), (-12.1, 9.1), "burnt-orange", "roofing", views=("plan",))
    if L >= 2:
        h.plate("coping-ground-east", HO, [(0, -5.5), (4, -5.5), (4, -5.38), (0.12, -5.38), (0.12, 2.38), (4, 2.38), (4, 2.5), (0, 2.5)], 3.75, 3.8, "brown-black", "steel")
        h.plate("coping-ground-west", HO, [(16, -5.5), (16, 2.5), (11, 2.5), (11, 2.38), (15.88, 2.38), (15.88, -5.38), (11, -5.38), (11, -5.5)], 3.75, 3.8, "brown-black", "steel")
        h.box("coping-upper-east", HO, (4, 4.12), (6.85, 6.9), (-12.5, 9.5), "brown-black", "steel")
        h.box("coping-upper-west", HO, (10.88, 11), (6.85, 6.9), (-12.5, 9.5), "brown-black", "steel")
        h.box("coping-upper-street", HO, (4.12, 10.88), (6.85, 6.9), (-12.5, -12.38), "brown-black", "steel")
        h.box("coping-upper-garden", HO, (4.12, 10.88), (6.85, 6.9), (9.38, 9.5), "brown-black", "steel")
        h.box("hatch-curb", HO, (4.4, 5.55), (6.55, 6.85), (-3.15, 0.91), "brown-black", "concrete")
    h.box("hatch-lid", HO, (4.3, 5.6), (6.85 if L >= 2 else 6.55, 6.9), (-3.2, 0.96), "teal-flat", "safety-glass", role="glazing")

    # ── rows of tiny windows in the bridge walls ──
    east, west = (4.0, -1, "x"), (11.0, 1, "x")
    if L >= 1:
        for i in range(12):
            z = -11.5 + 1.6 * i
            h.pane(f"tiny-east-{i + 1:02d}", HO, east, z, z + 0.4, 4.7, 5.1, framed=L == 3, frame=0.05)
            h.pane(f"tiny-west-{i + 1:02d}", HO, west, z, z + 0.4, 4.7, 5.1, framed=L == 3, frame=0.05)
    else:
        for i in range(6):
            z = -11.55 + 3.2 * i
            h.pane(f"tiny-east-{i + 1:02d}", HO, east, z, z + 0.5, 4.65, 5.15)
            h.pane(f"tiny-west-{i + 1:02d}", HO, west, z, z + 0.5, 4.65, 5.15)

    # ── panes pasted on the walls ──
    street_end, street, entrance, garden, east_end, west_end = (-12.5, -1, "z"), (-5.5, -1, "z"), (-8.5, -1, "z"), (2.5, 1, "z"), (0.0, -1, "x"), (16.0, 1, "x")
    h.pane("window-bedroom-2", HO, street_end, 4.6, 7.3, 3.4, 5.9, big=True)
    h.pane("window-bedroom-3", HO, street_end, 7.7, 10.4, 3.4, 5.9, big=True)
    h.pane("door-front", HO, entrance, 5.4, 6.4, 0.3, 2.4, sw="burnt-orange-flat", mat="frame", frame_mat="frame")
    h.pane("window-living-west", HO, west_end, -3.5, 0.5, 0.3, 2.7, big=True)
    h.pane("glazing-dining", HO, garden, 5.0, 7.5, 0.3, 2.7, big=True)
    h.pane("glazing-sliding", "sliding-door", garden, 7.44, 10.0, 0.3, 2.7, big=True, out=0.05 if L >= 1 else 0.09)
    if L >= 1:
        h.pane("window-clerestory", HO, street, 11.8, 15.0, 1.9, 2.6)
        h.pane("glazing-office", HO, garden, 0.9, 3.5, 0.3, 2.7, big=True)
        h.pane("glazing-living", HO, garden, 11.6, 15.2, 0.3, 2.7, big=True)
    if L >= 2:
        h.pane("window-bath", HO, street, 1.2, 2.8, 1.9, 2.6)
        h.pane("window-technical", HO, entrance, 8.4, 9.6, 1.9, 2.6)
        h.pane("window-office", HO, east_end, -0.9, 1.3, 1.2, 2.6)

    # ── loggia behind its glass railing ──
    t = 0.05 if L >= 1 else 0.08
    if L >= 2:
        h.box("loggia-deck", HO, (4.4, 10.6), (3.25, 3.3), (7.95, 9.4), "burnt-orange-flat", "larch", views=())
    h.box("loggia-glass-east", HO, (4.4, 6.48), (3.3, 6.1), (7.95 - t, 7.95), "teal", "glass", role="glazing")
    h.box("loggia-glass-west", HO, (8.52, 10.6), (3.3, 6.1), (7.95 - t, 7.95), "teal", "glass", role="glazing")
    h.box("loggia-door", "loggia-door", (6.42, 8.58), (3.3, 6.1), (7.89 - t, 7.89), "teal", "glass", role="glazing")
    h.box("loggia-railing", HO, (4.4, 10.6), (3.25, 4.4), (9.42 - thin, 9.42), "teal-flat", "safety-glass", role="detail")

    # ── roof terrace and balcony glass, the pipe as handrail ──
    h.box("balcony-glass-tip", HO, (4.4, 10.6), (6.85, 7.51), (9.3 - thin / 2, 9.3 + thin / 2), "teal-flat", "safety-glass", role="detail")
    if L >= 1:
        h.box("balcony-glass-east", HO, (4.2 - thin / 2, 4.2 + thin / 2), (6.85, 7.51), (3.7, 9.1), "teal-flat", "safety-glass", role="detail")
        h.box("balcony-glass-west", HO, (10.8 - thin / 2, 10.8 + thin / 2), (6.85, 7.51), (3.7, 9.1), "teal-flat", "safety-glass", role="detail")
        h.box("terrace-glass-east", HO, (4.2 - thin / 2, 4.2 + thin / 2), (6.85, 7.65), (-5.5, 2.7), "teal-flat", "safety-glass", role="detail")
        h.box("terrace-glass-west", HO, (10.8 - thin / 2, 10.8 + thin / 2), (6.85, 7.65), (-5.5, 2.7), "teal-flat", "safety-glass", role="detail")
    if L >= 2:
        h.box("terrace-glass-end", HO, (4.4, 10.6), (6.55, 7.65), (-5.5 - thin / 2, -5.5 + thin / 2), "teal-flat", "safety-glass", role="detail")
    r = (0.1, 0.08, 0.08, 0.08)[L]
    rise = [(4.2, 6.85, 2.8), (4.2, 7.2, 2.9), (4.2, 7.45, 3.15), (4.2, 7.58, 3.53)] if L >= 1 else [(4.2, 6.85, 2.8), (4.2, 7.38, 3.0), (4.2, 7.58, 3.53)]
    bend = [(4.2, 7.58, 8.4), (4.33, 7.58, 8.9), (4.6, 7.58, 9.17), (5.1, 7.58, 9.3)] if L >= 1 else [(4.2, 7.58, 8.5), (4.45, 7.58, 9.05), (5.0, 7.58, 9.3)]
    path = rise + bend + [(15.0 - x, y, z) for x, y, z in reversed(rise + bend)]
    h.pipe("pipe", HO, [(*p, r) for p in path], "mustard-flat", "steel-pure-orange")
    posts = {3: [(4.2, 5.1), (4.2, 6.7), (4.2, 8.3), (10.8, 5.1), (10.8, 6.7), (10.8, 8.3), (5.1, 9.3), (7.5, 9.3), (9.9, 9.3)], 2: [(4.2, 5.9), (10.8, 5.9), (5.1, 9.3), (9.9, 9.3)]}.get(L, [])
    for i, (x, z) in enumerate(posts):
        h.post(f"pipe-post-{i + 1:02d}", HO, x, z, [(6.85, 0.045), (7.54, 0.025)], "mustard-flat", "steel-pure-orange")

    # ── swing under the garden cantilever (frame of its bone: along the ropes, across the swing, lateral) ──
    rope = (0.08, 0.04, 0.03, 0.03)[L]
    seat = (0.1, 0.06, 0.05, 0.05)[L]
    h.box("swing-rope-near", "swing-seat", (0.0, 2.35 - seat), (-rope / 2, rope / 2), (-0.22 - rope / 2, -0.22 + rope / 2), dark, "rope", local=True)
    h.box("swing-rope-far", "swing-seat", (0.0, 2.35 - seat), (-rope / 2, rope / 2), (0.22 - rope / 2, 0.22 + rope / 2), dark, "rope", local=True)
    h.box("swing-seat", "swing-seat", (2.35 - seat, 2.35), (-0.11, 0.11), (-0.28, 0.28), "burnt-orange-flat", "larch", local=True)

    # ── heat pump ──
    if L >= 2:
        h.box("heat-pump-plinth", S, (3.0, 3.65), (0.0, 0.1), (-7.6, -6.3), "cream", "paving", role="detail", role3="ground")
    if L >= 1:
        h.box("heat-pump", HO, (3.1, 3.55), (0.1 if L >= 2 else 0.0, 1.0), (-7.5, -6.4), "teal-flat", "unit")

    # ── print marks ──
    if L >= 2:
        h.mark("elevation", "glint-bedroom-2", HO, [(5.2, 5.75), (5.9, 5.75), (4.75, 4.0), (4.75, 4.9)], "cream", "window-bedroom-2")
        h.mark("elevation", "glint-bedroom-3", HO, [(8.3, 5.75), (9.0, 5.75), (7.85, 4.0), (7.85, 4.9)], "cream", "window-bedroom-3")
        h.mark("front", "glint-living-west", HO, [(-2.7, 2.55), (-1.9, 2.55), (-3.35, 0.9), (-3.35, 1.8)], "cream", "window-living-west")

    en = {3: "full print", 2: "poster", 1: "stencil", 0: "pictogram"}[L]
    de = {3: "Volldruck", 2: "Plakat", 1: "Schablone", 0: "Piktogramm"}[L]
    proportions = {
        3: ("True sizes of the house within the 10 % envelope; the garden corners of the plot are cut round with 2.4 m, the armpits of the veranda T are rounded into boomerangs, the pipe is drawn 160 mm thick on nine tapered posts.", "Wahre Masse des Hauses innerhalb der 10-%-Hülle; die Gartenecken des Grundstücks sind mit 2,4 m rund geschnitten, die Achseln des Veranda-T zu Bumerangs gerundet, das Rohr ist 160 mm stark auf neun konischen Pfosten gezeichnet."),
        2: ("As 1:50; the pipe 160 mm thick on four tapered posts.", "Wie 1:50; das Rohr 160 mm stark auf vier konischen Pfosten."),
        1: ("As 1:100; rail glass and swing ropes drawn 40 mm thick, the swing seat 60 mm, so they print.", "Wie 1:100; Geländerglas und Schaukelseile 40 mm stark, der Schaukelsitz 60 mm, damit sie drucken."),
        0: ("As 1:200; rail glass, panes and swing ropes drawn 80 mm thick, the seat 100 mm, the pipe 200 mm; six tiny windows of 0.5 m per bridge wall stand for the twelve of 0.4 m.", "Wie 1:200; Geländerglas, Scheiben und Schaukelseile 80 mm stark, der Sitz 100 mm, das Rohr 200 mm; sechs winzige Fenster von 0,5 m je Wandscheibe stehen für die zwölf von 0,4 m."),
    }[L]
    simplified = {
        3: ("Walls are single cream plates with the panes pasted on in brown-black frames, wall, floor and roof layers are one plate each; the veranda is one ruled plate; the pool is a cream pad with the water pasted in.", "Wände sind einzelne cremefarbene Platten mit aufgeklebten Scheiben in braunschwarzen Rahmen, Wand-, Boden- und Dachschichten je eine Platte; die Veranda ist eine linierte Platte; das Becken ein cremefarbenes Feld mit eingeklebtem Wasser."),
        2: ("Against 1:50: the tiny windows lose their frames, four posts instead of nine, two water glints instead of three, the board ruling is gone.", "Gegenüber 1:50: die winzigen Fenster verlieren ihre Rahmen, vier statt neun Pfosten, zwei statt drei Wasserglanzlichter, das Dielenraster entfällt."),
        1: ("Against 1:100: frames merge into their panes, the entrance block is one mass, brown-black is replaced by solid teal (three inks), the entrance steps are a ramp.", "Gegenüber 1:100: Rahmen gehen in den Scheiben auf, der Eingangsblock ist eine Masse, Braunschwarz wird durch Petrol-Vollton ersetzt (drei Farben), die Eingangsstufen sind eine Rampe."),
        0: ("Against 1:200: the ground bar is one mass, street and sidewalk are one strip, the path runs to the door, every second tiny window is kept and enlarged.", "Gegenüber 1:200: der Erdgeschossriegel ist eine Masse, Strasse und Gehweg sind ein Streifen, der Weg läuft bis zur Tür, jedes zweite winzige Fenster bleibt und wird vergrössert."),
    }[L]
    omitted = {
        3: ("Interior walls, stairs and the column, joists of the veranda, the raft, the gravel under the veranda.", "Innenwände, Treppen und die Stütze, Balken der Veranda, die Bodenplatte, der Kies unter der Veranda."),
        2: ("As 1:50.", "Wie 1:50."),
        1: ("As 1:100, and the small windows (bath, technical room, office), the side steps of the veranda, the hatch curb, the pipe posts, copings, glints and the end glass of the terrace.", "Wie 1:100, dazu die kleinen Fenster (Bad, Technik, Büro), die seitlichen Verandastufen, der Lukenkranz, die Rohrpfosten, Abdeckungen, Glanzlichter und das Stirnglas der Terrasse."),
        0: ("As 1:200, and the soffits, the clerestory, the office and living glazing, the side glass of balcony and terrace, the heat pump, the veranda step.", "Wie 1:200, dazu die Untersichten, das Oberlicht, die Büro- und Wohnverglasung, das Seitenglas von Balkon und Terrasse, die Wärmepumpe, die Verandastufe."),
    }[L]
    d = decisions(
        (f"Retro {en}: two crossing cream bars, the upper one flying 7 m over the veranda and 4 m over the entrance as bridge walls with rows of tiny windows, glazed loggia with glass railing, the swing under the garden cantilever, the pool, and the one mustard pipe as the handrail of the roof balcony.", f"Retro-{de}: zwei gekreuzte cremefarbene Riegel, der obere fliegt 7 m über die Veranda und 4 m über den Eingang als Wandscheiben mit Reihen winziger Fenster, verglaste Loggia mit Glasbrüstung, die Schaukel unter der Gartenauskragung, das Becken und das eine senfgelbe Rohr als Handlauf des Dachbalkons."),
        proportions, simplified, omitted)
    h.write(d, d, NOTES if s == 50 else None)


if __name__ == "__main__":
    for s in [int(a) for a in sys.argv[1:]] or (50, 100, 200, 500):
        build(s)
