"""🏸 Hillside house with badminton roof in retro: four cream boxes stepping into a teal hill of 40 %, each reaching further over the valley as a bridge wall with a row of tiny windows, glazed loggias behind glass railings, a burnt-orange court with cream lines on the roof under seven lopsided mustard pipe arches."""
import sys

from retro_h_house import House, decisions

SLUG = "hillside-badminton-house"
NOTES = {"en": "Handcrafted retro rendition: a mid-century print of the house on the steep hill, every terrain cut, wall, pane, court line and arch set by hand per scale on the rig of the house.", "de": "Handgefertigte Retro-Wiedergabe: ein Druck der Jahrhundertmitte des Hauses am Steilhang, jeder Geländeschnitt, jede Wand, Scheibe, Spielfeldlinie und jeder Bogen je Massstab von Hand auf das Rig des Hauses gesetzt."}


def build(s):
    L = {50: 3, 100: 2, 200: 1, 500: 0}[s]
    h = House(SLUG, s)
    h.frame_mat = "frame"
    dark = "brown-black" if L >= 2 else "teal-flat"
    thin = (0.08, 0.04, 0.02, 0.02)[L]
    S, HO = "site", "house"
    cream = dict(sw="cream", role="detail")
    wall = dict(mat="concrete", **cream)
    hill = dict(sw="teal", mat="lawn", role3="ground")

    # ── the hill of 40 %, cut in paper strips round the forecourt and the house ──
    h.box("soil", S, (-11, 11), (-2.0, -0.2), (-18.5, 18.5), dark, "soil", role3="ground")
    slope = [(-14.5, -0.2), (18.5, -0.2), (18.5, 10.8), (-8.5, 0.0), (-14.5, 0.0)]
    h.cross("hill-west", S, slope, -11, -6.5, **hill)
    h.cross("hill-east", S, slope, 6.5, 11, **hill)
    flank = [(0.5, -0.2), (18.5, -0.2), (18.5, 10.8), (0.5, 3.6)]
    h.cross("hill-flank-west", S, flank, -6.5, -4.5, **hill)
    h.cross("hill-flank-east", S, flank, 4.5, 6.5, **hill)
    h.cross("hill-core", S, [(7.5, -0.2), (18.5, -0.2), (18.5, 10.8), (12.0, 8.2), (12.0, 5.7), (9.0, 5.7), (9.0, 2.7), (7.5, 2.7)], -4.5, 4.5, **hill)
    h.box("street", S, (-11, 11), (-0.2, 0.02), (-18.5, -14.5), dark, "asphalt", role="body" if L >= 2 else "detail", role3="ground")
    h.box("forecourt", S, (-6.5, 6.5), (-0.2, 0.02), (-14.5, 0.5), "cream", "paving", role="detail", role3="ground")
    h.cross("garden-stair", S, [(-8.5, 0.0), (13.55, 8.82), (13.55, 9.02), (-8.5, 0.2)], 7.0, 8.2, "cream", "paving", role="detail", role3="ground")
    cut = [(-8.5, -0.2), (0.5, -0.2), (0.5, 3.8), (-8.5, 0.2)]
    h.cross("retaining-wall-west", HO, cut, -6.5, -6.1, **wall)
    h.cross("retaining-wall-east", HO, cut, 6.1, 6.5, **wall)
    if L >= 1:
        h.box("retaining-wall-front-west", HO, (-6.1, -4.5), (-0.2, 3.8), (0.1, 0.5), **wall)
        h.box("retaining-wall-front-east", HO, (4.5, 6.1), (-0.2, 3.8), (0.1, 0.5), **wall)

    # ── cellar with the garage door at street level ──
    h.box("cellar-wall-east", HO, (4.1, 4.5), (-0.35, 2.7), (0.5, 7.5), **wall)
    h.box("cellar-wall-west", HO, (-4.5, -4.1), (-0.35, 2.7), (0.5, 7.5), **wall)
    h.box("garage-door", HO, (-4.1, 4.1), (0.02, 2.7), (0.7, 0.9), "burnt-orange", "frame", **({"hatch": "rule"} if L == 3 else {}))

    # ── three boxes, each reaching further over the valley: slab, two bridge walls, back wall, glass front, glass railing ──
    east, west = (4.5, 1, "x"), (-4.5, -1, "x")
    upper_east, upper_west = (-1.75, -0.25, 1.25, 2.75, 7.25, 8.75), (-1.95, -0.45, 1.05, 2.55, 4.05, 7.05, 8.55)
    top_east, top_west = tuple(-7.75 + 1.5 * i for i in range(13)), (-7.95, -6.45, -4.95, -3.45, -1.95, -0.45, 2.55, 4.05, 5.55, 8.55, 10.05)
    lights = {
        "ground": ((1.25,), (1.05,)),
        "upper": ((upper_east, upper_west) if L >= 1 else ((-1.75, 1.25, 7.25, 8.75), (-1.95, 1.05, 4.05, 8.55))),
        "top": ((top_east, top_west) if L >= 2 else (top_east[::2], (-7.95, -4.95, -1.95, 2.55, 5.55, 8.55)) if L == 1 else (top_east[::3], (-7.95, -3.45, 2.55, 8.55))),
    }
    storeys = (("ground", 2.7, -2.5, 9.0, -0.3), ("upper", 5.7, -5.5, 12.0, -3.3), ("top", 8.7, -11.5, 12.0, -9.3))
    for id, y, z0, z1, zg in storeys:
        h.box(f"{id}-slab", HO, (-4.5, 4.5), (y, y + 0.4), (z0, z1), **wall)
        h.box(f"{id}-wall-east", HO, (4.1, 4.5), (y + 0.4, y + 3.0), (z0, z1), **wall)
        h.box(f"{id}-wall-west", HO, (-4.5, -4.1), (y + 0.4, y + 3.0), (z0, z1), **wall)
        if id == "top" or L >= 1:
            h.box(f"{id}-wall-north", HO, (-4.1, 4.1), (y + 0.4, y + 3.0), (z1 - 0.4, z1), **wall)
        front = (zg, -1, "z")
        if id == "top":
            h.pane("top-front-1", HO, front, -4.1, -2.05, y + 0.4, y + 3.0, big=True)
            h.pane("top-front-slide", "slide-top", front, -2.11, 0.0, y + 0.4, y + 3.0, big=True, out=0.05 if L >= 1 else 0.09)
            h.pane("top-front-3", HO, front, 0.0, 4.1, y + 0.4, y + 3.0, big=True)
        elif L >= 2:
            for i in range(4):
                h.pane(f"{id}-front-{i + 1}", HO, front, -4.1 + 2.05 * i, -2.05 + 2.05 * i, y + 0.4, y + 3.0, big=True)
        else:
            h.pane(f"{id}-front", HO, front, -4.1, 4.1, y + 0.4, y + 3.0, big=True)
        h.box(f"{id}-loggia-railing", HO, (-4.1, 4.1), (y + 0.4, y + 1.5), (z0, z0 + thin), "teal-flat", "glass", role="detail")
        size = (0.7, 0.55, 0.5, 0.5)[L]
        for side, face, row in (("east", east, lights[id][0]), ("west", west, lights[id][1])):
            for i, z in enumerate(row):
                h.pane(f"{id}-tiny-{side}-{i + 1:02d}", HO, face, z - size / 2, z + size / 2, y + 2.15 - size / 2, y + 2.15 + size / 2, framed=L == 3, frame=0.05)

    # ── roof: slab with parapet, the court printed on it ──
    h.box("roof-slab", HO, (-4.5, 4.5), (11.7, 12.15), (-11.5, 12.0), **wall)
    if L >= 1:
        h.box("parapet-west", HO, (-4.5, -4.2), (12.15, 12.45), (-11.5, 12.0), **wall)
        h.box("parapet-east", HO, (4.2, 4.5), (12.15, 12.45), (-11.5, 12.0), **wall)
        h.box("parapet-south", HO, (-4.2, 4.2), (12.15, 12.45), (-11.5, -11.2), **wall)
        h.box("parapet-north-west", HO, (-4.2, 0.56), (12.15, 12.45), (11.7, 12.0), **wall)
        h.box("parapet-north-east", HO, (1.66, 4.2), (12.15, 12.45), (11.7, 12.0), **wall)
    h.box("court", HO, (-4.2, 4.2) if L >= 1 else (-4.5, 4.5), (12.15, 12.2), (-11.2, 11.7) if L >= 1 else (-11.5, 12.0), "burnt-orange", "sports-floor", views=("plan",))
    w = (0.25, 0.15, 0.08, 0.06)[L]
    x0, x1, z0, z1, zn = -3.05, 3.05, -9.0, 4.4, -2.3
    h.mark("plan", "court-line-edge", HO, [(x0, z0), (x1, z0), (x1, z1), (x0, z1), (x0, z0 + w), (x0 + w, z0 + w), (x0 + w, z1 - w), (x1 - w, z1 - w), (x1 - w, z0 + w), (x0, z0 + w)], "cream", "court")
    if L >= 2:
        for id, z in (("south", zn - 1.98), ("north", zn + 1.98)):
            h.mark("plan", f"court-line-service-{id}", HO, [(x0, z - w / 2), (x1, z - w / 2), (x1, z + w / 2), (x0, z + w / 2)], "cream", "court")
    if L == 3:
        h.mark("plan", "court-line-centre-south", HO, [(-w / 2, z0), (w / 2, z0), (w / 2, zn - 1.98), (-w / 2, zn - 1.98)], "cream", "court")
        h.mark("plan", "court-line-centre-north", HO, [(-w / 2, zn + 1.98), (w / 2, zn + 1.98), (w / 2, z1), (-w / 2, z1)], "cream", "court")
    n = (0.08, 0.04, 0.03, 0.03)[L]
    h.box("badminton-net", HO, (x0, x1), (12.95 if L >= 1 else 12.15, 13.7), (zn - n / 2, zn + n / 2), "cream", "net", role="detail")
    if L >= 1:
        for id, x in (("west", x0 - 0.1), ("east", x1 + 0.1)):
            h.post(f"badminton-post-{id}", HO, x, zn, [(12.15, 0.05), (13.7, 0.03)], dark, "steel")

    # ── seven lopsided pipe arches over the court ──
    r = (0.1, 0.08, 0.07, 0.07)[L]
    arch = [(4.35, 12.45), (4.24, 14.0), (3.9, 15.45), (3.37, 16.69), (2.67, 17.65), (1.87, 18.25), (1.0, 18.45), (-0.38, 18.25), (-1.67, 17.65), (-2.78, 16.69), (-3.63, 15.45), (-4.17, 14.0), (-4.35, 12.45)]
    arch = arch if L >= 2 else arch[::2]
    if L == 0:
        arch = [(arch[0][0], 12.15)] + arch[1:-1] + [(arch[-1][0], 12.15)]
    for i in (range(7) if L >= 1 else (0, 2, 4, 6)):
        z = -11.0 + 2.9 * i
        h.pipe(f"court-arch-{i + 1}", HO, [(x, y, z, r) for x, y in arch], "mustard-flat", "emerald-steel")

    # ── uphill garden exit: larch veranda, sliding door, steel stair to the court ──
    h.box("veranda-deck", HO, (-4.5, 2.0), (8.84, 9.04), (12.0, 14.1), "burnt-orange", "larch", **({"hatch": "rule"} if L == 3 else {}))
    if L >= 2:
        for i, x in enumerate((-4.3, 1.8)):
            h.post(f"veranda-post-{i + 1}", HO, x, 13.9, [(8.2, 0.05), (8.84, 0.08)], "burnt-orange-flat", "larch")
    stair = [(-4.2, 9.04), (0.56, 12.15), (1.66, 12.15), (1.66, 11.9), (0.56, 11.9), (-3.8, 9.04)]
    h.side("court-stair", HO, stair, 12.0, 13.0, dark, "steel")
    garden = (12.0, 1, "z")
    if L >= 1:
        h.pane("garden-door-fixed", HO, garden, 0.95, 1.95, 9.1, 11.3)
    h.pane("garden-door-slide", "slide-garden", garden, 0.0, 1.0, 9.1, 11.3, out=0.05 if L >= 1 else 0.09)

    # ── print marks ──
    if L >= 2:
        h.mark("elevation", "glint-top", HO, [(0.5, 11.5), (1.3, 11.5), (0.2, 9.6), (0.2, 10.4)], "cream", "top-front-3")
        h.mark("elevation", "glint-upper", HO, [(2.5, 8.5), (3.1, 8.5), (2.25, 6.8), (2.25, 7.6)], "cream", "upper-front-4")

    en = {3: "full print", 2: "poster", 1: "stencil", 0: "pictogram"}[L]
    de = {3: "Volldruck", 2: "Plakat", 1: "Schablone", 0: "Piktogramm"}[L]
    proportions = {
        3: ("True sizes of the boxes, the court and the 40 % hill within the 10 % envelope; the arches keep their true 140 mm, the tiny windows keep their true 0.5 m and their true places: one light per ground wall, six east and seven west on the upper storey, thirteen east and eleven west on the top storey, with the gaps and the 0.2 m offset between the sides.", "Wahre Masse der Boxen, des Spielfelds und des 40-%-Hangs innerhalb der 10-%-Hülle; die Bögen behalten ihre wahren 140 mm, die winzigen Fenster behalten ihre wahren 0,5 m und ihre wahren Plätze: ein Licht je Erdgeschosswand, sechs im Osten und sieben im Westen im Obergeschoss, dreizehn im Osten und elf im Westen im Dachgeschoss, mit den Lücken und dem Versatz von 0,2 m zwischen den Seiten."),
        2: ("As 1:50.", "Wie 1:50."),
        1: ("As 1:100, arches 160 mm; rail glass and net 40 mm thick so they print; the top storey keeps seven east and six west tiny windows of 0.55 m for its thirteen and eleven, the upper storey all of its six and seven.", "Wie 1:100, Bögen 160 mm; Geländerglas und Netz 40 mm stark, damit sie drucken; das Dachgeschoss behält sieben winzige Fenster von 0,55 m im Osten und sechs im Westen für seine dreizehn und elf, das Obergeschoss alle sechs und sieben."),
        0: ("As 1:200, arches 200 mm so they carry as colour; rail glass, panes and net 80 mm thick, the net without posts is one cut standing on the court; five east and four west tiny windows of 0.7 m stand for the thirteen and eleven of the top storey, four per wall for the six and seven of the upper storey.", "Wie 1:200, Bögen 200 mm, damit sie als Farbe tragen; Geländerglas, Scheiben und Netz 80 mm stark, das Netz ohne Pfosten steht als ein Schnitt auf dem Spielfeld; fünf winzige Fenster von 0,7 m im Osten und vier im Westen stehen für die dreizehn und elf des Dachgeschosses, je vier je Wand für die sechs und sieben des Obergeschosses."),
    }[L]
    simplified = {
        3: ("Each storey is a cream slab with two bridge walls and a back wall, the panes pasted on in brown-black frames; the hill is five teal cuts on a dark base; the court is one burnt-orange plate with printed cream lines; each arch is one pipe of 13 stations.", "Jedes Geschoss ist eine cremefarbene Platte mit zwei Wandscheiben und einer Rückwand, die Scheiben in braunschwarzen Rahmen aufgeklebt; der Hang besteht aus fünf petrolfarbenen Schnitten auf dunklem Sockel; das Spielfeld ist eine Platte in gebranntem Orange mit gedruckten cremefarbenen Linien; jeder Bogen ist ein Rohr mit 13 Stationen."),
        2: ("Against 1:50: tiny windows lose their frames, the centre lines of the court are gone.", "Gegenüber 1:50: winzige Fenster verlieren ihre Rahmen, die Mittellinien des Spielfelds entfallen."),
        1: ("Against 1:100: frames merge into their panes, brown-black is replaced by solid teal (three inks), each loggia front is one pane, arches of 7 stations, service lines, veranda posts and glints are gone, every second tiny window is kept and enlarged.", "Gegenüber 1:100: Rahmen gehen in den Scheiben auf, Braunschwarz wird durch Petrol-Vollton ersetzt (drei Farben), jede Loggiafront ist eine Scheibe, Bögen mit 7 Stationen, Aufschlaglinien, Verandapfosten und Glanzlichter entfallen, jedes zweite winzige Fenster bleibt und wird vergrössert."),
        0: ("Against 1:200: four of the seven arches and four or five tiny windows per wall (enlarged) are kept, the front retaining walls are gone, the roof is one slab without parapet.", "Gegenüber 1:200: vier der sieben Bögen und vier oder fünf winzige Fenster je Wand (vergrössert) bleiben, die vorderen Stützmauern entfallen, das Dach ist eine Platte ohne Attika."),
    }[L]
    omitted = {
        3: ("The ball net over the court, interior walls and stairs, the heat pump, the entrance door, the stair railing, the veranda steps.", "Das Ballnetz über dem Spielfeld, Innenwände und Treppen, die Wärmepumpe, die Eingangstür, das Treppengeländer, die Verandastufen."),
        2: ("As 1:50.", "Wie 1:50."),
        1: ("As 1:100.", "Wie 1:100."),
        0: ("As 1:200, and the back walls of the two lower boxes, the net posts and the fixed leaf of the garden door.", "Wie 1:200, dazu die Rückwände der zwei unteren Boxen, die Netzpfosten und der feste Flügel der Gartentür."),
    }[L]
    d = decisions(
        (f"Retro {en}: four cream boxes of 9 m step into a teal hill of 40 % above a street-level garage; each reaches 3 m (the top one 6 m) further over the valley as a bridge wall with a row of tiny windows, the valley fronts are glazed loggias behind glass railings; the flat roof is a burnt-orange badminton court with cream lines under seven lopsided mustard pipe arches, reached from the larch veranda uphill by a steel stair.", f"Retro-{de}: vier cremefarbene Boxen von 9 m stufen sich über einer Garage auf Strassenniveau in einen petrolfarbenen Hang von 40 %; jede greift als Wandscheibe mit einer Reihe winziger Fenster 3 m (die oberste 6 m) weiter über das Tal, die Talfronten sind verglaste Loggien hinter Glasbrüstungen; das Flachdach ist ein Badmintonfeld in gebranntem Orange mit cremefarbenen Linien unter sieben schiefen senfgelben Rohrbögen, erreichbar von der Lärchenveranda am Hang über eine Stahltreppe."),
        proportions, simplified, omitted)
    h.write(d, d, NOTES if s == 50 else None)


if __name__ == "__main__":
    for s in [int(a) for a in sys.argv[1:]] or (50, 100, 200, 500):
        build(s)
