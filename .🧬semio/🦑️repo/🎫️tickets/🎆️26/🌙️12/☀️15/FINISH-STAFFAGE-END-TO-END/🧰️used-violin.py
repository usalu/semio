"""🎻️ used-violin at 1:500: the realistic drawing and the five styled drawings, every number typed by hand for this asset.
Rest-pose metres: side elevation (ahead x, up y), front (left z, up y), plan (ahead x, left z). `python3 <this> [write]`."""
import importlib.util
import os

_s = importlib.util.spec_from_file_location("b08_sheet", os.path.dirname(os.path.abspath(__file__)) + "/🧰️b08_sheet.py")
sheet = importlib.util.module_from_spec(_s)
_s.loader.exec_module(sheet)
kit, T2 = sheet.kit, sheet.T2
P, E, W, C = kit.P, kit.E, kit.W, kit.C
PENS = {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}


def R(x0, x1, y0, y1):
    return [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]


SOL = kit.SOL
CASE = [[0, -0.1225], [0.8, -0.1225], [0.8, 0.1225], [0, 0.1225]]
BED = [[0.006, -0.1165], [0.794, -0.1165], [0.794, 0.1165], [0.006, 0.1165]]
LID = [[0, 0], [0.245, 0], [0.245, 0.039], [0, 0.039]]  # as deep as the lid walls; the 6 mm top board is left to the pen
# body and neck of the violin as one outline (u along the instrument from the end button, w across), 16 points
VIOLIN = [[0.013, -0.064], [0.062, -0.1015], [0.115, -0.0985], [0.18, -0.056], [0.25, -0.082], [0.315, -0.079], [0.337, -0.0375], [0.593, -0.0375],
          [0.593, 0.0375], [0.337, 0.0375], [0.315, 0.079], [0.25, 0.082], [0.18, 0.056], [0.115, 0.0985], [0.062, 0.1015], [0.013, 0.064]]
BOW = [[0, 0.0195], [0.725, 0.01525], [0.725, 0.02075], [0, 0.0281]]
STRAP = [[0.01556, -0.010904], [0.37, 0.494892], [0.72444, -0.010904], [0.75556, 0.010904], [0.37, 0.561108], [-0.01556, 0.010904]]
# paper order of the seven solids per view: (elevation from the right, front, plan)
ORDER = {"lid": (1, 4, 2), "bow": (1.5, 4.5, 2.5), "violin": (2, 2, 4), "case": (3, 3, 1), "lining": (2.5, 2.5, 1.5), "strap": (5, 5, 0.5)}


def real(b):
    def view(i):
        z = lambda k: ORDER[k][i]
        return [
            SOL("lid", "lid", z("lid"), 0.2, LID, "u", 0, 0.8, region="case-cover", material="covered-plywood"),
            SOL("bow", "bow", z("bow"), 0.3, BOW, "w", 0.168532, 0.177132, region="bow", material="brazilwood"),
            SOL("violin", "violin", z("violin"), 0.45, VIOLIN, "v", -0.0455, 0.0295, regions=["violin-back", "violin-top", "violin-neck", "worn-varnish", "fingerboard-fittings", "chinrest", "bridge", "strings"], material="maple-flamed"),
            SOL("lining", "case", z("lining"), 0.32, BED, "v", -0.074, -0.066, region="case-lining", material="velvet-lining"),
            SOL("case", "case", z("case"), 0.18, CASE, "v", -0.08, 0, regions=["case-cover", "case-hardware"], material="covered-plywood"),
            SOL("strap", "strap", z("strap"), 0.15, STRAP, "w", -0.132, -0.129, region="strap", material="pp-webbing"),
        ]
    g = {"elevation": view(0), "front": view(1), "plan": view(2)}
    d = {
        "silhouette": T2("Side, 1.6 mm by 0.65 mm on paper: the open case as a low bar with its lid standing behind it, the bow a line in the lid and the violin a rim above the tray, the strap a line in front on the ground. Front, 1.8 mm by 0.65 mm: tray, standing lid and the strap running out to the right of the case. Plan, 1.6 mm by 1.8 mm: the violin as a waisted outline with its neck in the lined tray, the lid a strip behind, the strap a V on the floor.", "Seite, 1,6 mm auf 0,65 mm auf Papier: der offene Koffer als niedriger Balken, dahinter stehend sein Deckel, der Bogen eine Linie im Deckel und die Geige ein Rand über der Wanne, der Gurt eine Linie davor am Boden. Vorderansicht, 1,8 mm auf 0,65 mm: Wanne, stehender Deckel und der Gurt, der rechts vom Koffer ausläuft. Grundriss, 1,6 mm auf 1,8 mm: die Geige als taillierter Umriss mit Hals in der gefütterten Wanne, der Deckel ein Streifen dahinter, der Gurt ein V auf dem Boden."),
        "retained": T2("Case 0.8 x 0.245 m and 80 mm deep, lid 245 mm high leaning 8 degrees, violin 0.58 m long with its waist of 112 mm and bouts of 203 and 164 mm, bow 0.725 m, the strap loop reaching 0.56 m out.", "Koffer 0,8 x 0,245 m und 80 mm tief, Deckel 245 mm hoch und 8 Grad geneigt, Geige 0,58 m lang mit Taille von 112 mm und Bügen von 203 und 164 mm, Bogen 0,725 m, die Gurtschlaufe 0,56 m ausgreifend."),
        "merged": T2("Shell walls and bottom are one tray, the lid is one slab as deep as its walls (39 mm), its 6 mm top board left to the pen; violin body, neck, fingerboard, chinrest, bridge and strings one outline of 16 points and 75 mm height; stick and hair one bow; hooks join the strap.", "Wannenwände und Boden sind eine Wanne, der Deckel ist eine Platte so tief wie seine Wände (39 mm), seine 6 mm starke Deckplatte bleibt dem Stift überlassen; Geigenkorpus, Hals, Griffbrett, Kinnhalter, Steg und Saiten ein Umriss aus 16 Punkten und 75 mm Höhe; Stange und Haar ein Bogen; die Haken gehen im Gurt auf."),
        "omitted": T2("Scroll and pegs, f-holes, the worn patches, the accessory compartment, latches and hinges, the lid lining.", "Schnecke und Wirbel, F-Löcher, die abgegriffenen Stellen, das Zubehörfach, Schlösser und Scharniere, das Deckelfutter."),
        "thinElements": T2("The bow of 9 mm (0.02 mm), the strap of 3 mm webbing and 38 mm width (0.08 mm) and the violin rim of 9 mm above the tray print as the 0.2 mm body line.", "Der Bogen von 9 mm (0,02 mm), der Gurt aus 3 mm Gewebe und 38 mm Breite (0,08 mm) und der Geigenrand von 9 mm über der Wanne drucken als Körperlinie von 0,2 mm."),
        "hatching": T2("None.", "Keine."),
        "styles": T2("Case 0.18, lid 0.2, lining 0.32, violin 0.45, bow 0.3, strap 0.15; one body pen of 0.2 mm.", "Koffer 0,18, Deckel 0,2, Futter 0,32, Geige 0,45, Bogen 0,3, Gurt 0,15; ein Körperstift von 0,2 mm."),
        "overlays": T2("Six extruded solids serve the three views; the violin outline lists its eight merged regions, the case the hardware; lid and strap are solids because their bones are twisted.", "Sechs extrudierte Körper bedienen die drei Ansichten; der Geigenumriss führt seine acht zusammengeführten Regionen, der Koffer die Beschläge; Deckel und Gurt sind Körper, weil ihre Knochen verdreht sind."),
    }
    return sheet.representation({"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, g, d)


# the violin from above, typed in world metres (x ahead, z left): end button at the left, neck to the right, 16 points
VPLAN = [[-0.28, -0.06], [-0.231, -0.1], [-0.178, -0.097], [-0.113, -0.056], [-0.043, -0.08], [0.022, -0.077], [0.05, -0.03], [0.294, -0.02],
         [0.294, 0.02], [0.05, 0.03], [0.022, 0.077], [-0.043, 0.08], [-0.113, 0.056], [-0.178, 0.097], [-0.231, 0.1], [-0.28, 0.06]]


def styled(b):
    out = {}
    strap = lambda g, tone, swatch: g.solid("strap", "strap", (9, 9, 0.5), tone, swatch, STRAP, "w", -0.132, -0.129)
    # ---- goofy, "the confetti": a sunflower violin in a grey case with grass velvet, an ink sling
    g = sheet.Draw(b, pen=0.04)
    g.mass("shell", "case", 0.4, "shade", (-0.399, 0.399), (0, 0.078), (-0.123, 0.123), "ccc")
    g.mass("velvet", "case", 0.6, "grass", (-0.382, 0.382), (0.075, 0.083), (-0.11, 0.11), "--c")
    g.mass("open-lid", "lid", 0.4, "shade", (-0.398, 0.398), (0.08, 0.33), (0.128, 0.176), "ccc")
    g.mass("lid-velvet", "lid", 0.6, "grass", (-0.378, 0.378), (0.093, 0.315), (0.12, 0.136), "c--")
    g.mass("violin", "violin", 0.85, "sunflower", (-0.29, 0.305), (0.08, 0.169), (-0.105, 0.105), "ee-", lift=(-2, 0, 0))
    g.mass("violin-body", "violin", 0.85, "sunflower", (-0.29, 0.06), (0.08, 0.169), (-0.105, 0.105), "--e")
    g.mass("scroll", "violin", 0.85, "sunflower", (0.245, 0.305), (0.1, 0.16), (-0.03, 0.03), "--e")
    g.mass("fingerboard", "violin", 0.1, "ink", (-0.104, 0.255), (0.117, 0.161), (-0.022, 0.022), "--c", lift=(0, 0, 0.3))
    g.mass("rosin", "case", 0.5, "cherry", (0.286, 0.342), (0.081, 0.109), (0.033, 0.083), "--e")
    g.mass("bow", "bow", 0.4, "shade", (-0.387, 0.387), (0.26, 0.286), (0.099, 0.127), "cec", lift=(0.5, 0, 0))
    strap(g, 0.1, "ink")
    out["goofy"] = g.done(
        T2("A fat sunflower violin in a grey case lined with grass green, a cherry rosin beside it and an ink sling thrown on the floor.", "Eine dicke sonnengelbe Geige in einem grauen, grasgrün gefütterten Koffer, daneben ein kirschrotes Kolophonium und ein tintenschwarzer Gurt auf dem Boden."),
        T2("Extents of the styled body: the violin swells to 169 mm above the floor; pen of 0.04 mm.", "Maße des Stilkörpers: die Geige schwillt auf 169 mm über dem Boden an; Stift von 0,04 mm."),
        T2("Capsules and ellipses, one per part; the six sling segments are the one extruded V of the strap.", "Kapseln und Ellipsen, eine je Teil; die sechs Gurtsegmente sind das eine extrudierte V des Gurts."),
        T2("Bridge, strings, bow hair.", "Steg, Saiten, Bogenhaar."),
    )
    # ---- aquarell: sepia case and lid, pale blue velvet, the violin a pale sienna wash with one full drop
    g = sheet.Draw(b)
    g.mass("case-tray", "case", 0.4, "sepia", (-0.4, 0.4), (0, 0.079), (-0.123, 0.122), "www", sway=(4, 2, 5, 3, 2, 4, 3, 5))
    g.mass("blue-bed", "case", 0.85, "ultramarine-pale", (-0.394, 0.394), (0.012, 0.02), (-0.114, 0.114), "--w", sway=(5, 3, 6, 4, 3, 5, 4, 6))
    g.mass("oblong-lid", "lid", 0.4, "sepia", (-0.4, 0.4), (0.08, 0.33), (0.115, 0.2), "www", sway=(5, 2, 6, 4, 3, 5, 4, 6))
    g.mass("velvet-lid", "lid", 0.85, "ultramarine-pale", (-0.392, 0.392), (0.088, 0.321), (0.112, 0.171), "w--", sway=(8, 4, 9, 6, 5, 8, 6, 9))
    g.wash("plan", "violin", "violin", 6, 0.8, "burnt-sienna-pale", VPLAN)
    g.mass("brazilwood", "bow", 0.8, "burnt-sienna-pale", (-0.375, 0.355), (0.281, 0.302), (0.17, 0.18), "w-w", lift=(0.5, 0, 0), sway=(1, 0, 1, 1, 0, 1, 1, 0))
    g.mass("sienna-drop", "violin", 0.5, "burnt-sienna", (-0.25, -0.17), (0.03, 0.08), (-0.08, -0.02), "--w", role="texture", lift=(0, 0, 3), sway=(2, 1, 2, 1, 2, 1, 2, 1))
    g.mass("blue-drop", "lid", 0.45, "ultramarine", (0.2, 0.33), (0.1, 0.17), (0.112, 0.13), "w--", role="texture", lift=(1, 0, 0), sway=(3, 2, 3, 2, 3, 2, 3, 2))
    strap(g, 0.77, "neutral-tint")
    g.dash("case", (0.1, 0.5), -0.3, (-0.2, 0.15))
    out["aquarell"] = g.done(
        T2("A sepia case open on the floor, pale blue inside, the violin a pale sienna wash with one drop of full sienna on its lower bout.", "Ein sepiafarbener Koffer offen am Boden, innen blassblau, die Geige eine blasse Sienalasur mit einem Tropfen voller Siena am unteren Bug."),
        T2("Envelope of the styled body; the violin is brushed through 16 points from above; washes pulled in by 0 to 9 mm.", "Hülle des Stilkörpers; die Geige ist von oben durch 16 Punkte gepinselt; Lasuren um 0 bis 9 mm eingezogen."),
        T2("Ribs, spruce top, fingerboard and tailpiece are one violin wash; the drop sits on the violin from above and on the lid velvet from the side.", "Zargen, Fichtendecke, Griffbrett und Saitenhalter sind eine Geigenlasur; der Tropfen sitzt von oben auf der Geige und von der Seite auf dem Deckelsamt."),
        T2("Strings, bow hair, pencil.", "Saiten, Bogenhaar, Bleistift."),
    )
    # ---- manga, "the sign": a black case with a toned bed, a white lid, the white violin with its black board, black bow and strap
    g = sheet.Draw(b)
    g.mass("rails", "case", 0.04, "black", (-0.4, 0.4), (0, 0.081), (-0.123, 0.123), "rrr")
    g.mass("bed", "case", 0.8, "tone-light", (-0.39, 0.39), (0.008, 0.02), (-0.113, 0.113), "--r")
    g.mass("lid", "lid", 0.97, "white", (-0.4, 0.4), (0.08, 0.33), (0.118, 0.201), "rrr")
    g.poly("plan", "violin", "violin", 6, 0.97, "white", VPLAN)
    g.mass("board", "violin", 0.04, "black", (-0.279, 0.247), (0.072, 0.107), (-0.02, 0.02), "--r", lift=(0, 0, 2))
    g.mass("bow-hair", "bow", 0.04, "black", (-0.375, 0.375), (0.255, 0.283), (0.162, 0.181), "r-r", lift=(0.5, 0, 0))
    strap(g, 0.04, "black")
    out["manga"] = g.done(
        T2("A black case bar under a white lid crossed by the black bow; from above the white violin with its black fingerboard on a toned bed.", "Ein schwarzer Kofferbalken unter einem weißen Deckel, den der schwarze Bogen kreuzt; von oben die weiße Geige mit schwarzem Griffbrett auf gerastertem Bett."),
        T2("Extents of the styled body, true widths; the violin a sharp outline of 16 corners.", "Maße des Stilkörpers, wahre Breiten; die Geige ein scharfer Umriss mit 16 Ecken."),
        T2("Rails and ends are one black case; stick, hair and frog one black bow; board, tail and strings one black bar.", "Leisten und Enden sind ein schwarzer Koffer; Stange, Haar und Frosch ein schwarzer Bogen; Griffbrett, Saitenhalter und Saiten ein schwarzer Balken."),
        T2("Scroll, bridge, the black lid edges, glints.", "Schnecke, Steg, die schwarzen Deckelkanten, Glanzlichter."),
    )
    # ---- futuristic, "the glyph": navy case plate, holo lid slab, the violin as three plates with a cyan bridge
    g = sheet.Draw(b, pen=0.07)
    g.mass("case", "case", 0.26, "hull", (-0.4, 0.4), (0, 0.08), (-0.152, 0.131), "hhh", cut=0.02)
    g.mass("lid", "lid", 0.6, "holo", (-0.408, 0.392), (0.065, 0.316), (0.124, 0.23), "hhh", cut=0.02)
    g.mass("violin-body", "violin", 0.4, "hull-lift", (-0.293, 0.063), (0.015, 0.095), (-0.103, 0.103), "--h", cut=0.04)
    g.mass("fingerboard", "violin", 0.14, "hull-deep", (-0.08, 0.236), (0.08, 0.103), (-0.019, 0.019), "r-r", lift=(-2, 0, 0.3))
    g.mass("scroll", "violin", 0.6, "holo", (0.231, 0.3), (0.071, 0.108), (-0.032, 0.032), "--h", cut=0.012)
    g.mass("bridge", "violin", 0.8, "cyan", (-0.141, -0.128), (0.08, 0.107), (-0.038, 0.038), "r-r", lift=(-1.9, 0, 0.5))
    g.mass("bow", "bow", 0.4, "hull-lift", (-0.375, 0.375), (0.26, 0.285), (0.16, 0.185), "r-r", lift=(0.5, 0, 0))
    strap(g, 0.14, "hull-deep")
    out["futuristic"] = g.done(
        T2("A chamfered navy case under a holo lid slab; the violin a lifted plate with a deep fingerboard, a holo scroll and the cyan bridge as its one light.", "Ein gefaster marineblauer Koffer unter einer Holo-Deckelplatte; die Geige eine aufgehellte Platte mit tiefem Griffbrett, Holo-Schnecke und dem cyanfarbenen Steg als einzigem Licht."),
        T2("Extents of the styled body (the lid reaches 30 mm further back than the realistic one); chamfers of 12 to 40 mm; pen of 0.07 mm.", "Maße des Stilkörpers (der Deckel reicht 30 mm weiter nach hinten als der realistische); Fasen von 12 bis 40 mm; Stift von 0,07 mm."),
        T2("One plate per module, all of role body; the violin body is drawn lifted from above so it reads on the hull of the case.", "Eine Platte je Modul, alle in der Rolle Körper; der Geigenkorpus ist von oben aufgehellt gezeichnet, damit er sich vom Rumpf des Koffers abhebt."),
        T2("Bow segments, seams, scanlines.", "Bogensegmente, Fugen, Zeilenschraffur."),
    )
    # ---- retro, "the pictogram": orange case, teal lid with mustard velvet, a mustard violin with a brown-black board
    g = sheet.Draw(b, pen=0.002)
    g.mass("case", "case", 0.5, "burnt-orange-flat", (-0.4, 0.4), (0, 0.08), (-0.122, 0.122), "rrr")
    g.mass("velvet-bed", "case", 0.4, "teal-flat", (-0.388, 0.388), (0.013, 0.022), (-0.114, 0.114), "--r")
    g.mass("lid-shell", "lid", 0.4, "teal-flat", (-0.4, 0.4), (0.074, 0.317), (0.159, 0.2), "rrr")
    g.mass("lid-velvet", "lid", 0.68, "mustard-flat", (-0.386, 0.386), (0.087, 0.307), (0.155, 0.189), "r--")
    g.poly("plan", "spruce-top", "violin", 6, 0.68, "mustard-flat", VPLAN)
    g.mass("ebony-board", "violin", 0.15, "brown-black", (-0.2, 0.257), (0.054, 0.089), (-0.02, 0.02), "--r", lift=(0, 0, 2))
    g.mass("brazilwood", "bow", 0.5, "burnt-orange-flat", (-0.371, 0.349), (0.279, 0.3), (0.171, 0.181), "r-r", lift=(0.5, 0, 0))
    strap(g, 0.15, "brown-black")
    out["retro"] = g.done(
        T2("An orange case with a teal bed, a teal lid lined in mustard, the mustard violin cut out with a brown-black fingerboard, an orange bow and a brown-black strap.", "Ein oranger Koffer mit petrolfarbenem Bett, ein petrolfarbener, senfgelb gefütterter Deckel, die senfgelbe Geige ausgeschnitten mit braunschwarzem Griffbrett, ein oranger Bogen und ein braunschwarzer Gurt."),
        T2("Extents of the styled body; hairline pen of 0.002 mm as in this rendition.", "Maße des Stilkörpers; Haarstrich von 0,002 mm wie in dieser Wiedergabe."),
        T2("Straight cuts; ribs, top, pegbox and scroll are one mustard cut of 16 corners.", "Gerade Schnitte; Zargen, Decke, Wirbelkasten und Schnecke sind ein senfgelber Schnitt mit 16 Ecken."),
        T2("Pegs, bridge, strings, horsehair, frog.", "Wirbel, Steg, Saiten, Rosshaar, Frosch."),
    )
    return out


if __name__ == "__main__":
    sheet.run("used-violin", real, styled)
