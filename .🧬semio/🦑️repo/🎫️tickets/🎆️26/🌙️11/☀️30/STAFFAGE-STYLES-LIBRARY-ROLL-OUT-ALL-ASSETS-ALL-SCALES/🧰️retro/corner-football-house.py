"""⚽ Corner house with football roof in retro: a cream upper storey cut to the 75 degree street corner flies 8 m over the carport as a bridge wall with a ribbon of tiny windows, the whole roof a teal pitch with cream lines under a cage of mustard pipe arches, the swing under the cantilever and the plunge pool in the side garden."""
import math
import sys

from retro_h_house import House, arc, decisions, soft

SLUG = "corner-football-house"
NOTES = {"en": "Handcrafted retro rendition: a mid-century print of the corner house, every wall, pane, pitch line, cage arch, the swing and the pool set by hand per scale on the rig of the house.", "de": "Handgefertigte Retro-Wiedergabe: ein Druck der Jahrhundertmitte des Eckhauses, jede Wand, Scheibe, Spielfeldlinie, jeder Käfigbogen, die Schaukel und das Becken je Massstab von Hand auf das Rig des Hauses gesetzt."}
SLANT = math.tan(math.radians(15))


def build(s):
    L = {50: 3, 100: 2, 200: 1, 500: 0}[s]
    h = House(SLUG, s)
    dark = "brown-black" if L >= 2 else "teal-flat"
    thin = (0.08, 0.04, 0.02, 0.02)[L]
    S, HO = "site", "house"
    cream = dict(sw="cream", role="detail")
    render = dict(mat="render", **cream)
    pipe = dict(sw="mustard-flat", mat="steel-turquoise")
    r = (0.09, 0.07, 0.06, 0.057)[L]
    at = lambda base, z: base - SLANT * (z + 7.2)
    band = lambda base, t, z0, z1: [(at(base, z0), z0), (at(base, z1), z1), (at(base, z1) - t, z1), (at(base, z0) - t, z0)]
    NOSE, FRONT, GROUND = 28.2928, 25.0928, 20.2928

    # ── corner plot: two streets meeting at 75 degrees, kerb, lawn, forecourt ──
    h.plate("soil", S, [(-9, -17.1), (40.569, -17.1), (30.7352, 19.6), (-9, 19.6)], -3.0, -0.3, dark, "soil", role3="ground")
    h.plate("street", S, [(-9, -17.1), (40.569, -17.1), (30.7352, 19.6), (27.1118, 19.6), (36.0077, -13.6), (-9, -13.6)], -0.3, -0.12, dark, "paving", role="body" if L >= 2 else "detail", role3="ground")
    h.plate("lawn", S, [(-9, -13.6), (36.0077, -13.6), (27.1118, 19.6), (-9, 19.6)], -0.3, 0.0, "teal", "lawn", role3="ground")
    if L >= 1:
        h.plate("kerb", S, [(-9, -13.6), (36.0077, -13.6), (27.1118, 19.6), (26.7, 19.6), (35.52, -13.3), (-9, -13.3)], -0.3, 0.03, "cream", "paving", role="detail", role3="ground")
    h.plate("forecourt", S, [(20.4, -7.6), (34.2447, -7.6), (31.6724, 2.0), (17.8277, 2.0)], 0.0, 0.03, "cream", "gravel", role="detail", role3="ground")

    # ── plunge pool on its terrace in the side garden ──
    n = (1, 2, 3, 4)[L]
    h.plate("pool-terrace", S, soft(3.0, 9.6, 7.6, 12.6, 0.6, n=n), 0.0, 0.03, "cream", "paving", role="detail", role3="ground")
    h.box("pool-shell", S, (4.3, 8.7), (-1.65, 0.05), (8.8, 11.6), mat="concrete", **cream)
    h.box("pool-water", "pool-water", (4.5, 8.5), (0.05, 0.08), (9.0, 11.4), "teal-flat", "water", role="glazing", role3="ground")
    if L >= 2:
        for i, (x, z) in enumerate(((5.0, 9.6), (6.4, 10.5))[: L - 1]):
            h.mark("plan", f"pool-wave-{i + 1}", "pool-water", [(x, z), (x + 0.8, z + 0.2), (x + 1.6, z), (x + 0.8, z + 0.08)], "cream", "pool-water")

    # ── ground floor: dark base, cream walls, the south wall on the slant, annex to the garden ──
    foot = [(3, -7.6), (20.4, -7.6), (16.3272, 7.6), (16.3272, 11.6), (9.6, 11.6), (9.6, 7.6), (3, 7.6)]
    h.plate("foundation", HO, foot, -1.0, -0.3, dark, "concrete")
    if L >= 1:
        h.box("wall-gf-west", HO, (3, 20.29), (-0.3, 2.95), (-7.6, -7.2), **render)
        h.box("wall-gf-north", HO, (3, 3.4), (-0.3, 2.95), (-7.2, 7.6), **render)
        h.box("wall-gf-east", HO, (3.4, 9.6), (-0.3, 2.95), (7.2, 7.6), **render)
        h.plate("wall-gf-south", HO, band(GROUND, 0.4, -7.6, 7.6), -0.3, 2.95, **render)
        h.box("wall-annex-north", HO, (9.6, 10.0), (-0.3, 3.7), (7.2, 11.6), **render)
        h.box("wall-annex-east", HO, (10.0, 16.33), (-0.3, 3.7), (11.2, 11.6), **render)
        h.box("wall-annex-south", HO, (15.93, 16.33), (-0.3, 3.7), (7.6, 11.2), **render)
    else:
        h.plate("ground-floor", HO, [(3, -7.6), (20.4, -7.6), (16.3272, 7.6), (3, 7.6)], -0.3, 2.95, **render)
        h.box("annex", HO, (9.6, 16.33), (-0.3, 3.7), (7.6, 11.6), **render)
    h.box("roof-annex", HO, (10.0, 15.93), (2.95, 3.45) if L >= 1 else (3.7, 3.75), (7.6, 11.2), "burnt-orange", "roof-gravel", views=("plan",))

    # ── upper storey: floor plate, two bridge walls with the nose cut on the slant, pitch on top ──
    h.plate("slab-upper", HO, [(0.4, -7.2), (NOSE, -7.2), (at(NOSE, 7.2), 7.2), (0.4, 7.2)], 2.75, 3.4, mat="concrete", **cream)
    h.plate("wall-upper-west", HO, [(0, -7.6), (at(NOSE, -7.6), -7.6), (NOSE, -7.2), (0, -7.2)], 2.75, 7.85, **render)
    h.plate("wall-upper-east", HO, [(0, 7.2), (at(NOSE, 7.2), 7.2), (at(NOSE, 7.6), 7.6), (0, 7.6)], 2.75, 7.85, **render)
    h.box("wall-upper-north", HO, (0, 0.4), (2.75, 7.85), (-7.2, 7.2), **render)
    h.plate("pitch", HO, [(0.4, -7.2), (NOSE - 0.41, -7.2), (at(NOSE, 7.2) - 0.41, 7.2), (0.4, 7.2)], 6.2, 6.75, "teal", "roof-turf", views=("plan",))
    h.plate("parapet-nose", HO, band(NOSE, 0.41, -7.2, 7.2), 6.2, 6.75, **render)
    if L == 3:
        h.plate("soffit-cantilever", HO, [(20.4, -7.2), (NOSE, -7.2), (at(NOSE, 7.2), 7.2), (16.43, 7.2)], 2.7, 2.75, "brown-black", "render")
        h.plate("coping-west", HO, [(0, -7.6), (at(NOSE, -7.6), -7.6), (at(NOSE, -7.48), -7.48), (0, -7.48)], 7.85, 7.9, "brown-black", "aluminium")
        h.plate("coping-east", HO, [(0, 7.48), (at(NOSE, 7.48), 7.48), (at(NOSE, 7.6), 7.6), (0, 7.6)], 7.85, 7.9, "brown-black", "aluminium")
        h.box("coping-north", HO, (0, 0.12), (7.85, 7.9), (-7.48, 7.48), "brown-black", "aluminium")

    # ── pitch lines, printed on the turf ──
    w = (0.3, 0.2, 0.12, 0.1)[L]
    x0, x1, z0, z1 = 1.6, 21.6, -6.0, 6.0
    h.mark("plan", "pitch-line-edge", HO, [(x0, z0), (x1, z0), (x1, z1), (x0, z1), (x0, z0 + w), (x0 + w, z0 + w), (x0 + w, z1 - w), (x1 - w, z1 - w), (x1 - w, z0 + w), (x0, z0 + w)], "cream", "pitch")
    h.mark("plan", "pitch-line-halfway", HO, [(11.6 - w / 2, z0), (11.6 + w / 2, z0), (11.6 + w / 2, z1), (11.6 - w / 2, z1)], "cream", "pitch")
    if L >= 1:
        k = (0, 6, 8, 12)[L]
        h.mark("plan", "pitch-line-circle", HO, arc(11.6, 0, 2.0, 2.0, 2, 358, n=k) + arc(11.6, 0, 2.0 - w, 2.0 - w, 358, 2, n=k), "cream", "pitch")
    if L >= 2:
        for id, x, sign in (("north", x0, 1), ("south", x1, -1)):
            h.mark("plan", f"pitch-line-area-{id}", HO, [(x, -3), (x + sign * 3, -3), (x + sign * 3, 3), (x, 3), (x, 3 - w), (x + sign * (3 - w), 3 - w), (x + sign * (3 - w), -3 + w), (x, -3 + w)], "cream", "pitch")
    if L >= 1:
        g = (0.08, 0.06, 0.05, 0.04)[L]
        for id, x in (("north", 1.6), ("south", 21.6)):
            h.pipe(f"goal-{id}", HO, [(x, 6.75, -1.5, g), (x, 8.71, -1.5, g), (x, 8.71, 1.5, g), (x, 6.75, 1.5, g)], "cream", "steel-white", role="detail")

    # ── cage: pipe arches over the pitch, ridge and two purlins ──
    half = [(3.0, 7.4), (3.56, 7.35), (3.96, 7.2), (4.32, 6.95), (4.63, 6.6), (4.91, 6.15), (5.15, 5.61), (5.36, 4.97), (5.53, 4.25), (5.67, 3.43), (5.77, 2.51), (5.82, 1.45), (5.84, 0.0)]
    half = {3: half, 2: half[::2], 1: half[::3], 0: half[::4]}[L]
    rib = [(y + 4.85, -z) for y, z in half] + [(y + 4.85, z) for y, z in half[-2::-1]]
    for i in (range(7) if L >= 1 else (0, 2, 4, 6)):
        x = 0.2 + 3.7667 * i
        h.pipe(f"cage-rib-{i + 1}", HO, [(x, y, z, r) for y, z in rib], **pipe)
    h.pipe("cage-ridge", HO, [(0.2, 10.69, 0, r), (22.8, 10.69, 0, r)], **pipe)
    if L >= 1:
        h.pipe("cage-purlin-west", HO, [(0.2, 10.0, -5.61, r), (22.8, 10.0, -5.61, r)], **pipe)
        h.pipe("cage-purlin-east", HO, [(0.2, 10.0, 5.61, r), (22.8, 10.0, 5.61, r)], **pipe)

    # ── nose: glazed front behind the loggia, spine fin, glass railings of loggia and roof ──
    t = 0.05 if L >= 1 else 0.08
    glaze = dict(sw="teal", mat="glass", role="glazing")
    if L >= 2:
        h.plate("front-mullions", HO, band(FRONT - t, t, -7.2, 7.2), 3.4, 6.2, "brown-black", "aluminium")
        for i, (a, b) in enumerate(((-7.13, -4.88), (-4.8, -2.52), (-2.44, -0.2), (0.2, 2.44), (2.52, 4.8), (4.88, 7.13))):
            h.plate(f"front-pane-{i + 1}", HO, band(FRONT, t, a, b), 3.47, 6.13, **glaze)
    else:
        h.plate("front-pane-west", HO, band(FRONT, t, -7.2, -0.125), 3.4, 6.2, **glaze)
        h.plate("front-pane-east", HO, band(FRONT, t, 0.125, 7.2), 3.4, 6.2, **glaze)
    if L >= 1:
        h.box("spine-fin", HO, (22.9, 26.4), (3.4, 6.2), (-0.125, 0.125), mat="concrete", **cream)
    rail = dict(sw="teal-flat", mat="glass", role="detail")
    h.plate("loggia-railing-west", HO, band(NOSE - 0.07, thin, -7.2, -0.125), 3.4, 4.5, **rail)
    h.plate("loggia-railing-east", HO, band(NOSE - 0.07, thin, 0.125, 7.2), 3.4, 4.5, **rail)
    h.plate("roof-railing", HO, band(NOSE - 0.07, thin, -7.2, 7.2), 6.75, 7.85, **rail)

    # ── spiral stair from the loggia to the pitch ──
    cx, cz = 26.05, -5.6
    h.pipe("spiral-column", HO, [(cx, 3.4, cz, r * 1.4), (cx, 7.25, cz, r * 1.4), (cx + 0.2, 7.56, cz - 0.07, r * 1.4), (cx + 0.73, 7.76, cz - 0.26, r * 1.4), (cx + 1.17, 7.8, cz - 0.43, r * 1.4)], **pipe)
    treads = (9, 9, 5, 0)[3 - L]
    for i in range(treads):
        a0 = 20 + i * 320 / treads
        a1 = a0 + 320 / treads * (0.9 if L >= 2 else 1.0)
        y = 3.4 + 3.0 * i / treads
        wedge = [(cx, cz)] + arc(cx, cz, 1.05, 1.05, a0, a1, n=2)
        h.plate(f"spiral-tread-{i + 1}", HO, wedge, y, y + (0.33 if L >= 2 else 0.6), "burnt-orange-flat", "timber")
    if L >= 1:
        hoop = arc(cx, cz, 1.24, 1.24, 170, 430, n=(0, 5, 8, 10)[L])
        h.pipe("spiral-guard", HO, [(x, 7.8, z, r) for x, z in hoop], **pipe)

    # ── tiny windows: one ribbon along each bridge wall ──
    west, east = (-7.6, -1, "z"), (7.6, 1, "z")
    step, size = {3: (1, 0.4), 2: (1, 0.4), 1: (2, 0.5), 0: (4, 0.6)}[L]
    for i in range(0, 20, step):
        x = 1.8 + 1.2 * i - size / 2
        h.pane(f"tiny-west-{i + 1:02d}", HO, west, x, x + size, 4.6 - size / 2, 4.6 + size / 2, framed=L == 3, frame=0.05)
        if i < 16:
            h.pane(f"tiny-east-{i + 1:02d}", HO, east, x, x + size, 4.6 - size / 2, 4.6 + size / 2, framed=L == 3, frame=0.05)

    # ── panes pasted on the walls ──
    north0, north1, annex_s, annex_n, annex_e = (3.0, -1, "x"), (0.0, -1, "x"), (16.33, 1, "x"), (9.6, -1, "x"), (11.6, 1, "z")
    h.pane("upper-north-1", HO, north1, -6.6, -3.3, 3.4, 6.0, big=True)
    h.pane("upper-north-2", HO, north1, -2.2, -0.5, 3.4, 6.0, big=True)
    h.pane("upper-north-3", HO, north1, 1.2, 6.2, 3.4, 6.0, big=True)
    h.pane("gf-west-1", HO, west, 4.3, 6.7, 1.05, 2.45)
    h.pane("gf-west-3", HO, west, 14.35, 16.75, 1.05, 2.45)
    h.pane("gf-east-fixed", HO, east, 6.35, 8.9, 0.15, 2.55, big=True)
    h.pane("gf-east-sliding", "sliding-door", east, 3.9, 6.45, 0.15, 2.55, big=True, out=0.05 if L >= 1 else 0.09)
    h.plate("gf-south-living", HO, band(GROUND + t, t, 1.2, 6.2), 0.15, 2.55, **glaze)
    if L >= 1:
        h.pane("gf-north-1", HO, north0, -6.3, -4.3, 1.05, 2.45)
        h.pane("gf-north-2", HO, north0, -2.4, -1.4, 0.15, 2.35)
        h.pane("gf-north-3", HO, north0, 1.2, 6.2, 0.15, 2.55, big=True)
        h.pane("gf-west-2", HO, west, 8.35, 9.15, 1.75, 2.35)
        h.pane("annex-south", HO, annex_s, 8.8, 10.0, 1.05, 2.45)
        h.pane("annex-east", HO, annex_e, 11.8, 14.8, 1.95, 2.55)
        h.pane("annex-north", HO, annex_n, 9.7, 10.7, 0.15, 2.35)
        h.plate("gf-south-door", HO, band(GROUND + t, t, -1.95, -0.85), 0.15, 2.35, "burnt-orange-flat", "timber")
        h.plate("gf-south-side-light", HO, band(GROUND + t, t, -0.7, -0.3), 0.15, 2.35, sw="teal-flat", mat="glass", role="glazing")

    # ── swing under the cantilever ──
    rope = (0.08, 0.04, 0.03, 0.03)[L]
    seat = (0.1, 0.06, 0.05, 0.05)[L]
    for id, z in (("west", 3.28), ("east", 3.72)):
        h.box(f"swing-rope-{id}", "swing-seat", (22.0 - rope / 2, 22.0 + rope / 2), (0.5 + seat, 2.75), (z - rope / 2, z + rope / 2), dark, "rope")
    h.box("swing-seat", "swing-seat", (21.9, 22.1), (0.5, 0.5 + seat), (3.23, 3.77), "burnt-orange-flat", "timber")

    # ── print marks ──
    if L >= 2:
        h.mark("front", "glint-upper", HO, [(1.7, 5.8), (2.5, 5.8), (1.4, 4.2), (1.4, 5.0)], "cream", "upper-north-3")

    en = {3: "full print", 2: "poster", 1: "stencil", 0: "pictogram"}[L]
    de = {3: "Volldruck", 2: "Plakat", 1: "Schablone", 0: "Piktogramm"}[L]
    proportions = {
        3: ("True sizes of house, pitch, cage and corner plot within the 10 % envelope; the cage pipes keep their true 114 mm.", "Wahre Masse von Haus, Spielfeld, Käfig und Eckgrundstück innerhalb der 10-%-Hülle; die Käfigrohre behalten ihre wahren 114 mm."),
        2: ("As 1:50, cage pipes 120 mm.", "Wie 1:50, Käfigrohre 120 mm."),
        1: ("As 1:100, cage pipes 140 mm; rail glass and swing ropes 40 mm; eight and ten tiny windows of 0.5 m per wall stand for the sixteen and twenty of 0.4 m.", "Wie 1:100, Käfigrohre 140 mm; Geländerglas und Schaukelseile 40 mm; acht und zehn winzige Fenster von 0,5 m je Wand stehen für die sechzehn und zwanzig von 0,4 m."),
        0: ("As 1:200, cage pipes 180 mm so they carry as colour; rail glass, panes and swing ropes 80 mm; four and five tiny windows of 0.6 m per wall; pitch lines 0.3 m wide.", "Wie 1:200, Käfigrohre 180 mm, damit sie als Farbe tragen; Geländerglas, Scheiben und Schaukelseile 80 mm; vier und fünf winzige Fenster von 0,6 m je Wand; Spielfeldlinien 0,3 m breit."),
    }[L]
    simplified = {
        3: ("Walls are single cream plates with the panes pasted on in brown-black frames; the pitch is one teal plate with printed cream lines; each cage arch is one pipe of 25 stations; the spiral stair has nine wedge treads; the pool is a cream box with the water pasted in.", "Wände sind einzelne cremefarbene Platten mit aufgeklebten Scheiben in braunschwarzen Rahmen; das Spielfeld ist eine petrolfarbene Platte mit gedruckten cremefarbenen Linien; jeder Käfigbogen ist ein Rohr mit 25 Stationen; die Wendeltreppe hat neun Keilstufen; das Becken ist ein cremefarbener Kasten mit eingeklebtem Wasser."),
        2: ("Against 1:50: tiny windows lose their frames, arches of 13 stations, one water glint.", "Gegenüber 1:50: winzige Fenster verlieren ihre Rahmen, Bögen mit 13 Stationen, ein Wasserglanzlicht."),
        1: ("Against 1:100: frames merge into their panes, brown-black is replaced by solid teal (three inks), the glass front is two panes, every second tiny window is kept, five stair treads, arches of 9 stations, the penalty areas, copings, soffit and glints are gone.", "Gegenüber 1:100: Rahmen gehen in den Scheiben auf, Braunschwarz wird durch Petrol-Vollton ersetzt (drei Farben), die Glasfront besteht aus zwei Scheiben, jedes zweite winzige Fenster bleibt, fünf Treppenstufen, Bögen mit 9 Stationen, Strafräume, Abdeckungen, Untersicht und Glanzlichter entfallen."),
        0: ("Against 1:200: ground floor and annex are two masses, four of the seven arches and the ridge are kept, every fourth tiny window, the spiral stair is its column alone.", "Gegenüber 1:200: Erdgeschoss und Anbau sind zwei Massen, vier der sieben Bögen und der First bleiben, jedes vierte winzige Fenster, die Wendeltreppe ist nur ihre Säule."),
    }[L]
    omitted = {
        3: ("The ball net of the cage, interior walls and stairs, heat pump and pool pump, the light channel under the cantilever, the goal stays.", "Das Ballnetz des Käfigs, Innenwände und Treppen, Wärmepumpe und Beckenpumpe, der Lichtkanal unter der Auskragung, die Torstreben."),
        2: ("As 1:50.", "Wie 1:50."),
        1: ("As 1:100.", "Wie 1:100."),
        0: ("As 1:200, and the kerb, the goals, the purlins, the centre circle, the spine fin and the small ground-floor windows.", "Wie 1:200, dazu der Randstein, die Tore, die Pfetten, der Mittelkreis, die Mittelscheibe und die kleinen Erdgeschossfenster."),
    }[L]
    d = decisions(
        (f"Retro {en}: a cream two-storey house on a street corner; the upper storey follows the 75 degree corner and flies 8 m over carport and entrance as a bridge wall with a ribbon of tiny windows, glazed at the nose behind a loggia with glass railing; the whole roof is a teal football pitch with cream lines in a cage of mustard pipe arches; a swing hangs under the cantilever and a plunge pool lies in the side garden.", f"Retro-{de}: ein cremefarbenes zweigeschossiges Haus an einer Strassenecke; das Obergeschoss folgt der 75-Grad-Ecke und fliegt als Wandscheibe mit einem Band winziger Fenster 8 m über Carport und Eingang, an der Nase verglast hinter einer Loggia mit Glasbrüstung; das ganze Dach ist ein petrolfarbenes Fussballfeld mit cremefarbenen Linien in einem Käfig aus senfgelben Rohrbögen; unter der Auskragung hängt eine Schaukel, im Seitengarten liegt ein Tauchbecken."),
        proportions, simplified, omitted)
    h.write(d, d, NOTES if s == 50 else None)


if __name__ == "__main__":
    for s in [int(a) for a in sys.argv[1:]] or (50, 100, 200, 500):
        build(s)
