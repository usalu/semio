"""🚽️ used-wc-pan-cistern at 1:500: the realistic drawing and the five styled drawings, every number typed by hand for this asset.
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
    pal = {"regions": ["pallet", "cardboard"], "material": "spruce-pallet"}
    pan = {"region": "pan", "material": "vitreous-china-pan"}
    cis = {"region": "cistern", "material": "vitreous-china-cistern"}
    lid = {"region": "seat-set", "material": "duroplast-seat"}
    out = {"region": "outlet-cap", "material": "pe-cap"}
    g = {
        "elevation": [
            P(b, "elevation", "pallet", "pallet", 1, 0.65, R(-0.4, 0.4, 0, 0.144), **pal),
            P(b, "elevation", "outlet", "pan", 2, 0.3, R(-0.325, -0.2, 0.271, 0.387), **out),
            P(b, "elevation", "pan", "pan", 2.3, 0.88, [[-0.23, 0.149], [0.21, 0.149], [0.184, 0.367], [0.225, 0.389], [0.288, 0.449], [0.333, 0.509], [0.335, 0.549], [-0.325, 0.549], [-0.325, 0.384], [-0.204, 0.384]], **pan),
            P(b, "elevation", "cistern", "cistern", 4, 0.9, R(-0.3375, -0.1725, 0.549, 0.944), **cis),
            P(b, "elevation", "lid", "lid", 6, 0.86, R(-0.145, 0.333, 0.549, 0.624), **lid),
        ],
        "front": [
            P(b, "front", "pallet", "pallet", 1, 0.65, R(-0.3, 0.3, 0, 0.144), **pal),
            P(b, "front", "cistern", "cistern", 2, 0.9, R(-0.1875, 0.1875, 0.549, 0.944), **cis),
            P(b, "front", "pan", "pan", 2.3, 0.88, [[-0.105, 0.149], [0.105, 0.149], [0.092, 0.384], [0.125, 0.384], [0.125, 0.423], [0.178, 0.509], [0.18, 0.549], [-0.18, 0.549], [-0.178, 0.509], [-0.125, 0.423], [-0.125, 0.384], [-0.092, 0.384]], **pan),
            P(b, "front", "lid", "lid", 6, 0.86, R(-0.174, 0.174, 0.549, 0.624), **lid),
        ],
        "plan": [
            P(b, "plan", "pallet", "pallet", 1, 0.65, R(-0.4, 0.4, -0.3, 0.3), **pal),
            P(b, "plan", "outlet", "pan", 2, 0.3, R(-0.325, -0.2, -0.058, 0.058), **out),
            P(b, "plan", "pan", "pan", 2.3, 0.88, [[-0.325, -0.125], [-0.11, -0.125], [-0.08, -0.13], [0, -0.167], [0.09, -0.18], [0.2, -0.161], [0.29, -0.104], [0.335, 0], [0.29, 0.104], [0.2, 0.161], [0.09, 0.18], [0, 0.167], [-0.08, 0.13], [-0.11, 0.125], [-0.325, 0.125]], **pan),
            P(b, "plan", "cistern", "cistern", 4, 0.9, R(-0.3375, -0.1725, -0.1875, 0.1875), **cis),
            E(b, "plan", "lid", "lid", 6, 0.86, 0.094, 0, 0.239, 0.174, **lid),
        ],
    }
    d = {
        "silhouette": T2("Side, 1.6 mm by 1.9 mm on paper: the pallet as a base bar, on it the pan as one mass of tapered foot and flaring bowl, the lid as a bar on its rim, the cistern as an upright block at the back and the outlet as a dark stub behind the foot. Front, 1.2 mm by 1.9 mm: foot and bowl as a goblet under the lid bar, the cistern above. Plan, 1.6 mm by 1.2 mm: the oval lid ahead of the cistern block on the pallet.", "Seite, 1,6 mm auf 1,9 mm auf Papier: die Palette als Sockelbalken, darauf das Becken als eine Masse aus verjüngtem Fuß und ausladender Schüssel, der Deckel als Balken auf ihrem Rand, der Spülkasten als stehender Block hinten und der Abgang als dunkler Stummel hinter dem Fuß. Vorderansicht, 1,2 mm auf 1,9 mm: Fuß und Schüssel als Kelch unter dem Deckelbalken, darüber der Spülkasten. Grundriss, 1,6 mm auf 1,2 mm: der ovale Deckel vor dem Spülkastenblock auf der Palette."),
        "retained": T2("Pallet 0.8 x 0.6 m and 144 mm high, total height 0.944 m, the pan 0.66 m long with its bowl flaring to 0.36 m, cistern 165 x 375 x 395 mm, the oval lid on its hinge bone.", "Palette 0,8 x 0,6 m und 144 mm hoch, Gesamthöhe 0,944 m, das Becken 0,66 m lang mit auf 0,36 m ausladender Schüssel, Spülkasten 165 x 375 x 395 mm, der ovale Deckel an seinem Scharnierknochen."),
        "merged": T2("Foot, bowl, rear body, neck and deck are one pan mass; seat ring and lid one leaf 75 mm thick; cistern, its lid and the button one block; pallet boards, blocks and the cardboard sheet one slab.", "Fuß, Schüssel, Hinterkörper, Hals und Deck sind eine Beckenmasse; Sitzring und Deckel ein 75 mm dickes Blatt; Spülkasten, sein Deckel und der Drücker ein Block; Palettenbretter, Klötze und der Karton eine Platte."),
        "omitted": T2("Rim, seat buffers, hinges, the button, the pallet gaps and the 5 mm of the cardboard.", "Rand, Sitzpuffer, Scharniere, der Drücker, die Palettenlücken und die 5 mm des Kartons."),
        "thinElements": T2("The lid leaf of 75 mm (0.15 mm) and the outlet of 116 mm (0.23 mm) print with the 0.2 mm body line.", "Das Deckelblatt von 75 mm (0,15 mm) und der Abgang von 116 mm (0,23 mm) drucken mit der Körperlinie von 0,2 mm."),
        "hatching": T2("None.", "Keine."),
        "styles": T2("Pallet 0.65, pan 0.88, cistern 0.9, lid 0.86, outlet 0.3; one body pen of 0.2 mm.", "Palette 0,65, Becken 0,88, Spülkasten 0,9, Deckel 0,86, Abgang 0,3; ein Körperstift von 0,2 mm."),
        "overlays": T2("Each shape draws its region; the pallet lists the cardboard as a merged region, the lid leaf draws the seat set.", "Jede Form zeichnet ihre Region; die Palette führt den Karton als zusammengeführte Region, das Deckelblatt zeichnet die Sitzgarnitur."),
    }
    return sheet.representation({"body": 0.2, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, g, d)


def styled(b):
    out = {}
    # ---- goofy, "the confetti": a cream egg of a pan under a sunflower cover, a cream tank with a sky button, a cherry outlet
    g = sheet.Draw(b, pen=0.04)
    g.mass("runners", "pallet", 0.4, "shade", (-0.4, 0.4), (0, 0.154), (-0.294, 0.294), "cc-")
    g.mass("boards", "pallet", 0.85, "sunflower", (-0.4, 0.4), (0.109, 0.147), (-0.3, 0.3), "ccc")
    g.mass("outlet", "pan", 0.5, "cherry", (-0.315, -0.148), (0.27, 0.368), (-0.049, 0.049), "c-c")
    g.mass("pedestal", "pan", 0.95, "cream", (-0.2, 0.307), (0.154, 0.561), (-0.182, 0.182), "eee")
    g.mass("seat", "seat", 0.95, "cream", (-0.168, 0.3), (0.561, 0.586), (-0.173, 0.173), "cc-")
    g.mass("cover", "lid", 0.85, "sunflower", (-0.159, 0.296), (0.585, 0.613), (-0.167, 0.167), "cce")
    g.mass("tank", "cistern", 0.95, "cream", (-0.336, -0.168), (0.549, 0.917), (-0.183, 0.183), "cc-")
    g.mass("tank-lid", "cistern-lid", 0.95, "cream", (-0.343, -0.165), (0.908, 0.936), (-0.19, 0.19), "ccc")
    g.mass("button", "button", 0.7, "sky", (-0.275, -0.233), (0.92, 0.944), (-0.034, 0.034), "cce", lift=(0.2, 0.2, 0.2))
    out["goofy"] = g.done(
        T2("A cream egg of a toilet under a sunflower cover, a fat cream tank with a sky-blue button, a cherry outlet poking out behind, on a sunflower pallet.", "Ein cremefarbenes Ei von einem WC unter sonnengelbem Deckel, ein dicker cremefarbener Kasten mit himmelblauem Drücker, hinten ein kirschroter Abgang, auf sonnengelber Palette."),
        T2("Extents of the styled body: 0.8 m by 0.944 m by 0.6 m; pen of 0.04 mm.", "Maße des Stilkörpers: 0,8 m auf 0,944 m auf 0,6 m; Stift von 0,04 mm."),
        T2("Capsules and ellipses only, one per part; runners and cardboard one capsule.", "Nur Kapseln und Ellipsen, eine je Teil; Kufen und Karton eine Kapsel."),
        T2("The sky water of the bowl under the cover.", "Das himmelblaue Wasser der Schüssel unter dem Deckel."),
    )
    # ---- aquarell: reserved paper china on an ochre pallet, the ochre seat as second wash, one blue drop at the button
    g = sheet.Draw(b)
    g.mass("pallet", "pallet", 0.88, "yellow-ochre-pale", (-0.4, 0.4), (0, 0.144), (-0.295, 0.295), "www", sway=(7, 3, 8, 5, 4, 7, 3, 6))
    g.wash("elevation", "pan", "pan", 5, 0.96, "paper", [[-0.24, 0.151, 1], [0.0, 0.149], [0.2, 0.152, 1], [0.19, 0.36], [0.27, 0.46], [0.299, 0.566, 1], [0.0, 0.569], [-0.244, 0.565, 1], [-0.2, 0.4], [-0.22, 0.25]])
    g.wash("front", "pan", "pan", 5.5, 0.96, "paper", [[-0.11, 0.151, 1], [0.108, 0.15, 1], [0.1, 0.36], [0.17, 0.47], [0.183, 0.567, 1], [0.0, 0.569], [-0.182, 0.566, 1], [-0.168, 0.46], [-0.1, 0.35]])
    g.wash("plan", "pan", "pan", 7, 0.96, "paper", [[-0.244, -0.12, 1], [-0.05, -0.16], [0.14, -0.182], [0.27, -0.11], [0.3, 0.0], [0.268, 0.115], [0.14, 0.183], [-0.05, 0.158], [-0.243, 0.12, 1]])
    g.mass("closed-seat", "lid", 0.88, "yellow-ochre-pale", (-0.19, 0.301), (0.565, 0.597), (-0.178, 0.178), "www", sway=(2, 1, 2, 12, 1, 2, 12, 1))
    g.mass("cistern", "cistern", 0.96, "paper", (-0.341, -0.163), (0.546, 0.94), (-0.182, 0.182), "www", sway=(3, 1, 4, 2, 2, 3, 2, 4))
    g.mass("flush-drop", "button", 0.6, "shadow-blue", (-0.278, -0.228), (0.9, 0.944), (-0.024, 0.024), "www", role="texture", lift=(1, 1, 1), sway=(1, 0, 1, 1, 0, 1, 1, 0))
    g.dash("pallet", (0.15, 0.55), -0.2, (-0.4, -0.02))
    out["aquarell"] = g.done(
        T2("White china reserved from the paper on an ochre pallet, an ochre seat line and one blue drop at the flush button.", "Weißes Porzellan, aus dem Papier ausgespart, auf einer ockerfarbenen Palette, eine ockerfarbene Sitzlinie und ein blauer Tropfen am Spüldrücker."),
        T2("Envelope of the styled body, 0.8 m by 0.944 m by 0.59 m; the pan a brushed goblet of nine or ten points per view.", "Hülle des Stilkörpers, 0,8 m auf 0,944 m auf 0,59 m; das Becken ein gepinselter Kelch aus neun oder zehn Punkten je Ansicht."),
        T2("Pedestal and bowl one paper shape; cistern and its lid one; the seat the second wash.", "Fuß und Schüssel eine Papierform; Spülkasten und Deckel eine; der Sitz die zweite Lasur."),
        T2("Outlet cap, cardboard, pencil.", "Abgangskappe, Karton, Bleistift."),
    )
    # ---- manga, "the sign": white china with a black outlet and button, one black shadow plane on the foot
    g = sheet.Draw(b)
    g.mass("runners", "pallet", 0.8, "tone-light", (-0.4, 0.4), (0, 0.021), (-0.294, 0.294), "rr-")
    g.mass("pallet", "pallet", 0.97, "white", (-0.4, 0.4), (0.021, 0.149), (-0.3, 0.3), "rrr")
    g.mass("outlet", "pan", 0.04, "black", (-0.266, -0.179), (0.272, 0.378), (-0.053, 0.053), "r-r")
    g.poly("elevation", "pan", "pan", 5, 0.97, "white", [[-0.194, 0.149], [0.19, 0.149], [0.172, 0.37], [0.25, 0.44], [0.286, 0.562], [-0.194, 0.562]])
    g.poly("elevation", "shadow", "pan", 5.2, 0.04, "black", [[0.07, 0.149], [0.19, 0.149], [0.172, 0.37], [0.25, 0.44], [0.262, 0.48], [0.12, 0.37]])
    g.poly("front", "pan", "pan", 5.5, 0.97, "white", [[-0.105, 0.149], [0.105, 0.149], [0.095, 0.37], [0.165, 0.45], [0.184, 0.562], [-0.184, 0.562], [-0.165, 0.45], [-0.095, 0.37]])
    g.poly("front", "shadow", "pan", 5.7, 0.04, "black", [[0.03, 0.149], [0.105, 0.149], [0.095, 0.37], [0.165, 0.45], [0.172, 0.49], [0.05, 0.37]])
    g.poly("plan", "pan", "pan", 6.5, 0.97, "white", [[-0.194, -0.125], [0.05, -0.184], [0.21, -0.14], [0.286, 0], [0.21, 0.14], [0.05, 0.184], [-0.194, 0.125]])
    g.mass("lid", "lid", 0.97, "white", (-0.177, 0.278), (0.562, 0.608), (-0.174, 0.174), "rr-")
    g.poly("plan", "lid", "lid", 7.5, 0.97, "white", [[-0.177, -0.12], [0.04, -0.17], [0.2, -0.13], [0.278, 0], [0.2, 0.13], [0.04, 0.17], [-0.177, 0.12]])
    g.mass("cistern", "cistern", 0.97, "white", (-0.348, -0.15), (0.545, 0.938), (-0.176, 0.176), "rrr")
    g.mass("button", "button", 0.04, "black", (-0.28, -0.23), (0.925, 0.944), (-0.025, 0.025), "rrr", lift=(0.3, 0.3, 0.3))
    out["manga"] = g.done(
        T2("White china cut sharp: a goblet pan with one black shadow plane, a tank block with a black button, a black outlet behind.", "Weißes Porzellan, scharf geschnitten: ein Kelchbecken mit einer schwarzen Schattenfläche, ein Kastenblock mit schwarzem Drücker, hinten ein schwarzer Abgang."),
        T2("Extents of the styled body, true widths.", "Maße des Stilkörpers, wahre Breiten."),
        T2("Seat and lid are one white leaf; cistern and cover one block; the shadow plane follows the far flank of the foot.", "Sitz und Deckel sind ein weißes Blatt; Spülkasten und Abdeckung ein Block; die Schattenfläche folgt der abgewandten Flanke des Fußes."),
        T2("The toned throat under the lid, glints.", "Der gerasterte Schlund unter dem Deckel, Glanzlichter."),
    )
    # ---- futuristic, "the glyph": a chamfered navy pan, deep seat and holo lid, a lifted cistern with a holo cap and the cyan flush
    g = sheet.Draw(b, pen=0.07)
    g.mass("runners", "pallet", 0.14, "hull-deep", (-0.4, 0.4), (0, 0.12), (-0.3, 0.3), "hh-", cut=0.03)
    g.mass("deck", "pallet", 0.4, "hull-lift", (-0.4, 0.4), (0.12, 0.149), (-0.3, 0.3), "rrh", cut=0.03)
    g.poly("elevation", "pan", "pan", 5, 0.26, "hull", [[-0.325, 0.27], [-0.2, 0.27], [-0.2, 0.149], [0.2, 0.149], [0.2, 0.36], [0.335, 0.47], [0.335, 0.55], [-0.325, 0.55]])
    g.poly("front", "pan", "pan", 5.5, 0.26, "hull", [[-0.1, 0.149], [0.1, 0.149], [0.1, 0.36], [0.17, 0.44], [0.17, 0.55], [-0.17, 0.55], [-0.17, 0.44], [-0.1, 0.36]])
    g.poly("plan", "pan", "pan", 6.5, 0.26, "hull", [[-0.325, -0.12], [0.2, -0.17], [0.335, -0.08], [0.335, 0.08], [0.2, 0.17], [-0.325, 0.12]])
    g.mass("seat", "seat", 0.14, "hull-deep", (-0.16, 0.333), (0.549, 0.593), (-0.178, 0.178), "rr-")
    g.mass("lid", "lid", 0.6, "holo", (-0.16, 0.333), (0.571, 0.6), (-0.178, 0.178), "rrh", cut=0.05)
    g.mass("cistern", "cistern", 0.4, "hull-lift", (-0.335, -0.175), (0.549, 0.921), (-0.185, 0.185), "hh-", cut=0.02)
    g.mass("cistern-cap", "cistern-lid", 0.6, "holo", (-0.34, -0.17), (0.921, 0.939), (-0.19, 0.19), "rrr")
    g.mass("flush", "button", 0.8, "cyan", (-0.283, -0.227), (0.925, 0.944), (-0.028, 0.028), "rrr", lift=(0.3, 0.3, 0.3))
    out["futuristic"] = g.done(
        T2("A chamfered navy pan under a holo lid, a lifted cistern block with a holo cap and the cyan flush as its one light.", "Ein gefastes marineblaues Becken unter einem Holo-Deckel, ein aufgehellter Spülkastenblock mit Holo-Kappe und dem cyanfarbenen Drücker als einzigem Licht."),
        T2("Extents of the styled body; chamfers of 20 to 50 mm; pen of 0.07 mm.", "Maße des Stilkörpers; Fasen von 20 bis 50 mm; Stift von 0,07 mm."),
        T2("One plate per module, all of role body; the pan with its outlet is one plate of six to eight corners.", "Eine Platte je Modul, alle in der Rolle Körper; das Becken mit seinem Abgang ist eine Platte mit sechs bis acht Ecken."),
        T2("Runners and deck boards apart, seams, scanlines.", "Kufen und Deckbretter einzeln, Fugen, Zeilenschraffur."),
    )
    # ---- retro, "the pictogram": cream china, mustard seat ring and cistern cover, teal button, orange outlet cap, mustard pallet
    g = sheet.Draw(b, pen=0.002)
    g.mass("runners", "pallet", 0.5, "burnt-orange-flat", (-0.4, 0.4), (0, 0.022), (-0.3, 0.3), "rr-")
    g.mass("pallet-blocks", "pallet", 0.68, "mustard-flat", (-0.4, 0.4), (0.022, 0.149), (-0.3, 0.3), "rrr")
    g.mass("outlet-cap", "pan", 0.5, "burnt-orange-flat", (-0.325, -0.279), (0.272, 0.386), (-0.058, 0.058), "r-r")
    g.poly("elevation", "pan", "pan", 5, 0.93, "cream", [[-0.318, 0.272], [-0.21, 0.272], [-0.23, 0.149], [0.21, 0.149], [0.185, 0.37], [0.339, 0.5], [0.339, 0.55], [-0.318, 0.55]])
    g.poly("front", "pan", "pan", 5.5, 0.93, "cream", [[-0.105, 0.149], [0.105, 0.149], [0.092, 0.384], [0.176, 0.5], [0.176, 0.55], [-0.176, 0.55], [-0.176, 0.5], [-0.092, 0.384]])
    g.poly("plan", "pan", "pan", 6.5, 0.93, "cream", [[-0.318, -0.125], [0.1, -0.176], [0.27, -0.11], [0.339, 0], [0.27, 0.11], [0.1, 0.176], [-0.318, 0.125]])
    g.mass("seat-ring", "seat", 0.68, "mustard-flat", (-0.138, 0.333), (0.55, 0.58), (-0.178, 0.178), "rr-")
    g.mass("yellowed-lid", "lid", 0.93, "cream", (-0.138, 0.333), (0.58, 0.6), (-0.169, 0.169), "rr-")
    g.poly("plan", "yellowed-lid", "lid", 7.5, 0.93, "cream", [[-0.138, -0.13], [0.1, -0.169], [0.26, -0.1], [0.333, 0], [0.26, 0.1], [0.1, 0.169], [-0.138, 0.13]])
    g.mass("cistern", "cistern", 0.93, "cream", (-0.335, -0.175), (0.549, 0.921), (-0.185, 0.185), "rr-")
    g.mass("cistern-cover", "cistern-lid", 0.68, "mustard-flat", (-0.34, -0.17), (0.921, 0.939), (-0.19, 0.19), "rrr")
    g.mass("dual-pushbutton", "button", 0.4, "teal-flat", (-0.283, -0.227), (0.928, 0.944), (-0.028, 0.028), "rrr", lift=(0.3, 0.3, 0.3))
    out["retro"] = g.done(
        T2("Cream china cut in straight lines, a mustard seat ring and cistern cover, a teal push button and an orange outlet cap, on a mustard pallet with orange runners.", "Cremefarbenes Porzellan in geraden Schnitten, senfgelber Sitzring und Spülkastendeckel, ein petrolfarbener Drücker und eine orange Abgangskappe, auf senfgelber Palette mit orangen Kufen."),
        T2("Extents of the styled body; the pan foot tapers from 440 to 395 mm; hairline pen of 0.002 mm as in this rendition.", "Maße des Stilkörpers; der Beckenfuß verjüngt sich von 440 auf 395 mm; Haarstrich von 0,002 mm wie in dieser Wiedergabe."),
        T2("Pedestal, rear body and bowl are one cream cut of seven or eight corners; the seat ring one band under the lid.", "Fuß, Hinterkörper und Schüssel sind ein cremefarbener Schnitt mit sieben oder acht Ecken; der Sitzring ein Band unter dem Deckel."),
        T2("Bowl well, flush valve, cardboard.", "Schüsselmulde, Spülventil, Karton."),
    )
    return out


if __name__ == "__main__":
    sheet.run("used-wc-pan-cistern", real, styled)
