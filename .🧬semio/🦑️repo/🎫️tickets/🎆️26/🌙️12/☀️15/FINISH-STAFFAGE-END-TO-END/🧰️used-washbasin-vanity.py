"""🚰️ used-washbasin-vanity at 1:500: the realistic drawing and the five styled drawings, every number typed by hand for this asset.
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


def real(b):
    pal = {"region": "pallet", "material": "pallet-spruce"}
    mir = {"regions": ["mirror-carcass", "mirror-doors"], "material": "melamine-chipboard"}
    lig = {"region": "light-bar", "material": "opal-acrylic"}
    van = {"region": "vanity-carcass", "material": "melamine-chipboard"}
    dra = {"region": "drawer", "material": "mdf-gloss"}
    bas = {"region": "basin", "material": "vitreous-china"}
    tap = {"region": "tap", "material": "chrome-brass"}
    g = {
        "elevation": [
            P(b, "elevation", "pallet", "pallet", 1, 0.6, R(-0.6, 0.6, 0, 0.144), **pal),
            P(b, "elevation", "mirror", "mirror", 1.2, 0.82, R(-0.4, -0.252, 0.144, 0.829), **mir),
            P(b, "elevation", "light-bar", "mirror", 1.3, 0.85, R(-0.4, -0.23, 0.829, 0.904), **lig),
            P(b, "elevation", "vanity", "vanity", 1.6, 0.8, R(-0.16, 0.299, 0.144, 0.644), **van),
            P(b, "elevation", "drawer", "vanity", 2.1, 0.9, R(0.269, 0.299, 0.147, 0.642), **dra),
            P(b, "elevation", "basin", "basin", 2.4, 0.92, R(-0.16, 0.32, 0.639, 0.714), **bas),
            P(b, "elevation", "tap", "basin", 2.6, 0.55, R(-0.1275, -0.0525, 0.714, 0.834), **tap),
        ],
        "front": [
            P(b, "front", "pallet", "pallet", 1, 0.6, R(-0.4, 0.4, 0, 0.144), **pal),
            P(b, "front", "mirror", "mirror", 1.2, 0.82, R(-0.3, 0.3, 0.144, 0.829), **mir),
            P(b, "front", "light-bar", "mirror", 1.3, 0.85, R(-0.3, 0.3, 0.829, 0.904), **lig),
            P(b, "front", "tap", "basin", 1.5, 0.55, R(-0.0375, 0.0375, 0.714, 0.834), **tap),
            P(b, "front", "vanity", "vanity", 1.6, 0.8, R(-0.29, 0.29, 0.144, 0.644), **van),
            P(b, "front", "drawer", "vanity", 2.1, 0.9, R(-0.29, 0.29, 0.147, 0.642), **dra),
            P(b, "front", "basin", "basin", 2.4, 0.92, R(-0.3, 0.3, 0.639, 0.714), **bas),
        ],
        "plan": [
            P(b, "plan", "pallet", "pallet", 1, 0.6, R(-0.6, 0.6, -0.4, 0.4), **pal),
            P(b, "plan", "vanity", "vanity", 1.6, 0.8, R(-0.16, 0.299, -0.29, 0.29), **van),
            P(b, "plan", "drawer", "vanity", 1.7, 0.9, R(0.269, 0.299, -0.29, 0.29), **dra),
            P(b, "plan", "mirror", "mirror", 1.8, 0.82, R(-0.4, -0.252, -0.3, 0.3), **mir),
            P(b, "plan", "light-bar", "mirror", 2.0, 0.85, R(-0.4, -0.23, -0.3, 0.3), **lig),
            P(b, "plan", "basin", "basin", 2.4, 0.92, R(-0.16, 0.32, -0.3, 0.3), **bas),
            E(b, "plan", "bowl", "basin", 2.5, 0.86, 0.11, 0, 0.131, 0.179, **bas),
            P(b, "plan", "tap", "basin", 2.6, 0.55, R(-0.1275, -0.0525, -0.0375, 0.0375), **tap),
        ],
    }
    d = {
        "silhouette": T2("Side, 2.4 mm by 1.8 mm on paper: the pallet as a base bar, on it the tall narrow mirror cabinet under its light bar at the back and the vanity block under the basin slab with the tap post ahead of it. Front, 1.6 mm by 1.8 mm: the vanity with its drawer front under the basin, the mirror cabinet rising behind. Plan, 2.4 mm by 1.6 mm: the pallet, the basin slab with its oval bowl and the tap, the cabinet as a bar behind.", "Seite, 2,4 mm auf 1,8 mm auf Papier: die Palette als Sockelbalken, darauf hinten der hohe schmale Spiegelschrank unter seiner Leuchte und davor der Waschtischblock unter der Beckenplatte mit dem Armaturpfosten. Vorderansicht, 1,6 mm auf 1,8 mm: der Waschtisch mit seiner Schubladenfront unter dem Becken, dahinter aufragend der Spiegelschrank. Grundriss, 2,4 mm auf 1,6 mm: die Palette, die Beckenplatte mit ovaler Mulde und Armatur, der Schrank als Balken dahinter."),
        "retained": T2("Pallet 1.2 x 0.8 m and 144 mm high, total height 0.904 m, cabinet 0.6 m wide and 148 mm deep, vanity 0.58 m wide, basin 0.6 x 0.48 m, the oval bowl, the drawer front, which rides with the vanity bone because the 1:500 body keeps no drawer solid.", "Palette 1,2 x 0,8 m und 144 mm hoch, Gesamthöhe 0,904 m, Schrank 0,6 m breit und 148 mm tief, Waschtisch 0,58 m breit, Becken 0,6 x 0,48 m, die ovale Mulde, die Schubladenfront am eigenen Knochen (sie folgt dem Knochen des Waschtischs, weil der Körper 1:500 keinen Schubladenkörper führt)."),
        "merged": T2("Pallet boards and blocks are one slab; mirror carcass and doors one block; vanity carcass, back and drawer box one block; deck and apron of the basin one slab; spout and lever one tap post.", "Palettenbretter und Klötze sind eine Platte; Spiegelkorpus und Türen ein Block; Waschtischkorpus, Rückwand und Schubkasten ein Block; Deck und Schürze des Beckens eine Platte; Auslauf und Hebel ein Armaturpfosten."),
        "omitted": T2("Board joints, door joint, handles, overflow, waste, hinges and the end caps of the light bar.", "Brettfugen, Türfuge, Griffe, Überlauf, Ablauf, Scharniere und die Endkappen der Leuchte."),
        "thinElements": T2("The drawer front of 30 mm (0.06 mm) and the tap post of 75 mm (0.15 mm) print with the 0.2 mm body line; the light bar is drawn 75 mm high as the body keeps it.", "Die Schubladenfront von 30 mm (0,06 mm) und der Armaturpfosten von 75 mm (0,15 mm) drucken mit der Körperlinie von 0,2 mm; die Leuchte ist 75 mm hoch gezeichnet, wie der Körper sie führt."),
        "hatching": T2("None.", "Keine."),
        "styles": T2("Pallet 0.6, cabinet 0.82, light bar 0.85, vanity 0.8, drawer front 0.9, basin 0.92, bowl 0.86, tap 0.55; one body pen of 0.2 mm.", "Palette 0,6, Schrank 0,82, Leuchte 0,85, Waschtisch 0,8, Schubladenfront 0,9, Becken 0,92, Mulde 0,86, Armatur 0,55; ein Körperstift von 0,2 mm."),
        "overlays": T2("Each shape draws its region; the cabinet lists carcass and doors as merged regions; the water is hidden.", "Jede Form zeichnet ihre Region; der Schrank führt Korpus und Türen als zusammengeführte Regionen; das Wasser ist verdeckt."),
    }
    return sheet.representation({"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, g, d)


def styled(b):
    out = {}
    # ---- goofy, "the confetti": cream cabinet, mirror and basin on a sunflower deck, sky drawer and glass
    g = sheet.Draw(b, pen=0.04)
    g.mass("runners", "pallet", 0.4, "shade", (-0.593, 0.593), (0, 0.108), (-0.387, 0.387), "cc-")
    g.mass("deck", "pallet", 0.85, "sunflower", (-0.6, 0.6), (0.108, 0.144), (-0.397, 0.397), "ccc")
    g.mass("mirror-case", "mirror", 0.95, "cream", (-0.437, -0.228), (0.145, 0.827), (-0.291, 0.291), "ccc")
    g.mass("mirror-glass", "mirror", 0.7, "sky", (-0.272, -0.256), (0.165, 0.775), (-0.286, 0.286), "-c-")
    g.mass("vanity", "vanity", 0.95, "cream", (-0.16, 0.29), (0.146, 0.636), (-0.298, 0.298), "ccc")
    g.mass("drawer", "drawer", 0.7, "sky", (0.285, 0.307), (0.174, 0.608), (-0.289, 0.289), "ccc")
    g.mass("pull", "drawer", 0.1, "ink", (0.307, 0.331), (0.517, 0.541), (-0.112, 0.112), "-c-")
    g.mass("china", "basin", 0.95, "cream", (-0.15, 0.314), (0.629, 0.715), (-0.304, 0.304), "ccc")
    g.mass("bowl", "basin", 0.7, "sky", (-0.052, 0.254), (0.703, 0.715), (-0.206, 0.207), "--e")
    g.mass("tap", "basin", 0.95, "cream", (-0.125, -0.04), (0.7, 0.893), (-0.022, 0.022), "ccc")
    g.mass("lever", "lever", 0.7, "sky", (-0.118, -0.049), (0.869, 0.904), (-0.01, 0.01), "cc-", lift=(0.2, 0.2, 0))
    out["goofy"] = g.done(
        T2("A cream cabinet with a sky-blue drawer and a fat basin, its mirror standing behind it, all on a sunflower pallet.", "Ein cremefarbener Schrank mit himmelblauer Schublade und dickem Becken, dahinter stehend sein Spiegel, alles auf einer sonnengelben Palette."),
        T2("Extents of the styled body: 1.2 m by 0.904 m by 0.794 m; pen of 0.04 mm.", "Maße des Stilkörpers: 1,2 m auf 0,904 m auf 0,794 m; Stift von 0,04 mm."),
        T2("Capsules and ellipses only, one per part; the three runners are one capsule.", "Nur Kapseln und Ellipsen, eine je Teil; die drei Kufen sind eine Kapsel."),
        T2("The ink waste, the bar light.", "Der tintenschwarze Ablauf, die Leuchtleiste."),
    )
    # ---- aquarell: reserved paper furniture on an ochre pallet wash, pale blue glass and bowl, one ultramarine drop
    g = sheet.Draw(b)
    g.mass("pallet", "pallet", 0.88, "yellow-ochre-pale", (-0.593, 0.593), (0, 0.144), (-0.4, 0.4), "www", sway=(8, 4, 10, 6, 5, 9, 4, 7))
    g.mass("mirror-carcass", "mirror", 0.96, "paper", (-0.417, -0.275), (0.144, 0.904), (-0.3, 0.3), "www", sway=(4, 2, 5, 3, 4, 2, 3, 5))
    g.mass("mirror-glass", "mirror", 0.85, "ultramarine-pale", (-0.288, -0.282), (0.171, 0.859), (-0.298, 0.298), "-w-", sway=(9, 5, 8, 12, 6, 9, 7, 10))
    g.mass("cabinet", "vanity", 0.96, "paper", (-0.16, 0.298), (0.144, 0.644), (-0.29, 0.29), "www", sway=(5, 3, 6, 4, 3, 5, 4, 6))
    g.mass("porcelain", "basin", 0.96, "paper", (-0.16, 0.32), (0.644, 0.715), (-0.3, 0.3), "www", sway=(3, 1, 3, 2, 1, 3, 2, 2))
    g.mass("basin-interior", "basin", 0.8, "shadow-blue", (-0.048, 0.273), (0.712, 0.716), (-0.221, 0.221), "--w", sway=(8, 5, 9, 6, 7, 5, 8, 6))
    g.mass("mixer", "basin", 0.77, "neutral-tint", (-0.113, -0.04), (0.715, 0.821), (-0.019, 0.019), "ww-", sway=(2, 1, 2, 2, 1, 2, 1, 2))
    g.mass("blue-drop", "vanity", 0.45, "ultramarine", (0.16, 0.28), (0.17, 0.3), (-0.27, -0.13), "ww-", role="texture", lift=(1, 1, 0), sway=(4, 2, 4, 3, 2, 4, 3, 2))
    g.dash("pallet", (0.25, 0.8), -0.25, (-0.55, -0.05))
    out["aquarell"] = g.done(
        T2("White furniture reserved from the paper on an ochre pallet, with one drop of ultramarine low on the cabinet.", "Weiße Möbel, aus dem Papier ausgespart, auf einer ockerfarbenen Palette, mit einem Tropfen Ultramarin unten am Schrank."),
        T2("Envelope of the styled body, 1.19 m by 0.904 m by 0.8 m; washes pulled in by 1 to 12 mm.", "Hülle des Stilkörpers, 1,19 m auf 0,904 m auf 0,8 m; Lasuren um 1 bis 12 mm eingezogen."),
        T2("Pallet one wash; cabinet with drawer, basin and mirror one paper shape each; glass and bowl one pale blue each where they face the eye.", "Palette eine Lasur; Schrank mit Schublade, Becken und Spiegel je eine Papierform; Glas und Mulde je ein blasses Blau, wo sie dem Auge zugewandt sind."),
        T2("Drawer handle, waste, the lever apart from the mixer, pencil.", "Schubladengriff, Ablauf, der Hebel getrennt vom Mischer, Bleistift."),
    )
    # ---- manga, "the sign": white blocks with one black shadow plane on the cabinet, a black lamp and tap
    g = sheet.Draw(b)
    g.mass("runners", "pallet", 0.8, "tone-light", (-0.6, 0.6), (0, 0.021), (-0.4, 0.4), "rr-")
    g.mass("pallet", "pallet", 0.97, "white", (-0.6, 0.6), (0.021, 0.144), (-0.4, 0.4), "rrr")
    g.mass("mirror-back", "mirror", 0.8, "tone-light", (-0.399, -0.264), (0.145, 0.855), (-0.288, 0.288), "rrr")
    g.mass("glass", "mirror", 0.97, "white", (-0.26, -0.255), (0.167, 0.839), (-0.288, 0.288), "-r-")
    g.mass("lamp", "mirror", 0.04, "black", (-0.398, -0.229), (0.849, 0.904), (-0.295, 0.295), "rrr")
    g.mass("vanity", "vanity", 0.97, "white", (-0.159, 0.298), (0.144, 0.643), (-0.292, 0.292), "rrr")
    g.mass("basin", "basin", 0.97, "white", (-0.159, 0.336), (0.583, 0.715), (-0.3, 0.3), "rrr")
    g.mass("tap", "basin", 0.04, "black", (-0.125, -0.045), (0.707, 0.847), (-0.021, 0.021), "rr-")
    g.poly("elevation", "shadow", "vanity", 7.5, 0.04, "black", [[0.12, 0.144], [0.298, 0.144], [0.298, 0.583], [0.2, 0.583]])
    g.poly("front", "shadow", "vanity", 7.5, 0.04, "black", [[0.1, 0.144], [0.292, 0.144], [0.292, 0.583], [0.18, 0.583]])
    out["manga"] = g.done(
        T2("White blocks on a white pallet: cabinet with one black shadow plane, basin slab, a toned mirror with a black lamp, a black tap.", "Weiße Blöcke auf weißer Palette: Schrank mit einer schwarzen Schattenfläche, Beckenplatte, ein gerasterter Spiegel mit schwarzer Lampe, ein schwarzer Hahn."),
        T2("Extents of the styled body, true widths; the shadow plane tapers upwards on the far third of the cabinet.", "Maße des Stilkörpers, wahre Breiten; die Schattenfläche verjüngt sich nach oben im abgewandten Drittel des Schranks."),
        T2("Blocks and deck boards are one white pallet over a toned runner line; drawer front and pull merge into the cabinet; tap and lever one black stroke.", "Klötze und Deckbretter sind eine weiße Palette über einer gerasterten Kufenlinie; Schubladenfront und Griff gehen im Schrank auf; Hahn und Hebel ein schwarzer Strich."),
        T2("Bowl walls, the drawer pull, glints.", "Muldenwände, der Schubladengriff, Glanzlichter."),
    )
    # ---- futuristic, "the glyph": navy cabinet and counter, a holo mirror slab, lifted drawer with the cyan pull
    g = sheet.Draw(b, pen=0.07)
    g.mass("runners", "pallet", 0.14, "hull-deep", (-0.6, 0.6), (0, 0.117), (-0.4, 0.4), "hh-", cut=0.03)
    g.mass("boards", "pallet", 0.4, "hull-lift", (-0.6, 0.6), (0.115, 0.144), (-0.4, 0.4), "rrh", cut=0.03)
    g.mass("mirror", "mirror", 0.6, "holo", (-0.4, -0.23), (0.144, 0.904), (-0.3, 0.3), "hhr", cut=0.03)
    g.mass("cabinet", "vanity", 0.26, "hull", (-0.16, 0.28), (0.144, 0.644), (-0.29, 0.29), "hhr", cut=0.04)
    g.mass("drawer", "drawer", 0.4, "hull-lift", (0.264, 0.317), (0.147, 0.641), (-0.284, 0.284), "rhr", cut=0.03)
    g.mass("pull", "drawer", 0.8, "cyan", (0.307, 0.329), (0.551, 0.577), (-0.164, 0.164), "-r-")
    g.mass("counter", "basin", 0.26, "hull", (-0.16, 0.32), (0.614, 0.669), (-0.3, 0.3), "rrh", cut=0.03)
    g.mass("sink", "basin", 0.6, "holo", (-0.06, 0.25), (0.652, 0.677), (-0.204, 0.204), "--h", cut=0.03)
    g.mass("tap", "basin", 0.4, "hull-lift", (-0.12, -0.017), (0.662, 0.804), (-0.022, 0.022), "rrr")
    g.mass("lever", "lever", 0.8, "cyan", (-0.105, 0), (0.803, 0.819), (-0.012, 0.012), "r--")
    out["futuristic"] = g.done(
        T2("A navy cabinet under a counter plate with a holo sink, a tall holo mirror slab behind and a cyan line of light: the lever from the side, the pull from the front.", "Ein marineblauer Schrank unter einer Deckplatte mit Holo-Mulde, dahinter eine hohe Holo-Spiegelplatte und eine cyanfarbene Lichtlinie: von der Seite der Hebel, von vorn der Griff."),
        T2("Extents of the styled body; chamfers of 30 to 40 mm; pen of 0.07 mm.", "Maße des Stilkörpers; Fasen von 30 bis 40 mm; Stift von 0,07 mm."),
        T2("One plate per module, at most nine per view, all of role body; one cyan plate per view.", "Eine Platte je Modul, höchstens neun je Ansicht, alle in der Rolle Körper; eine cyanfarbene Platte je Ansicht."),
        T2("The single boards and runners, seams, scanlines.", "Die einzelnen Bretter und Kufen, Fugen, Zeilenschraffur."),
    )
    # ---- retro, "the pictogram": cream cabinet with a teal lacquer front, orange mirror case under a mustard light bar, mustard pallet
    g = sheet.Draw(b, pen=0.002)
    g.mass("pallet-skids", "pallet", 0.5, "burnt-orange-flat", (-0.6, 0.6), (0, 0.022), (-0.4, 0.4), "rr-")
    g.mass("pallet-blocks", "pallet", 0.68, "mustard-flat", (-0.6, 0.6), (0.022, 0.144), (-0.4, 0.4), "rrr")
    g.mass("mirror-case", "mirror", 0.5, "burnt-orange-flat", (-0.4, -0.252), (0.144, 0.844), (-0.3, 0.3), "rrr")
    g.mass("mirror-doors", "mirror", 0.4, "teal-flat", (-0.252, -0.244), (0.144, 0.844), (-0.299, 0.299), "-r-")
    g.mass("light-bar", "mirror", 0.68, "mustard-flat", (-0.4, -0.23), (0.844, 0.904), (-0.292, 0.292), "rrr")
    g.mass("vanity", "vanity", 0.93, "cream", (-0.16, 0.28), (0.144, 0.644), (-0.29, 0.29), "rrr")
    g.mass("lacquer-front", "drawer", 0.4, "teal-flat", (0.28, 0.299), (0.147, 0.642), (-0.284, 0.284), "rrr")
    g.mass("handle", "drawer", 0.68, "mustard-flat", (0.299, 0.33), (0.56, 0.59), (-0.13, 0.13), "-r-")
    g.mass("china-deck", "basin", 0.93, "cream", (-0.16, 0.32), (0.644, 0.714), (-0.3, 0.3), "rrr")
    g.mass("mixer", "basin", 0.68, "mustard-flat", (-0.118, -0.06), (0.714, 0.8), (-0.033, 0.033), "rrr")
    g.mass("mixer-lever", "lever", 0.4, "teal-flat", (-0.104, -0.018), (0.798, 0.823), (-0.008, 0.008), "r--")
    out["retro"] = g.done(
        T2("A cream cabinet with a teal lacquer front and a mustard mixer, an orange mirror case with teal doors under a mustard light bar, on a mustard pallet with orange skids.", "Ein cremefarbener Schrank mit petrolfarbener Lackfront und senfgelbem Mischer, ein oranges Spiegelgehäuse mit petrolfarbenen Türen unter senfgelber Leuchtleiste, auf senfgelber Palette mit orangen Kufen."),
        T2("Extents of the styled body; hairline pen of 0.002 mm as in this rendition.", "Maße des Stilkörpers; Haarstrich von 0,002 mm wie in dieser Wiedergabe."),
        T2("Straight cuts, one rectangle per part; blocks and deck of the pallet are one band.", "Gerade Schnitte, ein Rechteck je Teil; Klötze und Deck der Palette sind ein Band."),
        T2("Drawer box, shelves, bowl, waste.", "Schubladenkasten, Fachböden, Mulde, Ablauf."),
    )
    return out


if __name__ == "__main__":
    sheet.run("used-washbasin-vanity", real, styled)
