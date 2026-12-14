"""🏀 Street house with rooftop court in retro: two cream storeys carry a burnt-orange top storey that flies 4 m over the forecourt between two bridge walls with rows of tiny windows; on the roof a teal half-court under seven mustard pipe arches."""
import sys

from retro_h_house import House, arc, decisions, soft

SLUG = "street-court-house"
NOTES = {"en": "Handcrafted retro rendition: a mid-century print of the street house, every wall, pane, arch and court line set by hand per scale on the rig of the house.", "de": "Handgefertigte Retro-Wiedergabe: ein Druck der Jahrhundertmitte des Strassenhauses, jede Wand, Scheibe, jeder Bogen und jede Spielfeldlinie je Massstab von Hand auf das Rig des Hauses gesetzt."}


def build(s):
    L = {50: 3, 100: 2, 200: 1, 500: 0}[s]
    h = House(SLUG, s)
    dark = "brown-black" if L >= 2 else "teal-flat"
    thin = (0.08, 0.04, 0.02, 0.02)[L]
    S, HO, C, F = "site", "house", "cantilever", "court-fence"
    cream = dict(sw="cream", role="detail")
    top = dict(sw="burnt-orange", mat="cladding")

    # ── plot: garden end cut round, street end straight; the garden lies 0.3 m lower ──
    n = (2, 3, 4, 5)[L]
    plot = arc(-19.8, 6.3, 2.2, 2.2, 90, 180, n=n) + arc(-19.8, -6.3, 2.2, 2.2, 180, 270, n=n) + [(18, -8.5), (18, 8.5)]
    h.plate("soil", S, plot, -2.0, -0.4, dark, "soil", role3="ground")
    h.plate("garden", S, plot[: 2 * n + 2] + [(-13, -8.5), (-13, 8.5)], -0.4, -0.3, "teal", "lawn", role3="ground")
    h.box("forecourt", S, (-13, 18), (-0.4, 0.0), (-8.5, 8.5), "cream", "paving", role="detail", role3="ground")
    h.box("lawn-west", S, (-13, 10), (0.0, 0.03), (4.5, 8.5), "teal", "lawn", role3="ground")
    h.box("lawn-east", S, (-13, 10), (0.0, 0.03), (-8.5, -6.3), "teal", "lawn", role3="ground")
    h.box("street", S, (14, 18), (0.0, 0.03), (-8.5, 8.5), dark, "asphalt", role="body" if L >= 2 else "detail", role3="ground")

    # ── veranda on the garden front ──
    deck = soft(-13, -9.2, -4.5, 4.5, 0.7, n=(1, 2, 3, 4)[L])
    h.plate("veranda", HO, [(x, z) for x, z in deck if x < -10.05] + [(-10, -4.5), (-10, 4.5)], 0.0, 0.15, "burnt-orange", "larch", **({"hatch": "rule"} if L == 3 else {}))
    if L >= 2:
        h.box("veranda-step-upper", HO, (-13.3, -13.0), (-0.3, 0.0), (-3.8, 3.8), "burnt-orange-flat", "larch")
        h.box("veranda-step-lower", HO, (-13.6, -13.3), (-0.3, -0.15), (-3.8, 3.8), "burnt-orange-flat", "larch")
    elif L == 1:
        h.side("veranda-steps", HO, [(-13.6, -0.3), (-13.0, -0.3), (-13.0, 0.0)], -3.8, 3.8, "burnt-orange-flat", "larch")

    # ── two light storeys ──
    if L >= 1:
        h.box("wall-lower-east", HO, (-10, 10), (0.0, 5.95), (-4.5, -4.1), mat="cladding", **cream)
        h.box("wall-lower-west", HO, (-10, 10), (0.0, 5.95), (4.1, 4.5), mat="cladding", **cream)
        h.box("wall-lower-south", HO, (-10, -9.6), (0.0, 5.95), (-4.1, 4.1), mat="cladding", **cream)
        h.box("wall-lower-north", HO, (9.6, 10), (0.0, 5.95), (-4.1, 4.1), mat="cladding", **cream)
    else:
        h.box("lower-storeys", HO, (-10, 10), (0.0, 5.95), (-4.5, 4.5), mat="cladding", **cream)

    # ── roof terrace behind the top storey ──
    h.box("terrace-deck", HO, (-9.6, -6.0), (5.95, 6.4), (-4.1, 4.1), "teal-flat", "court-surface", views=("plan",))
    h.plate("terrace-parapet", HO, [(-6, -4.5), (-10, -4.5), (-10, 4.5), (-6, 4.5), (-6, 4.1), (-9.6, 4.1), (-9.6, -4.1), (-6, -4.1)], 5.95, 6.55, mat="cladding", **cream)
    h.box("terrace-rail-south", HO, (-9.8 - thin / 2, -9.8 + thin / 2), (6.55, 7.45), (-4.3, 4.3), "teal-flat", "glass", role="detail")
    h.box("terrace-rail-east", HO, (-9.8, -6.0), (6.55, 7.45), (-4.3 - thin / 2, -4.3 + thin / 2), "teal-flat", "glass", role="detail")
    h.box("terrace-rail-west", HO, (-9.8, -6.0), (6.55, 7.45), (4.3 - thin / 2, 4.3 + thin / 2), "teal-flat", "glass", role="detail")

    # ── the dark top storey, shifted 4 m to the street: bridge walls, open loggia front ──
    h.box("wall-top-east", HO, (-6, 10), (5.95, 9.8), (-4.5, -4.1), sw="burnt-orange-flat", mat="cladding")
    h.box("wall-top-west", HO, (-6, 10), (5.95, 9.8), (4.1, 4.5), sw="burnt-orange-flat", mat="cladding")
    h.box("wall-top-south", HO, (-6, -5.6), (5.95, 9.8), (-4.1, 4.1), sw="burnt-orange-flat", mat="cladding")
    h.box("wall-tip-east", C, (10, 14), (5.75, 9.8), (-4.5, -4.1), **top)
    h.box("wall-tip-west", C, (10, 14), (5.75, 9.8), (4.1, 4.5), **top)
    h.box("fascia-tip-bottom", C, (13.6, 14), (5.75, 6.35), (-4.1, 4.1), **top)
    h.box("fascia-tip-top", C, (13.6, 14), (9.05, 9.8), (-4.1, 4.1), **top)
    h.box("floor-tip", C, (10, 13.6), (5.75, 6.35), (-4.1, 4.1), dark, "concrete", views=())
    h.box("court", HO, (-5.6, 10), (9.05, 9.5), (-4.1, 4.1), "teal", "court-surface", views=("plan",))
    h.box("court-tip", C, (10, 13.6), (9.05, 9.5), (-4.1, 4.1), "teal", "court-surface", views=("plan",))
    if L == 3:
        for id, bone, x, y, z in (("top-east", HO, (-6, 10), 9.8, (-4.5, -4.38)), ("top-west", HO, (-6, 10), 9.8, (4.38, 4.5)), ("top-south", HO, (-6, -5.88), 9.8, (-4.38, 4.38)), ("tip-east", C, (10, 14), 9.8, (-4.5, -4.38)), ("tip-west", C, (10, 14), 9.8, (4.38, 4.5)), ("tip", C, (13.88, 14), 9.8, (-4.38, 4.38)), ("terrace-south", HO, (-10, -9.88), 6.55, (-4.5, 4.5))):
            h.box(f"coping-{id}", bone, x, (y, y + 0.05), z, "brown-black", "aluminium")
        h.box("hatch-upstand", HO, (-4.62, -1.04), (9.5, 9.8), (1.88, 4.1), "brown-black", "concrete")
    h.box("hatch-glass", HO, (-4.62, -1.04), (9.8 if L >= 2 else 9.5, 9.86), (1.88, 4.1), "teal-flat", "glass", role="glazing", views=("plan",))
    if L >= 1:
        h.box("heat-pump", HO, (-3.3, -2.2), (9.5, 10.45), (-3.6, -3.1), mat="casing", **cream)

    # ── rows of tiny windows in the bridge walls ──
    east, west = (-4.5, -1, "z"), (4.5, 1, "z")
    rows = (((-3.9, -1.7, 0.5, 2.7, 4.9, 7.1, 9.3), (10.3, 11.1, 12.2, 13.0), (0.5, 2.7, 4.9, 7.1, 9.3)) if L >= 1 else ((-3.95, 0.45, 4.85, 9.25), (10.6, 12.6), (0.45, 3.4, 6.3, 9.25)))
    w, y0, y1 = (0.4, 7.15, 7.55) if L >= 1 else (0.5, 7.1, 7.6)
    for i, x in enumerate(rows[0]):
        h.pane(f"tiny-east-{i + 1}", HO, east, x, x + w, y0, y1, framed=L == 3, frame=0.05)
    for i, x in enumerate(rows[1]):
        h.pane(f"tiny-tip-east-{i + 1}", C, east, x, x + w, y0, y1, framed=L == 3, frame=0.05)
        h.pane(f"tiny-tip-west-{i + 1}", C, west, x, x + w, y0, y1, framed=L == 3, frame=0.05)
    for i, x in enumerate(rows[2]):
        h.pane(f"tiny-west-{i + 1}", HO, west, x, x + w, y0, y1, framed=L == 3, frame=0.05)

    # ── panes pasted on the walls ──
    south, north, top_south = (-10.0, -1, "x"), (10.0, 1, "x"), (-6.0, -1, "x")
    h.pane("glazing-living", HO, east, -7.5, -5.55, 0.15, 2.45, big=True)
    h.pane("glazing-sliding", "sliding-door", east, -5.65, -3.7, 0.15, 2.45, big=True, out=0.05 if L >= 1 else 0.09)
    h.pane("glazing-garden", HO, south, -3.7, 3.7, 0.15, 2.6, big=True)
    h.pane("glazing-studio", HO, top_south, -3.6, 1.5, 6.4, 8.75, big=True)
    h.pane("door-front", HO, north, 1.5, 2.6, 0.15, 2.4, sw="burnt-orange-flat", mat="door", frame_mat="door")
    for id, x0, x1, v0, v1, least in (("east-kitchen", 1.2, 3.6, 1.05, 2.35, 1), ("east-bed-1", -8.6, -6.2, 4.15, 5.65, 0), ("east-bath", -3.6, -2.4, 4.75, 5.65, 2), ("east-bed-2", -0.4, 2.0, 4.15, 5.65, 0), ("east-bed-3", 3.8, 5.2, 4.15, 5.65, 1), ("east-bed-4", 7.0, 8.6, 4.15, 5.65, 0)):
        if L >= least:
            h.pane(f"window-{id}", HO, east, x0, x1, v0, v1)
    for id, x0, x1, v0, v1, least in (("west-dining", -8.8, -6.6, 0.65, 2.45, 1), ("west-stair", -3.75, -2.65, 1.2, 5.2, 0), ("west-kitchen", 1.0, 2.6, 1.05, 2.35, 2), ("west-hall", 6.8, 8.6, 1.05, 2.35, 2), ("west-bed", -8.8, -6.8, 4.15, 5.65, 1), ("west-guest", 1.0, 3.4, 4.15, 5.65, 1), ("west-laundry", 7.2, 8.4, 4.75, 5.65, 2), ("west-top-stair", -3.75, -2.65, 7.15, 8.65, 1)):
        if L >= least:
            h.pane(f"window-{id}", HO, west, x0, x1, v0, v1)
    for id, face, z0, z1, v0, v1, least in (("south-bed-east", south, -3.4, -1.0, 4.15, 5.65, 1), ("south-bed-west", south, 1.0, 3.4, 4.15, 5.65, 1), ("north-hall", north, -3.6, -0.6, 1.95, 2.5, 1), ("north-guest", north, -3.5, -0.5, 4.15, 5.35, 0), ("north-bath", north, 1.6, 3.2, 4.75, 5.35, 2)):
        if L >= least:
            h.pane(f"window-{id}", HO, face, z0, z1, v0, v1)

    # ── loggia: glass front and glass railing ──
    t = 0.05 if L >= 1 else 0.08
    h.box("loggia-glass", C, (11.99 - t, 11.99), (6.35, 9.05), (-4.1, 4.1), "teal", "glass", role="glazing")
    h.box("loggia-railing", C, (13.82 - thin, 13.82), (6.35, 7.4), (-4.1, 4.1), "teal-flat", "glass", role="detail")
    if L >= 2:
        h.box("loggia-deck", C, (11.99, 13.6), (6.35, 6.38), (-4.1, 4.1), "burnt-orange-flat", "larch", views=())

    # ── the court fence: seven mustard arches, purlins, hoop ──
    r = (0.1, 0.08, 0.08, 0.08)[L]
    half = [(-4.3, 9.8), (-4.05, 10.7), (-3.3, 11.95), (-2.0, 12.95)] if L >= 1 else [(-4.3, 9.8), (-3.3, 11.95)]
    arch = half + [(0.0, 13.44)] + [(-z, y) for z, y in reversed(half)]
    for i, x in enumerate((-0.75, 1.67, 4.08, 6.5, 8.92, 11.33, 13.75) if L >= 1 else (-0.75, 4.08, 8.92, 13.75)):
        h.pipe(f"court-pipe-{i + 1}", F, [(x, y, z, r) for z, y in arch], "mustard-flat", "pipe-steel")
    if L >= 2:
        h.box("court-purlin-ridge", F, (-0.75, 13.75), (13.4, 13.48), (-0.04, 0.04), "mustard-flat", "pipe-steel")
    if L == 3:
        h.box("court-purlin-east", F, (-0.75, 13.75), (12.2, 12.28), (-3.04, -2.96), "mustard-flat", "pipe-steel")
        h.box("court-purlin-west", F, (-0.75, 13.75), (12.2, 12.28), (2.96, 3.04), "mustard-flat", "pipe-steel")
    if L >= 2:
        h.post("hoop-post", HO, -0.44, 0.0, [(9.5, 0.09), (12.5, 0.05)], "brown-black", "pipe-steel")
        h.box("hoop-backboard", HO, (0.3, 0.36), (12.25, 13.15), (-0.6, 0.6), mat="glass", **cream)
        h.box("hoop-arm", HO, (-0.44, 0.3), (12.43, 12.55), (-0.05, 0.05), "brown-black", "pipe-steel")
    if L == 3:
        h.bead("hoop-ring", HO, (0.6, 12.54, 0.0), (0.24, 0.03, 0.24), "burnt-orange-flat", "pipe-steel")

    # ── print marks: court lines, glints ──
    if L >= 1:
        h.mark("plan", "court-key", HO, [(0.3, -1.8), (6.1, -1.8), (6.1, 1.8), (0.3, 1.8)], "cream", ("court", "court-tip"))
    if L >= 2:
        ring = lambda r0, r1, k: [(0.3 + r1 * c, r1 * q) for c, q in arc(0, 0, 1, 1, -80, 80, n=k)] + [(0.3 + r0 * c, r0 * q) for c, q in reversed(arc(0, 0, 1, 1, -80, 80, n=k))]
        h.mark("plan", "court-arc", HO, [(x, z) for x, z in ring(6.6, 6.75, 14 if L == 3 else 10) if abs(z) <= 4.05], "cream", ("court", "court-tip"))
        h.mark("plan", "court-circle", HO, [(6.1 + 1.8 * c, 1.8 * q) for c, q in arc(0, 0, 1, 1, -90, 90, n=12 if L == 3 else 8)], "cream", ("court", "court-tip"))
        h.mark("elevation", "glint-living", HO, [(-6.9, 2.3), (-6.35, 2.3), (-7.35, 0.75), (-7.35, 1.6)], "cream", "glazing-living")
        h.mark("front", "glint-loggia", C, [(2.7, 8.85), (1.7, 8.85), (3.95, 6.9), (3.95, 7.9)], "cream", "loggia-glass")

    en = {3: "full print", 2: "poster", 1: "stencil", 0: "pictogram"}[L]
    de = {3: "Volldruck", 2: "Plakat", 1: "Schablone", 0: "Piktogramm"}[L]
    proportions = {
        3: ("True sizes of the house within the 10 % envelope; the garden end of the plot is cut round with 2.2 m, the veranda has rounded corners, the arches are drawn 160 mm thick.", "Wahre Masse des Hauses innerhalb der 10-%-Hülle; das Gartenende des Grundstücks ist mit 2,2 m rund geschnitten, die Veranda hat runde Ecken, die Bögen sind 160 mm stark gezeichnet."),
        2: ("As 1:50.", "Wie 1:50."),
        1: ("As 1:100; rail glass drawn 40 mm thick so it prints.", "Wie 1:100; Geländerglas 40 mm stark gezeichnet, damit es druckt."),
        0: ("As 1:200; rail glass and panes drawn 80 mm thick, four arches of 200 mm stand for the seven, tiny windows of 0.5 m for every second of 0.4 m.", "Wie 1:200; Geländerglas und Scheiben 80 mm stark, vier Bögen von 200 mm stehen für die sieben, winzige Fenster von 0,5 m für jedes zweite von 0,4 m."),
    }[L]
    simplified = {
        3: ("Walls are single plates (cream below, burnt orange on top) with the panes pasted on in brown-black frames; the court is one teal plate with cream lines printed on; the terrain is a cream forecourt block with lawns and street pasted on.", "Wände sind einzelne Platten (unten creme, oben gebranntorange) mit aufgeklebten Scheiben in braunschwarzen Rahmen; das Spielfeld ist eine petrolfarbene Platte mit aufgedruckten cremefarbenen Linien; das Gelände ein cremefarbener Vorplatzblock mit aufgeklebten Rasen und Strasse."),
        2: ("Against 1:50: the tiny windows lose their frames, one purlin instead of three, the hoop loses its ring, the board ruling is gone.", "Gegenüber 1:50: die winzigen Fenster verlieren ihre Rahmen, eine statt drei Pfetten, der Korb verliert den Ring, das Dielenraster entfällt."),
        1: ("Against 1:100: frames merge into their panes, brown-black is replaced by solid teal (three inks), the veranda steps are a ramp, only the key of the court is printed.", "Gegenüber 1:100: Rahmen gehen in den Scheiben auf, Braunschwarz wird durch Petrol-Vollton ersetzt (drei Farben), die Verandastufen sind eine Rampe, vom Spielfeld ist nur die Zone gedruckt."),
        0: ("Against 1:200: the two light storeys are one mass, every second arch and tiny window is kept and enlarged.", "Gegenüber 1:200: die zwei hellen Geschosse sind eine Masse, jeder zweite Bogen und jedes zweite winzige Fenster bleibt und wird vergrössert."),
    }[L]
    omitted = {
        3: ("Interior walls, stairs and furniture, the safety net and its lines, the foot plates of the arches, joists of the veranda.", "Innenwände, Treppen und Möbel, das Fangnetz und seine Linien, die Fussplatten der Bögen, Balken der Veranda."),
        2: ("As 1:50.", "Wie 1:50."),
        1: ("As 1:100, and the smallest windows, the hoop, the purlin, copings, the hatch upstand, glints, the three-point arc and the circle.", "Wie 1:100, dazu die kleinsten Fenster, der Korb, die Pfette, Abdeckungen, der Lukenkranz, Glanzlichter, die Dreipunktelinie und der Kreis."),
        0: ("As 1:200, and the veranda steps, the heat pump, most small windows, the court lines.", "Wie 1:200, dazu die Verandastufen, die Wärmepumpe, die meisten kleinen Fenster, die Spielfeldlinien."),
    }[L]
    d = decisions(
        (f"Retro {en}: two cream storeys carry the burnt-orange top storey that is shifted 4 m to the street and flies over the forecourt between two bridge walls with rows of tiny windows, glazed loggia with glass railing, and on the roof the teal half-court under the mustard pipe arches.", f"Retro-{de}: zwei cremefarbene Geschosse tragen das gebranntorange Dachgeschoss, das 4 m zur Strasse verschoben zwischen zwei Wandscheiben mit Reihen winziger Fenster über den Vorplatz fliegt, verglaste Loggia mit Glasbrüstung und auf dem Dach das petrolfarbene Halbfeld unter den senfgelben Rohrbögen."),
        proportions, simplified, omitted)
    h.write(d, d, NOTES if s == 50 else None)


if __name__ == "__main__":
    for s in [int(a) for a in sys.argv[1:]] or (50, 100, 200, 500):
        build(s)
