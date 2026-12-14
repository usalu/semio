"""⛰️ Slope cantilever house in retro: a cream box shooting 10 m out over a teal hill cut in paper steps, bridge walls with a row of tiny windows, glazed loggia, the swing over the entrance terrace, the infinity pool and the mustard pipe arching up from the slope."""
import sys

from retro_h_house import House, decisions

SLUG = "slope-cantilever-house"
NOTES = {"en": "Handcrafted retro rendition: a mid-century print of the house on the slope, every terrain cut, wall, pane, the swing and the pipe set by hand per scale on the rig of the house.", "de": "Handgefertigte Retro-Wiedergabe: ein Druck der Jahrhundertmitte des Hauses am Hang, jeder Geländeschnitt, jede Wand, Scheibe, die Schaukel und das Rohr je Massstab von Hand auf das Rig des Hauses gesetzt."}


def build(s):
    L = {50: 3, 100: 2, 200: 1, 500: 0}[s]
    h = House(SLUG, s)
    dark = "brown-black" if L >= 2 else "teal-flat"
    thin = (0.08, 0.04, 0.02, 0.02)[L]
    S, HO, C = "site", "house", "cantilever"
    cream = dict(sw="cream", role="detail")
    hill = dict(sw="teal", mat="lawn", role3="ground")

    # ── the hill, cut in pieces as the house is dug into it: 25 % falling ahead ──
    h.box("soil", S, (-12, 16), (-4.5, -3.9), (-8, 15), dark, "soil", role3="ground")
    h.side("hill-uphill", S, [(-12, -3.9), (-8, -3.9), (-8, 2.75), (-12, 3.75)], -8, 15, **hill)
    h.side("hill-west", S, [(-8, -3.9), (0, -3.9), (0, 0.75), (-8, 2.75)], -8, -3, views=("front", "plan"), **hill)
    h.side("hill-west-face", S, [(-8.3, -3.9), (0.3, -3.9), (0.3, 0), (0, 0), (0, 0.75), (-8, 2.75), (-8.3, 2.825)], -8, -3, views=("elevation",), d3=False, **hill)
    h.side("hill-east", S, [(-8, -3.9), (0, -3.9), (0, 0.75), (-8, 2.75)], 11, 15, **hill)
    h.box("hill-under", S, (-8, 0), (-3.9, -0.25), (-3, 11), dark, "soil", role3="ground", views=("plan",))
    h.box("terrace", S, (0, 6), (-3.9, 0.0), (-8, 15), **hill)
    h.side("hill-downhill", S, [(6, -3.9), (16, -3.9), (16, -3.25), (6, -0.75)], -8, 15, **hill)
    if L >= 1:
        h.box("garden-wall-west", S, (0, 0.25), (0.0, 0.9), (-8, -3), mat="concrete", role3="ground", **cream)
        h.box("garden-wall-east", S, (0, 0.25), (0.0, 0.9), (11, 15), mat="concrete", role3="ground", **cream)

    # ── paved terrace round the pool, path to the west ──
    if L >= 1:
        h.plate("paving", S, [(0, -3), (0, 11.3), (6, 11.3), (6, 10.75), (2.25, 10.75), (2.25, 3.55), (6, 3.55), (6, -3)], 0.0, 0.03, "cream", "paving", role="detail", role3="ground")
    if L >= 2:
        h.box("paving-path", S, (0.6, 2.1), (0.0, 0.03), (-8, -3), "cream", "paving", role="detail", role3="ground")

    # ── infinity pool on the terrace edge ──
    h.box("pool-shell", S, (2.25, 6.0), (0.0, 0.05), (3.55, 10.75), mat="concrete", **cream)
    h.box("pool-water", "pool-water", (2.5, 5.95), (0.05, 0.08), (3.8, 10.5), "teal-flat", "water", role="glazing", role3="ground")
    if L >= 2:
        for i, (x, z) in enumerate(((3.0, 5.0), (4.3, 7.4), (3.2, 9.2))[: L]):
            h.mark("plan", f"pool-wave-{i + 1}", "pool-water", [(x, z), (x + 0.22, z + 0.6), (x, z + 1.2), (x + 0.09, z + 0.6)], "cream", "pool-water")

    # ── the dug-in back: tall box walls and the bedroom bar ──
    h.box("wall-west", HO, (-8, 0), (-3.15, 6.65), (-3.0, -2.6), mat="concrete", **cream)
    h.box("wall-east", HO, (-8, 0), (-3.15, 6.65), (2.6, 3.0), mat="concrete", **cream)
    h.box("wall-north", HO, (-8, -7.6), (-3.15, 6.65), (-2.6, 2.6), mat="concrete", **cream)
    h.box("wall-south", HO, (-0.4, 0), (-0.25, 2.95), (-2.6, 2.6), mat="concrete", **cream)
    if L >= 1:
        h.box("wall-bar-north", HO, (-8, -7.6), (-0.25, 3.7), (3.0, 10.6), mat="concrete", **cream)
        h.box("wall-bar-south", HO, (-0.4, 0), (-0.25, 3.7), (3.0, 10.6), mat="concrete", **cream)
        h.box("wall-bar-end", HO, (-8, 0), (-0.25, 3.7), (10.6, 11.0), mat="concrete", **cream)
        h.box("roof-bar", HO, (-7.6, -0.4), (2.95, 3.4), (3.0, 10.6), "burnt-orange", "gravel", views=("plan",))
    else:
        h.box("bar", HO, (-8, 0), (-0.25, 3.7), (3.0, 11.0), mat="concrete", **cream)
        h.box("roof-bar", HO, (-7.6, -0.4), (3.7, 3.78), (3.4, 10.6), "burnt-orange", "gravel", views=("plan",))
    h.box("roof-box", HO, (-7.6, 0), (6.05, 6.5), (-2.6, 2.6), "burnt-orange", "gravel", views=("plan",))

    # ── the cantilever: floor, two bridge walls, roof, fascia ──
    h.box("floor-tip", C, (0, 10), (2.95, 3.35), (-2.6, 2.6), mat="concrete", **cream)
    h.box("wall-tip-west", C, (0, 10), (2.95, 6.65), (-3.0, -2.6), mat="concrete", **cream)
    h.box("wall-tip-east", C, (0, 10), (2.95, 6.65), (2.6, 3.0), mat="concrete", **cream)
    h.box("roof-tip", C, (0, 9.75), (6.05, 6.5), (-2.6, 2.6), "burnt-orange", "gravel", views=("plan",))
    h.box("fascia-tip", C, (9.75, 10), (6.05, 6.65), (-2.6, 2.6), mat="concrete", **cream)
    if L == 3:
        for id, bone, x, y, z in (("west", HO, (-8, 0), 6.65, (-3.0, -2.88)), ("east", HO, (-8, 0), 6.65, (2.88, 3.0)), ("north", HO, (-8, -7.88), 6.65, (-2.88, 2.88)), ("tip-west", C, (0, 10), 6.65, (-3.0, -2.88)), ("tip-east", C, (0, 10), 6.65, (2.88, 3.0)), ("tip", C, (9.88, 10), 6.65, (-2.88, 2.88)), ("bar-north", HO, (-8, -7.88), 3.7, (3.0, 11.0)), ("bar-south", HO, (-0.12, 0), 3.7, (3.0, 11.0)), ("bar-end", HO, (-7.88, -0.12), 3.7, (10.88, 11.0))):
            h.box(f"coping-{id}", bone, x, (y, y + 0.05), z, "brown-black", "aluminium")

    # ── row of fourteen tiny windows in each bridge wall ──
    west, east = (-3.0, -1, "z"), (3.0, 1, "z")
    if L >= 2:
        for i in range(14):
            x = -7.2 + 1.25 * i
            bone = HO if i < 6 else C
            h.pane(f"tiny-west-{i + 1:02d}", bone, west, x, x + 0.4, 4.75, 5.15, framed=L == 3, frame=0.05)
            h.pane(f"tiny-east-{i + 1:02d}", bone, east, x, x + 0.4, 4.75, 5.15, framed=L == 3, frame=0.05)
    else:
        count, step, size = (7, 2.5, 0.5) if L == 1 else (4, 5.0, 0.6)
        for i in range(count):
            x = -7.0 + step * i - size / 2
            bone = HO if x < -0.5 else C
            h.pane(f"tiny-west-{i + 1:02d}", bone, west, x, x + size, 4.95 - size / 2, 4.95 + size / 2)
            h.pane(f"tiny-east-{i + 1:02d}", bone, east, x, x + size, 4.95 - size / 2, 4.95 + size / 2)

    # ── panes pasted on the walls ──
    front, back = (0.0, 1, "x"), (-8.0, -1, "x")
    h.pane("glazing-master", HO, front, 6.9, 10.3, 0.15, 2.55, big=True)
    h.pane("glazing-bedroom", HO, front, 3.3, 6.1, 0.15, 2.55, big=True)
    h.pane("glazing-hall", HO, front, -2.2, -0.2, 0.15, 2.55, big=True)
    if L >= 1:
        h.pane("door-entrance", HO, front, 0.3, 1.3, 0.15, 2.25, sw="burnt-orange-flat", mat="oak", frame_mat="aluminium")
        h.pane("window-study", HO, back, -0.2, 1.4, 4.25, 5.55)

    # ── glass front behind the loggia: two fixed panes, two sliding panels, glass railing ──
    t = 0.05 if L >= 1 else 0.08
    h.box("glass-front-west", C, (7.59 - t, 7.59), (3.35, 6.05), (-2.6, -1.3), "teal", "glass", role="glazing")
    h.box("glass-front-east", C, (7.59 - t, 7.59), (3.35, 6.05), (1.3, 2.6), "teal", "glass", role="glazing")
    h.box("glass-panel-west", "glazing-panel-west", (7.52 - t, 7.52), (3.35, 6.05), (-1.29, -0.01), "teal", "glass", role="glazing")
    h.box("glass-panel-east", "glazing-panel-east", (7.52 - t, 7.52), (3.35, 6.05), (0.01, 1.29), "teal", "glass", role="glazing")
    h.box("loggia-railing", C, (9.9 - thin, 9.9), (3.35, 4.45), (-2.6, 2.6), "teal-flat", "glass", role="detail")

    # ── swing under the soffit over the entrance terrace ──
    rope = (0.08, 0.04, 0.03, 0.03)[L]
    seat = (0.1, 0.06, 0.05, 0.05)[L]
    h.box("swing-rope-a", "swing-seat", (4.0 - rope / 2, 4.0 + rope / 2), (0.5 + seat, 2.95), (1.42 - rope / 2, 1.42 + rope / 2), dark, "steel")
    h.box("swing-rope-b", "swing-seat", (4.0 - rope / 2, 4.0 + rope / 2), (0.5 + seat, 2.95), (0.98 - rope / 2, 0.98 + rope / 2), dark, "steel")
    h.box("swing-seat", "swing-seat", (3.89, 4.11), (0.5, 0.5 + seat), (0.92, 1.48), "burnt-orange-flat", "oak")

    # ── the pipe: an arc out of the slope up to the soffit under the tip ──
    r = (0.15, 0.14, 0.14, 0.14)[L]
    arcs = [(12.0, -2.4, -1.25), (11.2, -1.7, -0.75), (10.6, -0.9, -0.33), (10.15, -0.1, -0.03), (9.85, 0.75, 0.17), (9.62, 1.8, 0.33), (9.5, 2.95, 0.4)] if L >= 1 else [(12.0, -2.4, -1.25), (10.6, -0.9, -0.33), (9.85, 0.75, 0.17), (9.5, 2.95, 0.4)]
    h.pipe("pipe", "pipe", [(*p, r) for p in arcs], "mustard-flat", "red-steel")

    # ── print marks ──
    if L >= 2:
        h.mark("front", "glint-master", HO, [(7.5, 2.4), (8.2, 2.4), (7.05, 0.8), (7.05, 1.6)], "cream", "glazing-master")
        h.mark("front", "glint-front", C, [(1.9, 5.85), (2.4, 5.85), (1.45, 4.2), (1.45, 5.0)], "cream", "glass-front-east")

    en = {3: "full print", 2: "poster", 1: "stencil", 0: "pictogram"}[L]
    de = {3: "Volldruck", 2: "Plakat", 1: "Schablone", 0: "Piktogramm"}[L]
    proportions = {
        3: ("True sizes of the house and of the 25 % slope within the 10 % envelope; the hill is cut in straight paper steps on a dark base, the pipe is drawn with its true 273 mm.", "Wahre Masse des Hauses und des 25-%-Hangs innerhalb der 10-%-Hülle; der Hang ist in geraden Papierstufen auf dunklem Sockel geschnitten, das Rohr mit seinen wahren 273 mm gezeichnet."),
        2: ("As 1:50.", "Wie 1:50."),
        1: ("As 1:100; rail glass and swing ropes drawn 40 mm thick, the seat 60 mm, so they print; seven tiny windows of 0.5 m per bridge wall stand for the fourteen of 0.4 m.", "Wie 1:100; Geländerglas und Schaukelseile 40 mm stark, der Sitz 60 mm, damit sie drucken; sieben winzige Fenster von 0,5 m je Wandscheibe stehen für die vierzehn von 0,4 m."),
        0: ("As 1:200; rail glass, panes and swing ropes drawn 80 mm thick, the seat 100 mm, the pipe 300 mm; four tiny windows of 0.6 m per bridge wall stand for the fourteen of 0.4 m.", "Wie 1:200; Geländerglas, Scheiben und Schaukelseile 80 mm stark, der Sitz 100 mm, das Rohr 300 mm; vier winzige Fenster von 0,6 m je Wandscheibe stehen für die vierzehn von 0,4 m."),
    }[L]
    simplified = {
        3: ("Walls are single cream plates with the panes pasted on in brown-black frames; wall, floor and roof layers are one plate each; the terrain is five teal cuts on a dark base; the pool is a cream pad with the water pasted in, the terrace round it and the path are cream paving.", "Wände sind einzelne cremefarbene Platten mit aufgeklebten Scheiben in braunschwarzen Rahmen; Wand-, Boden- und Dachschichten je eine Platte; das Gelände besteht aus fünf petrolfarbenen Schnitten auf dunklem Sockel; das Becken ist ein cremefarbenes Feld mit eingeklebtem Wasser, die Terrasse darum und der Weg sind cremefarbener Belag."),
        2: ("Against 1:50: the tiny windows lose their frames, two water glints instead of three.", "Gegenüber 1:50: die winzigen Fenster verlieren ihre Rahmen, zwei statt drei Wasserglanzlichter."),
        1: ("Against 1:100: frames merge into their panes, brown-black is replaced by solid teal (three inks), copings, glints and the paved path are gone, every second tiny window is kept and enlarged.", "Gegenüber 1:100: Rahmen gehen in den Scheiben auf, Braunschwarz wird durch Petrol-Vollton ersetzt (drei Farben), Abdeckungen, Glanzlichter und der gepflasterte Weg entfallen, jedes zweite winzige Fenster bleibt und wird vergrössert."),
        0: ("Against 1:200: the bedroom bar is one mass, four enlarged tiny windows per wall are kept, the pipe has single-cut bends, the garden walls and the terrace paving are gone.", "Gegenüber 1:200: der Schlafriegel ist eine Masse, vier vergrösserte winzige Fenster je Wand bleiben, das Rohr hat einfach geschnittene Bögen, die Gartenmauern und der Terrassenbelag entfallen."),
    }[L]
    omitted = {
        3: ("Interior walls and stairs, the cellar fit-out, the pool floor.", "Innenwände und Treppen, der Kellerausbau, der Beckenboden."),
        2: ("As 1:50.", "Wie 1:50."),
        1: ("As 1:100.", "Wie 1:100."),
        0: ("As 1:200, and the entrance door and the study window.", "Wie 1:200, dazu die Eingangstür und das Studiofenster."),
    }[L]
    d = decisions(
        (f"Retro {en}: a low bar across the hill carries the cream box that shoots 10 m out over the slope between two bridge walls with a row of tiny windows, fully glazed behind a loggia with glass railing; the swing hangs over the entrance terrace, the infinity pool lies at its edge, and the one mustard pipe arcs up from the slope to the tip.", f"Retro-{de}: ein niedriger Riegel quer zum Hang trägt die cremefarbene Box, die zwischen zwei Wandscheiben mit einer Reihe winziger Fenster 10 m über den Hang schiesst, voll verglast hinter einer Loggia mit Glasbrüstung; die Schaukel hängt über der Eingangsterrasse, das Infinity-Becken liegt an ihrer Kante, und das eine senfgelbe Rohr steigt im Bogen vom Hang zur Spitze."),
        proportions, simplified, omitted)
    h.write(d, d, NOTES if s == 50 else None)


if __name__ == "__main__":
    for s in [int(a) for a in sys.argv[1:]] or (50, 100, 200, 500):
        build(s)
