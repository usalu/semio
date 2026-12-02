"""💡️ Manga street lamp at 1:100, 1:200 and 1:500, drawn and modelled by hand: the white mast with its black shadow plane gets bolder as it gets smaller, until it is one black pen stroke under a white lamp head."""

SCALES = ["100", "200", "500"]
NOTES = text("Drawn by hand for the manga style on the rig of the street lamp.", "Von Hand für den Manga-Stil auf dem Rig der Straßenleuchte gezeichnet.")

DECISIONS = {
    "100": {
        "essence": text(
            "The manga street lamp at 6 cm on paper: white mast with one plain black shadow plane on the side away from the upper-left light, black faceted foot, collar, cap, brace and arm, and the luminaire as a white shell over a black underside with one white lens stroke.",
            "Die Manga-Straßenleuchte mit 6 cm auf dem Papier: weißer Mast mit einer glatten schwarzen Schattenfläche auf der dem Licht oben links abgewandten Seite, schwarzer kantiger Fuß, Schelle, Kappe, Strebe und Ausleger, der Leuchtenkopf als weiße Schale über schwarzer Unterseite mit einem weißen Linsenstrich.",
        ),
        "proportions": text("Mast height 6.00 m, outreach 1.225 m, head and slab are the measured ones; the mast tapers from 170 mm to 92 mm.", "Masthöhe 6,00 m, Ausladung 1,225 m, Kopf und Platte sind die gemessenen; der Mast verjüngt sich von 170 mm auf 92 mm."),
        "simplified": text("The foot is a straight black trapezoid, the cap a flat black wedge, the shadow plane has a straight edge without the notch stroke; the slab is white with a black end face and no hatching.", "Der Fuß ist ein gerades schwarzes Trapez, die Kappe ein flacher schwarzer Keil, die Schattenfläche hat eine gerade Kante ohne Kerbstrich; die Platte ist weiß mit schwarzer Stirnfläche und ohne Schraffur."),
        "omitted": text("Service door and lock, the glint on the shell, the cooling fins, kakeami hatching, bolts and seams.", "Wartungstür und Schloss, der Glanzstrich auf der Schale, die Kühlrippen, Kakeami-Schraffur, Schrauben und Nähte."),
    },
    "200": {
        "essence": text(
            "The lamp at 3 cm: one white mast polygon that flares at the foot and closes in a point, split lengthwise into light and spot black, a black arm and brace, and an angular two-plane luminaire.",
            "Die Leuchte mit 3 cm: ein weißes Mastpolygon, das am Fuß ausschwingt und spitz schließt, der Länge nach in Licht und Flächenschwarz geteilt, schwarzer Ausleger und Strebe, ein kantiger Leuchtenkopf aus zwei Flächen.",
        ),
        "proportions": text("Height, outreach, head length and slab as measured; foot flare and cap are part of the mast outline.", "Höhe, Ausladung, Kopflänge und Platte wie gemessen; Fußschwung und Kappe sind Teil der Mastkontur."),
        "simplified": text("Foot, mast and cap are one outline; the luminaire is a hexagon cut by one straight shadow edge; the brace is a black stroke at its true width.", "Fuß, Mast und Kappe sind eine Kontur; der Leuchtenkopf ist ein Sechseck, geteilt von einer geraden Schattenkante; die Strebe ist ein schwarzer Strich in wahrer Breite."),
        "omitted": text("Collar, lens stroke, door, fins, hatching; the brace in the front view (behind the mast).", "Schelle, Linsenstrich, Tür, Rippen, Schraffur; die Strebe in der Vorderansicht (hinter dem Mast)."),
    },
    "500": {
        "essence": text(
            "The lamp sign at 12 mm: the mast is one black pen stroke at its true taper, the arm a black bar, the luminaire the single white shape at its end; the slab is white with a black end.",
            "Das Leuchtenzeichen mit 12 mm: der Mast ist ein schwarzer Federstrich in wahrer Verjüngung, der Ausleger ein schwarzer Balken, der Leuchtenkopf die einzige weiße Form an seinem Ende; die Platte ist weiß mit schwarzem Ende.",
        ),
        "proportions": text("Height 6.00 m, outreach 1.225 m and the 0.50 m slab as measured; the mast keeps 170 mm to 80 mm and is not thickened.", "Höhe 6,00 m, Ausladung 1,225 m und die 0,50-m-Platte wie gemessen; der Mast behält 170 mm bis 80 mm und wird nicht verdickt."),
        "simplified": text("A white tube with a contour would close up at 0.3 mm, so the whole mast is spot black; the luminaire is a white hexagon without a shadow plane.", "Ein weißes Rohr mit Kontur liefe bei 0,3 mm zu, deshalb ist der ganze Mast Flächenschwarz; der Leuchtenkopf ist ein weißes Sechseck ohne Schattenfläche."),
        "omitted": text("Brace, foot flare, collar, cap, lens and every inner line.", "Strebe, Fußschwung, Schelle, Kappe, Linse und jede Binnenlinie."),
    },
}

VOLUME_DECISIONS = {
    "100": {
        "essence": text("The 1:100 drawing as a body: white tapered mast with a black quarter-sector shadow plane, eight-sided black foot, collar, cap, square arm, blade brace and a luminaire of a white shell over a black underside with a white lens.", "Die Zeichnung 1:100 als Körper: weißer, verjüngter Mast mit schwarzem Viertelsektor als Schattenfläche, achtseitiger schwarzer Fuß, Schelle, Kappe, Vierkant-Ausleger, Klingenstrebe und ein Leuchtenkopf aus weißer Schale über schwarzer Unterseite mit weißer Linse."),
        "proportions": text("All measures as drawn; the shadow sector stands 4 mm proud of the mast, the slab shadow plates 3 mm.", "Alle Maße wie gezeichnet; der Schattensektor steht 4 mm vor dem Mast, die Schattenplatten der Platte 3 mm."),
        "simplified": text("Foot and cap are plain frusta, the luminaire two boxy lofts on four sections.", "Fuß und Kappe sind einfache Stümpfe, der Leuchtenkopf zwei kantige Lofts auf vier Schnitten."),
        "omitted": text("Door, lock and cooling fins.", "Tür, Schloss und Kühlrippen."),
    },
    "200": {
        "essence": text("The 1:200 drawing as a body: one mast turned from its flared outline with a black quarter-sector shadow plane, black arm and brace, luminaire of a white shell over a black underside.", "Die Zeichnung 1:200 als Körper: ein Mast, aus seiner geschwungenen Kontur gedreht, mit schwarzem Viertelsektor als Schattenfläche, schwarzer Ausleger und Strebe, Leuchtenkopf aus weißer Schale über schwarzer Unterseite."),
        "proportions": text("All measures as drawn; shadow sector 8 mm and slab shadow plates 6 mm proud so they survive the ink hull.", "Alle Maße wie gezeichnet; Schattensektor 8 mm und Schattenplatten der Platte 6 mm vorstehend, damit sie die Tuschehülle überstehen."),
        "simplified": text("Foot, mast and cap are one turned body; the luminaire lofts have three sections.", "Fuß, Mast und Kappe sind ein Drehkörper; die Lofts des Leuchtenkopfs haben drei Schnitte."),
        "omitted": text("Collar, lens, door and fins.", "Schelle, Linse, Tür und Rippen."),
    },
    "500": {
        "essence": text("The lamp sign as a body: a spot-black cone for the mast, a black bar for the arm, one white loft for the luminaire and a white slab; the ink hull of 0.25 mm (125 mm in life) is the shadow.", "Das Leuchtenzeichen als Körper: ein flächenschwarzer Kegel als Mast, ein schwarzer Balken als Ausleger, ein weißer Loft als Leuchtenkopf und eine weiße Platte; die Tuschehülle von 0,25 mm (125 mm in echt) ist der Schatten."),
        "proportions": text("All measures as drawn; mast and arm stay at their true sections.", "Alle Maße wie gezeichnet; Mast und Ausleger bleiben in wahrem Querschnitt."),
        "simplified": text("Four solids carry the silhouette; the luminaire is one loft on three sections.", "Vier Körper tragen die Silhouette; der Leuchtenkopf ist ein Loft auf drei Schnitten."),
        "omitted": text("Brace, foot, collar, cap, lens, the shadow plane of the mast (the mast is black) and the black end face of the slab.", "Strebe, Fuß, Schelle, Kappe, Linse, die Schattenfläche des Mastes (der Mast ist schwarz) und die schwarze Stirnfläche der Platte."),
    },
}

SLAB = [(-0.25, 0), (0.25, 0), (0.25, 0.12), (-0.25, 0.12)]
SQUARE = [(-0.25, -0.25), (0.25, -0.25), (0.25, 0.25), (-0.25, 0.25)]


def draw(a, scale):
    if scale == "100":
        for view in ("elevation", "front"):
            a.add(view, "slab", "foundation", P(SLAB), "white", z=1)
            a.add(view, "slab-shade", "foundation", P([(0.18, 0), (0.25, 0), (0.25, 0.12), (0.16, 0.12)]), "black", role="texture", z=2)
            a.add(view, "flare", "pole", P([(-0.125, 0.12), (0.125, 0.12), (0.085, 0.36), (-0.085, 0.36)]), "black", z=3)
            a.add(view, "pole", "pole", P([(-0.085, 0.32), (0.085, 0.32), (0.046, 5.95), (-0.046, 5.95)]), "white", z=4)
            a.add(view, "pole-shade", "pole", P([(0.02, 0.32), (0.085, 0.32), (0.046, 5.95), (0.012, 5.95)]), "black", role="texture", z=5)
            a.add(view, "collar", "pole", P([(-0.07, 5.19), (0.07, 5.19), (0.068, 5.32), (-0.068, 5.32)]), "black", z=6)
            a.add(view, "cap", "pole", P([(-0.054, 5.92), (0.054, 5.92), (0.04, 6.0), (-0.04, 6.0)]), "black", z=6)
        a.el("brace", "arm", P([(0.05, 5.24), (0.085, 5.21), (0.66, 5.77), (0.6, 5.77)]), "black", z=3)
        a.el("arm", "arm", P([(0.03, 5.765), (0.75, 5.77), (0.75, 5.83), (0.03, 5.835)]), "black", z=3)
        a.el("head", "head", G([(0.7, 5.775), (0.74, 5.845, "s"), (0.95, 5.88, "s"), (1.17, 5.856, "s"), (1.225, 5.805), (1.19, 5.748, "s"), (0.77, 5.736)]), "white", z=7)
        a.el("head-shade", "head", G([(0.7, 5.775), (0.95, 5.802, "s"), (1.225, 5.805), (1.19, 5.748, "s"), (0.77, 5.736)]), "black", role="texture", z=8)
        a.el("head-lens", "head", K([(0.83, 5.765), (1.0, 5.769), (1.15, 5.777)], 0.022, peak=0.4), "white", role="texture", z=9)
        a.fr("brace", "arm", P([(-0.02, 5.26), (0.02, 5.26), (0.016, 5.76), (-0.016, 5.76)]), "black", z=7)
        a.fr("head", "head", G([(-0.15, 5.79), (-0.115, 5.85, "s"), (0, 5.88, "s"), (0.115, 5.85, "s"), (0.15, 5.79), (0.1, 5.746, "s"), (0, 5.736, "s"), (-0.1, 5.746, "s")]), "white", z=8)
        a.fr("head-shade", "head", G([(-0.15, 5.79), (0, 5.808, "s"), (0.15, 5.79), (0.1, 5.746, "s"), (0, 5.736, "s"), (-0.1, 5.746, "s")]), "black", role="texture", z=9)
        a.fr("head-lens", "head", K([(-0.09, 5.772), (0, 5.765), (0.09, 5.772)], 0.022, peak=0.5), "white", role="texture", z=10)
        a.pl("slab", "foundation", P(SQUARE), "white", z=1)
        a.pl("slab-shade", "foundation", P([(-0.25, -0.25), (0.25, -0.25), (0.25, 0.25), (0.19, 0.19), (0.19, -0.19), (-0.19, -0.19)]), "black", role="texture", z=2)
        a.pl("flare", "pole", E(0, 0, 0.125, 0.125), "black", z=3)
        a.pl("pole", "pole", E(0, 0, 0.085, 0.085), "white", z=4)
        a.pl("pole-shade", "pole", G([(0.085, 0, "s"), (0.06, -0.06, "s"), (0, -0.085, "s"), (0.028, -0.028, "s")]), "black", role="texture", z=5)
        a.pl("cap", "pole", E(0, 0, 0.046, 0.046), "black", z=6)
        a.pl("arm", "arm", P([(0.03, -0.028), (0.75, -0.028), (0.75, 0.028), (0.03, 0.028)]), "black", z=7)
        a.pl("head", "head", G([(0.7, -0.07), (0.76, -0.125, "s"), (1.0, -0.15, "s"), (1.18, -0.12, "s"), (1.225, 0, "s"), (1.18, 0.12, "s"), (1.0, 0.15, "s"), (0.76, 0.125, "s"), (0.7, 0.07)]), "white", z=8)
        a.pl("head-shade", "head", G([(0.7, -0.07), (0.76, -0.125, "s"), (1.0, -0.15, "s"), (1.18, -0.12, "s"), (1.225, 0, "s"), (1.15, -0.065, "s"), (1.0, -0.095, "s"), (0.8, -0.08, "s")]), "black", role="texture", z=9)
    elif scale == "200":
        mast = [(-0.125, 0.12), (0.125, 0.12), (0.085, 0.4), (0.046, 5.94), (0.03, 6.0), (-0.03, 6.0), (-0.046, 5.94), (-0.085, 0.4)]
        for view in ("elevation", "front"):
            a.add(view, "slab", "foundation", P(SLAB), "white", z=1)
            a.add(view, "slab-shade", "foundation", P([(0.17, 0), (0.25, 0), (0.25, 0.12), (0.15, 0.12)]), "black", role="texture", z=2)
            a.add(view, "pole", "pole", P(mast), "white", z=4)
            a.add(view, "pole-shade", "pole", P([(0.01, 0.12), (0.125, 0.12), (0.085, 0.4), (0.046, 5.94), (0.03, 6.0), (0.0, 6.0)]), "black", role="texture", z=5)
        a.el("brace", "arm", P([(0.045, 5.25), (0.085, 5.21), (0.66, 5.77), (0.6, 5.77)]), "black", z=3)
        a.el("arm", "arm", P([(0.03, 5.765), (0.75, 5.77), (0.75, 5.83), (0.03, 5.835)]), "black", z=3)
        a.el("head", "head", P([(0.7, 5.775), (0.76, 5.86), (1.15, 5.865), (1.225, 5.805), (1.18, 5.74), (0.77, 5.736)]), "white", z=7)
        a.el("head-shade", "head", P([(0.7, 5.775), (1.225, 5.805), (1.18, 5.74), (0.77, 5.736)]), "black", role="texture", z=8)
        a.fr("head", "head", P([(-0.15, 5.79), (-0.1, 5.865), (0.1, 5.865), (0.15, 5.79), (0.09, 5.736), (-0.09, 5.736)]), "white", z=8)
        a.fr("head-shade", "head", P([(-0.15, 5.79), (0.15, 5.79), (0.09, 5.736), (-0.09, 5.736)]), "black", role="texture", z=9)
        a.pl("slab", "foundation", P(SQUARE), "white", z=1)
        a.pl("slab-shade", "foundation", P([(-0.25, -0.25), (0.25, -0.25), (0.25, 0.25), (0.18, 0.18), (0.18, -0.18), (-0.18, -0.18)]), "black", role="texture", z=2)
        a.pl("pole", "pole", E(0, 0, 0.125, 0.125), "white", z=4)
        a.pl("pole-shade", "pole", G([(0.125, 0, "s"), (0.088, -0.088, "s"), (0, -0.125, "s"), (0.03, -0.03, "s")]), "black", role="texture", z=5)
        a.pl("arm", "arm", P([(0.03, -0.03), (0.75, -0.03), (0.75, 0.03), (0.03, 0.03)]), "black", z=7)
        a.pl("head", "head", P([(0.7, -0.07), (0.78, -0.15), (1.15, -0.15), (1.225, -0.05), (1.225, 0.05), (1.15, 0.15), (0.78, 0.15), (0.7, 0.07)]), "white", z=8)
        a.pl("head-shade", "head", P([(0.7, -0.07), (0.78, -0.15), (1.15, -0.15), (1.225, -0.05), (1.225, 0.05), (1.13, -0.06), (0.8, -0.075)]), "black", role="texture", z=9)
    else:
        for view in ("elevation", "front"):
            a.add(view, "slab", "foundation", P(SLAB), "white", z=1)
            a.add(view, "slab-shade", "foundation", P([(0.13, 0), (0.25, 0), (0.25, 0.12), (0.13, 0.12)]), "black", role="texture", z=2)
            a.add(view, "pole", "pole", P([(-0.085, 0.12), (0.085, 0.12), (0.04, 6.0), (-0.04, 6.0)]), "black", z=4)
        a.el("arm", "arm", P([(0, 5.76), (0.75, 5.77), (0.75, 5.84), (0, 5.84)]), "black", z=3)
        a.el("head", "head", P([(0.7, 5.775), (0.78, 5.87), (1.15, 5.87), (1.225, 5.8), (1.16, 5.735), (0.76, 5.735)]), "white", z=7)
        a.fr("head", "head", P([(-0.15, 5.79), (-0.1, 5.87), (0.1, 5.87), (0.15, 5.79), (0.09, 5.735), (-0.09, 5.735)]), "white", z=8)
        a.pl("slab", "foundation", P(SQUARE), "white", z=1)
        a.pl("slab-shade", "foundation", P([(-0.25, -0.25), (0.25, -0.25), (0.25, 0.25), (0.13, 0.13), (0.13, -0.13), (-0.13, -0.13)]), "black", role="texture", z=2)
        a.pl("pole", "pole", E(0, 0, 0.085, 0.085), "black", z=4)
        a.pl("arm", "arm", P([(0, -0.03), (0.75, -0.03), (0.75, 0.03), (0, 0.03)]), "black", z=7)
        a.pl("head", "head", P([(0.7, -0.07), (0.78, -0.15), (1.15, -0.15), (1.225, -0.05), (1.225, 0.05), (1.15, 0.15), (0.78, 0.15), (0.7, 0.07)]), "white", z=8)


def model(m, scale):
    proud = {"100": 0.006, "200": 0.012, "500": 0}[scale]
    m.material = "concrete"
    m.box("slab", "foundation", "white", (0, 0.06, 0), (0.5, 0.12, 0.5))
    if scale != "500":
        m.box("slab-shade-front", "foundation", "black", (0.25 - proud / 4, 0.06, 0), (proud, 0.12, 0.5), role="texture", flags=["texture"])
        m.box("slab-shade-side", "foundation", "black", (0, 0.06, 0.25 - proud / 4), (0.5, 0.12, proud), role="texture", flags=["texture"])
    m.material = "galv-steel"
    if scale == "100":
        octagon = [(0.125 * math.cos(math.radians(22.5 + 45 * i)), 0.125 * math.sin(math.radians(22.5 + 45 * i))) for i in range(8)]
        m.ext("flare", "pole", "black", "top", octagon, 0.12, 0.36, taper=(1, 0.68))
        m.rev("mast", "pole", "white", (0, 0.32, 0), (0, 1, 0), [(0, 0), (0, 0.085), (5.63, 0.046), (5.63, 0)])
        m.rev("mast-shade", "pole", "black", (0, 0.32, 0), (0, 1, 0), [(0, 0), (0, 0.089), (5.63, 0.05), (5.63, 0)], sweep=math.radians(90), rot=[("y", -90)], role="texture", flags=["texture"])
        m.rev("collar", "pole", "black", (0, 5.19, 0), (0, 1, 0), [(0, 0), (0, 0.07), (0.13, 0.068), (0.13, 0)])
        m.rev("cap", "pole", "black", (0, 5.92, 0), (0, 1, 0), [(0, 0), (0, 0.054), (0.08, 0.04), (0.08, 0)])
        m.box("arm", "arm", "black", (0.39, 5.8, 0), (0.72, 0.065, 0.056))
        m.ext("brace", "arm", "black", "side", [(0.05, 5.24), (0.085, 5.21), (0.66, 5.77), (0.6, 5.77)], -0.02, 0.02)
        m.material = "aluminium-anodised"
        m.loft("head-shell", "head", "white", "x", [(0.7, 5.812, 0, 0.03, 0.07), (0.8, 5.83, 0, 0.05, 0.14), (1.15, 5.824, 0, 0.038, 0.13), (1.225, 5.808, 0, 0.012, 0.035)], exponent=3)
        m.loft("head-underside", "head", "black", "x", [(0.705, 5.79, 0, 0.022, 0.068), (0.8, 5.781, 0, 0.042, 0.138), (1.15, 5.784, 0, 0.036, 0.128), (1.22, 5.8, 0, 0.011, 0.033)], exponent=3)
        m.material = "polycarbonate"
        m.ball("head-lens", "head", "white", (0.98, 5.746, 0), (0.17, 0.012, 0.085), role="glazing")
    elif scale == "200":
        m.rev("mast", "pole", "white", (0, 0.12, 0), (0, 1, 0), [(0, 0), (0, 0.125), (0.28, 0.085), (5.82, 0.046), (5.88, 0.03), (5.88, 0)])
        m.rev("mast-shade", "pole", "black", (0, 0.12, 0), (0, 1, 0), [(0, 0), (0, 0.133), (0.28, 0.093), (5.82, 0.054), (5.87, 0.036), (5.87, 0)], sweep=math.radians(90), rot=[("y", -90)], role="texture", flags=["texture"])
        m.box("arm", "arm", "black", (0.39, 5.8, 0), (0.72, 0.065, 0.06))
        m.ext("brace", "arm", "black", "side", [(0.045, 5.25), (0.085, 5.21), (0.66, 5.77), (0.6, 5.77)], -0.02, 0.02)
        m.material = "aluminium-anodised"
        m.loft("head-shell", "head", "white", "x", [(0.7, 5.815, 0, 0.035, 0.07), (0.95, 5.825, 0, 0.04, 0.15), (1.225, 5.812, 0, 0.012, 0.05)], exponent=4)
        m.loft("head-underside", "head", "black", "x", [(0.705, 5.785, 0, 0.03, 0.068), (0.95, 5.778, 0, 0.042, 0.148), (1.22, 5.795, 0, 0.012, 0.048)], exponent=4)
    else:
        m.rev("mast", "pole", "black", (0, 0.12, 0), (0, 1, 0), [(0, 0), (0, 0.085), (5.88, 0.04), (5.88, 0)])
        m.box("arm", "arm", "black", (0.375, 5.8, 0), (0.75, 0.08, 0.06))
        m.material = "aluminium-anodised"
        m.loft("head", "head", "white", "x", [(0.7, 5.8, 0, 0.04, 0.07), (0.95, 5.8025, 0, 0.0675, 0.15), (1.225, 5.8, 0, 0.02, 0.05)], exponent=4)
