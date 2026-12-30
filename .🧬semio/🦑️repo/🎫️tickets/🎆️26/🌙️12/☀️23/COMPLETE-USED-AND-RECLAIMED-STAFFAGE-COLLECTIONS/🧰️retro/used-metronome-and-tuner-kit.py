"""⏱️ Retro: used pyramid metronome with tuning fork on an upright piano beside its folding music stand, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-metronome-and-tuner-kit.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions, arc, bez
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-metronome-and-tuner-kit", "🪑️objects/used-metronome-and-tuner-kit"
LACQUER, WORN, WALNUT, BRASS, STEEL, RUBBED = "piano-lacquer", "lacquer-worn", "walnut-case", "brass-works", "plated-steel", "steel-rubbed"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
LEGS = ("leg-1", "leg-2", "leg-3")
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used metronome and tuner kit: a burnt-orange pyramid with an inset mustard cover and a brown-black cap on a mustard plinth, behind the cover a dark niche with mustard scale rungs, a cream-rubbed pendulum and a burnt-orange weight; the upright piano as a quiet box of teal and brown-black with a mustard keybed; a mustard tuning fork; the stand with a teal mast, brown-black wedge legs, teal leaves and mustard ledges. Traces of use: the chipped plinth corner, the rubbed rod, the worn patch on the piano top, the worn key slip and the worn ledges.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Metronoms mit Stimmgabel gezeichnet: eine gebranntorange Pyramide mit eingesetztem senfgelbem Deckel und braunschwarzer Kappe auf senfgelbem Sockel, hinter dem Deckel eine dunkle Nische mit senfgelben Skalensprossen, cremefarben blank geriebenem Pendel und gebranntorangem Gewicht; das Klavier als ruhiger Kasten in Petrol und Braunschwarz mit senfgelbem Spieltisch; eine senfgelbe Stimmgabel; das Pult mit petrolfarbenem Mast, braunschwarzen Keilbeinen, petrolfarbenen Flügeln und senfgelben Leisten. Gebrauchsspuren: die abgestossene Sockelecke, der blank geriebene Stab, die matte Stelle auf dem Klavierdeckel, die abgegriffene Schlossleiste und die blanken Pultleisten."}


def sheet(f, id, bone, outline, w0, w1, ink, material, role="body", **kw):
    """🪟️ A plate with its outline in the (u, v) plane of its bone between two distances along the bone's w."""
    oz = f.rest[bone]["o"][2]
    f.shape(kit.VIEWS, {**f.base(id, bone, ink, 0, role, **kw), "kind": "poly", "points": kit.pts(outline), "closed": True, "solid": {"kind": "extruded", "sweep": "w", "z0": kit.r5(oz + w0), "z1": kit.r5(oz + w1)}})
    f.solid(id, "extrude", bone, ink, material, role, {"profile": kit.pts(outline), "plane": "xy", "from": w0, "to": w1})


def shelf(f, id, bone, outline, u0, u1, ink, material, role="body", **kw):
    """🪜️ A plate with its outline in the (v, w) plane of its bone between two distances along the bone."""
    f.shape(kit.VIEWS, {**f.base(id, bone, ink, 0, role, **kw), "kind": "poly", "points": kit.pts(outline), "closed": True, "solid": {"kind": "extruded", "sweep": "u", "z0": u0, "z1": u1}})
    f.solid(id, "extrude", bone, ink, material, role, {"profile": kit.pts(outline), "plane": "yz", "from": u0, "to": u1})


def tower(f, id, bone, levels, ink, material, at=(0, 0, 0), n=20, role="body", **kw):
    """🗼️ A squared body through level sections (height, left, right, front, back) measured from a rest point."""
    out = [f.section(bone, (at[0] + (a + b) / 2, at[1] + y, at[2] + (c + d) / 2), (d - c) / 2, (b - a) / 2, n, kit.Z, kit.X) for y, a, b, c, d in levels]
    f._loft(id, bone, out, ink, material, 0, role, kit.VIEWS, True, kw)


def cloud(f, s):
    """☁️ The rest world points that bound one solid."""
    rows, o = f.basis(s["bone"])
    if s["kind"] == "extrude":
        turn = {"xy": lambda a, b, t: (a, b, t), "zx": lambda a, b, t: (b, t, a), "yz": lambda a, b, t: (t, a, b)}[s["plane"]]
        local = [turn(a, b, t) for a, b in s["profile"] for t in (s["from"], s["to"])]
    elif s["kind"] == "loft":
        local = []
        for c in s["sections"]:
            x, y, z, w = c["rotation"]
            xa, ya = (1 - 2 * (y * y + z * z), 2 * (x * y + z * w), 2 * (x * z - y * w)), (2 * (x * y - z * w), 1 - 2 * (x * x + z * z), 2 * (y * z + x * w))
            local += [tuple(c["at"][i] + p * c["rx"] * xa[i] + q * c["ry"] * ya[i] for i in range(3)) for p, q in ((1, 0), (-1, 0), (0, 1), (0, -1))]
    else:
        local = [(a, b, z) for z, r in s["profile"] for a, b in ((r, 0), (-r, 0), (0, r), (0, -r))]
    return [tuple(o[i] + sum(p[k] * rows[k][i] for k in range(3)) for i in range(3)) for p in local]


def order(f, on):
    """🥞️ Paints every view from far to near by the nearest rest point of each part; a mark named in `on` follows the part that carries it."""
    near = {}
    for s in f.body:
        c = cloud(f, s)
        near[s["id"]] = (-min(p[2] for p in c), max(p[0] for p in c), max(p[1] for p in c))
    for v, view in enumerate(kit.VIEWS):
        for i, shape in enumerate(f.views[view]):
            base = near[on.get(shape["id"], shape["id"])][v]
            shape["z"] = round(5 + base + .00002 * i + (.0004 if shape["id"] in on else 0), 5)


def rounded(x0, x1, y0, y1, r, big=None, n=5):
    """🔲️ A field with rounded corners; `big` names the one wide corner ("left" or "right", above) and its radius."""
    c = {"left": r, "right": r}
    if big:
        c[big[0]] = big[1]
    a, b = c["right"], c["left"]
    return arc(x1 - r, y0 + r, r, r, -90, 0, n) + arc(x1 - a, y1 - a, a, a, 0, 90, n) + arc(x0 + b, y1 - b, b, b, 90, 180, n) + arc(x0 + r, y0 + r, r, r, 180, 270, n)


def round_bar(f, id, bone, stations, ink, material, x=1.10):
    """🥢️ A turned upright of the stand: (height, radius)."""
    f.stack(id, bone, [(y, x, r, r, 2) for y, r in stations], ink, material, 0)


M = (-.30, 1.21, .105)


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    cheek = [(0, .29), (1.185, .29), (1.185, -.07)] + bez((.93, -.07), (.82, -.075), (.775, -.13), (.762, -.225), 8, True) + [(.742, -.27), (.728, -.28), (.6, -.28), (.585, -.13), (.55, -.07), (0, -.07)]
    shelf(f, "side-left", "piano", cheek, -.725, -.695, TE, LACQUER)
    shelf(f, "side-right", "piano", cheek, .695, .725, TE, LACQUER)
    shelf(f, "side-field-left", "piano", rounded(.66, 1.12, -.02, .24, .03), -.728, -.725, BB, LACQUER)
    shelf(f, "side-field-right", "piano", rounded(.66, 1.12, -.02, .24, .03), .725, .728, BB, LACQUER)
    shelf(f, "top-lid", "piano", [(1.185, -.07), (1.194, -.085), (1.21, -.085), (1.21, .3), (1.194, .3), (1.185, .29)], -.735, .735, BB, LACQUER)
    sheet(f, "upper-panel", "piano", [(-.695, .76), (.695, .76), (.695, 1.185), (-.695, 1.185)], -.07, -.05, BB, LACQUER)
    sheet(f, "upper-field-left", "piano", rounded(-.66, -.018, .815, 1.152, .025, ("left", .13)), -.074, -.07, TE, LACQUER)
    sheet(f, "upper-field-right", "piano", rounded(.018, .66, .815, 1.152, .025, ("right", .13)), -.074, -.07, TE, LACQUER)
    shelf(f, "fallboard", "piano", [(.635, -.07), (.635, -.262), (.657, -.275), (.76, -.105), (.76, -.07)], -.695, .695, BB, LACQUER)
    shelf(f, "fallboard-flap", "piano", [(.755, -.07), (.755, -.1), (.727, -.15), (.733, -.154), (.767, -.106), (.767, -.07)], -.695, .695, TE, LACQUER)
    shelf(f, "keybed", "piano", [(.6, -.07), (.6, -.27), (.608, -.28), (.635, -.28), (.635, -.07)], -.695, .695, MU, LACQUER)
    sheet(f, "keybed-wear", "piano", [(-.43, .607), (.36, .606), (.41, .618), (.37, .63), (-.2, .628), (-.39, .631)], -.2825, -.28, CR, WORN)
    sheet(f, "lower-panel", "piano", [(-.695, .12), (.695, .12), (.695, .6), (-.695, .6)], -.07, -.05, BB, LACQUER)
    sheet(f, "lower-field", "piano", rounded(-.65, .65, .168, .552, .05), -.074, -.07, TE, LACQUER)
    sheet(f, "toe-rail", "piano", [(-.695, 0), (.695, 0), (.695, .12), (-.695, .12)], -.085, -.05, TE, LACQUER)
    sheet(f, "back", "piano", [(-.695, 0), (.695, 0), (.695, 1.185), (-.695, 1.185)], .268, .286, OR, LACQUER)
    for i, x in enumerate((-.6, -.2, .2, .6)):
        sheet(f, f"back-post-{i + 1}", "piano", [(x - .034, 0), (x + .034, 0), (x + .026, 1.185), (x - .026, 1.185)], .286, .297, MU, LACQUER)
    f.board("bottom-board", "piano", [(-.695, -.05), (.695, -.05), (.695, .268), (-.695, .268)], .03, .06, BB, LACQUER, 0)
    for i, x in enumerate((-.699, .699)):
        tower(f, f"leg-front-{i + 1}", "piano", [(.035, x - .0155, x + .0155, -.27, -.239), (.6, x - .026, x + .026, -.28, -.228)], BB, LACQUER)
        tower(f, f"leg-shoe-{i + 1}", "piano", [(0, x - .013, x + .013, -.2675, -.2415), (.035, x - .0175, x + .0175, -.272, -.237)], MU, BRASS)
    for i, x in enumerate((-.07, .07)):
        f.board(f"pedal-{i + 1}", "piano", [(x - .011, -.085), (x + .011, -.085), (x + .02, -.152), (x + .013, -.172), (x - .013, -.172), (x - .02, -.152)], .048, .062, MU, BRASS, 0)
    f.board("lid-hinge-line", "piano", [(-.725, .096), (.725, .096), (.725, .105), (-.725, .105)], 1.2, 1.2105, TE, LACQUER, 0)
    f.board("top-wear", "piano", [(-.388, .028), (-.3, .016), (-.212, .03), (-.204, .12), (-.216, .192), (-.33, .2), (-.392, .182)], 1.2, 1.2118, OR, WORN, 0)
    f.board("plinth-foot", "metronome", [(-.062, -.062), (.036, -.062), (.062, -.036), (.062, .062), (-.062, .062)], 0, .008, MU, WALNUT, 0)
    f.board("plinth-step", "metronome", [(-.056, -.056), (.026, -.056), (.056, -.026), (.056, .056), (-.056, .056)], .008, .015, BB, WALNUT, 0)
    f.board("chip-face", "metronome", [(.036, -.062), (.062, -.036), (.056, -.028), (.028, -.056)], .006, .0095, CR, WORN, 0)
    tower(f, "shell-left", "metronome", [(.015, -.052, -.046, -.052, .052), (.18, -.0245, -.0185, -.0245, .0245)], OR, WALNUT, M)
    tower(f, "shell-right", "metronome", [(.015, .046, .052, -.052, .052), (.18, .0185, .0245, -.0245, .0245)], OR, WALNUT, M)
    tower(f, "shell-back", "metronome", [(.015, -.046, .046, .046, .052), (.18, -.0185, .0185, .0185, .0245)], OR, WALNUT, M)
    tower(f, "shell-top", "metronome", [(.18, -.0245, .0245, -.0245, .0245), (.195, -.022, .022, -.022, .022)], OR, WALNUT, M)
    tower(f, "cap", "metronome", [(.195, -.0275, .0275, -.0275, .0275), (.199, -.0265, .0265, -.0265, .0265), (.215, -.0065, .0065, -.0065, .0065)], BB, WALNUT, M)
    sheet(f, "scale-board", "metronome", [(-.0455, .015), (.0455, .015), (.018, .18), (-.018, .18)], -.01, -.004, BB, BRASS)
    for i, (y, h) in enumerate([(.07, .024), (.094, .021), (.118, .018), (.142, .015)]):
        sheet(f, f"scale-rung-{i + 1}", "metronome", [(-h, y), (h, y), (h - .001, y + .006), (.001 - h, y + .006)], -.0125, -.01, MU, BRASS)
    shelf(f, "key-shaft", "metronome", arc(.06, .012, .004, .004, n=10), .043, .061, BB, BRASS)
    shelf(f, "key-wing", "metronome", [(.044, -.002), (.056, .007), (.064, .007), (.076, -.002), (.076, .026), (.064, .017), (.056, .017), (.044, .026)], .061, .069, MU, BRASS)
    sheet(f, "cover-board", "cover", [(-.0454, .001), (.0454, .001), (.018, .166), (-.018, .166)], -.0015, .0045, MU, WALNUT)
    sheet(f, "cover-notch", "cover", arc(0, .146, .0075, .0075, n=14), -.004, -.0015, BB, WALNUT)
    f.limb("pendulum-root", "pendulum", [(-.004, 0, .003, .003, 2), (.034, 0, .003, .003, 2)], TE, STEEL, 0)
    f.limb("rod-wear", "pendulum", [(.034, 0, .003, .003, 2), (.097, 0, .0028, .0028, 2)], CR, RUBBED, 0)
    f.limb("pendulum-tip", "pendulum", [(.097, 0, .0028, .0028, 2), (.106, 0, .0018, .0018, 2)], TE, STEEL, 0)
    f.wheel("pivot-boss", "pendulum", .007, 0, .0795, .0815, MU, BRASS, 0, n=14)
    sheet(f, "pendulum-weight", "weight", [(-.012, -.0135), (.012, -.008), (.012, .008), (-.012, .0135)], -.007, .0045, OR, BRASS)
    f.board("fork", "fork", [(0, -.0035), (.034, -.0045), (.047, -.0135), (.12, -.0115), (.12, -.0045), (.059, -.0048), (.053, 0), (.059, .0048), (.12, .0045), (.12, .0115), (.047, .0135), (.034, .0045), (0, .0035)], -.003, .004, MU, STEEL, 0)
    round_bar(f, "lower-tube", "stand", [(.085, .0118), (.62, .0095)], TE, STEEL)
    round_bar(f, "leg-hub", "stand", [(.086, .015), (.093, .024), (.112, .024), (.123, .013)], MU, STEEL)
    round_bar(f, "clamp-collar", "stand", [(.598, .0125), (.605, .017), (.628, .017), (.637, .011)], OR, STEEL)
    f.path("clamp-screw", "stand", [(1.112, .617, 0, .004), (1.125, .617, 0, .004), (1.128, .617, 0, .0095), (1.137, .617, 0, .0085)], BB, STEEL, 0)
    for leg in LEGS:
        f.limb(f"{leg}-tube", leg, [(0, 0, .0088, .0088, 2), (.24, .002, .0052, .0052, 2)], BB, STEEL, 0)
        f.limb(f"{leg}-foot", leg, [(.235, .0025, .0068, .0068, 2), (.2684, .003, .0075, .0075, 2)], MU, STEEL, 0)
    round_bar(f, "upper-tube", "upper", [(.24, .0068), (.8, .0062)], MU, STEEL)
    sheet(f, "desk-head", "desk", [(-.018, -.026), (.018, -.026), (.014, .012), (-.014, .012)], -.024, .013, BB, STEEL)
    sheet(f, "desk-spine", "desk", [(-.0145, .012), (.0145, .012), (.0125, .25), (-.0125, .25)], -.025, -.015, BB, STEEL)
    for leaf, s in (("leaf-r", -1), ("leaf-l", 1)):
        sheet(f, f"{leaf}-plate", leaf, [(0, 0), (.25, 0), (.25, .198 * s), (.222, .235 * s), (.024, .235 * s), (0, .218 * s)], -.002, .002, TE, STEEL)
        for k, v in enumerate((.075, .155)):
            sheet(f, f"{leaf}-slot-{k + 1}", leaf, [(.06, (v - .005) * s), (.2, (v - .005) * s), (.206, v * s), (.2, (v + .005) * s), (.06, (v + .005) * s), (.054, v * s)], -.0035, .0035, BB, STEEL)
        shelf(f, f"{leaf}-lip", leaf, [(0, -.002), (.218 * s, -.002), (.235 * s, -.012), (.235 * s, -.027), (.226 * s, -.035), (0, -.035)], 0, .005, MU, STEEL)
        shelf(f, f"{leaf}-lip-wear", leaf, [(.04 * s, -.031), (.19 * s, -.031), (.172 * s, -.013), (.12 * s, -.016), (.06 * s, -.011)], .005, .0065, CR, RUBBED)
    order(f, {"cover-notch": "cover-board", "chip-face": "plinth-foot", "leaf-r-slot-1": "leaf-r-plate", "leaf-r-slot-2": "leaf-r-plate", "leaf-l-slot-1": "leaf-l-plate", "leaf-l-slot-2": "leaf-l-plate", "leaf-r-lip-wear": "leaf-r-lip", "leaf-l-lip-wear": "leaf-l-lip", "pivot-boss": "pendulum-weight", "fallboard-flap": "fallboard"})
    drawn = decisions(
        ("A small burnt-orange pyramid under a dark pointed cap stands on the long teal and brown-black box of the piano; its inset mustard cover hides a dark niche with four mustard rungs, a cream-rubbed rod and a burnt-orange weight. Beside it a teal mast on three dark wedges with mustard feet holds two teal leaves with mustard ledges.", "Eine kleine gebranntorange Pyramide unter dunkler Spitzkappe steht auf dem langen Kasten des Klaviers in Petrol und Braunschwarz; ihr eingesetzter senfgelber Deckel verdeckt eine dunkle Nische mit vier senfgelben Sprossen, cremefarben geriebenem Stab und gebranntorangem Gewicht. Daneben trägt ein petrolfarbener Mast auf drei dunklen Keilen mit senfgelben Füssen zwei petrolfarbene Flügel mit senfgelben Leisten."),
        ("Outer envelope as built. The plinth is a foot of 124 mm (true 115) under a dark step, its chipped corner 26 mm (true 14); the shell walls are 6 mm (true 5), the cap has an eave of 55 mm (true 50); the rod is 6 mm (true 2.4) and ends 106 mm above its pivot (true 112) so that it clears the walls when it swings; the weight is 24 x 27 mm; the fork is 27 mm wide (true 18) and 7 mm thick; the key wing is a bow tie of 32 x 28 mm. Legs of the stand taper from 18 to 10 mm (true 10), the leaves are 4 mm (true 1.2), the ledges 5 mm. The front legs of the piano taper from 52 to 26 mm (true 50).", "Aussenmasse wie gebaut. Der Sockel ist ein Fuss von 124 mm (wahr 115) unter einer dunklen Stufe, seine abgestossene Ecke 26 mm (wahr 14); die Wände der Pyramide messen 6 mm (wahr 5), die Kappe hat eine Traufe von 55 mm (wahr 50); der Stab ist 6 mm stark (wahr 2,4) und endet 106 mm über der Achse (wahr 112), damit er beim Schwingen frei bleibt; das Gewicht misst 24 x 27 mm; die Gabel ist 27 mm breit (wahr 18) und 7 mm stark; der Schlüsselflügel ist eine Schleife von 32 x 28 mm. Die Pultbeine verjüngen sich von 18 auf 10 mm (wahr 10), die Flügel sind 4 mm (wahr 1,2), die Leisten 5 mm stark. Die Vorderbeine des Klaviers verjüngen sich von 52 auf 26 mm (wahr 50)."),
        ("The scale is four rungs instead of a full tempo plate; the panel frames of the piano are dark grounds with teal fields, each with one wide outer corner; the cheeks are one curve; the folding strip of the fallboard is a teal band; four tapered posts stand for the frame at the back; the rubbed zone of the rod, the worn patch, the worn key slip and the worn ledges are plates of one ink.", "Die Skala besteht aus vier Sprossen statt der vollen Tempotafel; die Rahmenfüllungen des Klaviers sind dunkle Gründe mit petrolfarbenen Feldern, jedes mit einer weiten Aussenecke; die Wangen sind eine Kurve; der Klappenstreifen ist ein petrolfarbenes Band; vier verjüngte Pfosten stehen für den Rahmen an der Rückseite; die blanke Zone des Stabs, die matte Stelle, die abgegriffene Schlossleiste und die blanken Pultleisten sind Platten in einer Farbe."),
        ("Clockwork, bell and lower bob, tempo numbers, keys and action under the closed fallboard, wing nuts and rivets of the desk.", "Uhrwerk, Glocke und unteres Pendelgewicht, Tempozahlen, Tasten und Mechanik unter der geschlossenen Klappe, Flügelmuttern und Nieten des Pults."))
    modelled = decisions(
        ("The drawing in the round, every part an unlit solid; the metronome is a hollow shell, open behind its cover.", "Die Zeichnung als Körper, jedes Teil ein unbeleuchtetes Volumen; das Metronom ist eine hohle Schale, offen hinter ihrem Deckel."),
        ("Shell, cap and piano legs are squared lofts, tubes and hub round lofts, the piano plates extruded along their run, cover, leaves and weight plates on their own bones.", "Schale, Kappe und Klavierbeine sind kantige Lofts, Rohre und Nabe runde Lofts, die Klavierplatten entlang ihrer Länge extrudiert, Deckel, Flügel und Gewicht Platten an ihren eigenen Knochen."),
        ("Fields and marks stand 1.5 to 4 mm proud of the part that carries them; the desk slots are dark bars through both faces of a leaf.", "Felder und Spuren stehen 1,5 bis 4 mm vor dem tragenden Teil; die Pultschlitze sind dunkle Stäbe durch beide Seiten eines Flügels."),
        ("The inside of the piano is empty, as its case never opens.", "Das Innere des Klaviers ist leer, da sein Gehäuse nie geöffnet wird."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    cheek = [(0, .29), (1.185, .29), (1.185, -.07), (.92, -.07), (.82, -.105), (.77, -.18), (.755, -.28), (.6, -.28), (.565, -.07), (0, -.07)]
    shelf(f, "side-left", "piano", cheek, -.725, -.685, TE, LACQUER)
    shelf(f, "side-right", "piano", cheek, .685, .725, TE, LACQUER)
    shelf(f, "top-lid", "piano", [(1.18, -.07), (1.194, -.085), (1.21, -.085), (1.21, .3), (1.18, .3)], -.735, .735, BB, LACQUER)
    sheet(f, "upper-panel", "piano", [(-.685, .76), (.685, .76), (.685, 1.18), (-.685, 1.18)], -.07, -.045, BB, LACQUER)
    sheet(f, "upper-field-left", "piano", rounded(-.645, -.02, .82, 1.142, .02, ("left", .14), 4), -.076, -.07, TE, LACQUER)
    sheet(f, "upper-field-right", "piano", rounded(.02, .645, .82, 1.142, .02, ("right", .14), 4), -.076, -.07, TE, LACQUER)
    shelf(f, "fallboard", "piano", [(.64, -.07), (.64, -.275), (.76, -.11), (.76, -.07)], -.685, .685, BB, LACQUER)
    shelf(f, "fallboard-flap", "piano", [(.752, -.07), (.752, -.11), (.722, -.156), (.73, -.166), (.77, -.113), (.77, -.07)], -.685, .685, TE, LACQUER)
    shelf(f, "keybed", "piano", [(.6, -.07), (.6, -.28), (.64, -.28), (.64, -.07)], -.685, .685, MU, LACQUER)
    sheet(f, "keybed-wear", "piano", [(-.44, .604), (.35, .604), (.4, .636), (-.4, .636)], -.284, -.28, CR, WORN)
    sheet(f, "lower-panel", "piano", [(-.685, 0), (.685, 0), (.685, .6), (-.685, .6)], -.075, -.045, BB, LACQUER)
    sheet(f, "lower-field", "piano", rounded(-.635, .635, .13, .545, .055, n=4), -.081, -.075, TE, LACQUER)
    sheet(f, "back", "piano", [(-.685, 0), (.685, 0), (.685, 1.18), (-.685, 1.18)], .262, .29, OR, LACQUER)
    f.board("bottom-board", "piano", [(-.685, -.045), (.685, -.045), (.685, .262), (-.685, .262)], .03, .06, BB, LACQUER, 0)
    for i, x in enumerate((-.697, .697)):
        tower(f, f"leg-front-{i + 1}", "piano", [(0, x - .017, x + .017, -.271, -.237), (.6, x - .028, x + .028, -.28, -.224)], BB, LACQUER)
    f.board("pedals", "piano", [(-.09, -.081), (.09, -.081), (.105, -.17), (.035, -.17), (.03, -.12), (-.03, -.12), (-.035, -.17), (-.105, -.17)], .04, .066, MU, BRASS, 0)
    f.board("top-wear", "piano", [(-.4, .022), (-.206, .01), (-.194, .196), (-.392, .206)], 1.195, 1.213, OR, WORN, 0)
    f.board("plinth", "metronome", [(-.062, -.062), (.03, -.062), (.062, -.03), (.062, .062), (-.062, .062)], 0, .018, MU, WALNUT, 0)
    tower(f, "shell-left", "metronome", [(.018, -.052, -.044, -.052, .052), (.18, -.0245, -.0165, -.0245, .0245)], OR, WALNUT, M)
    tower(f, "shell-right", "metronome", [(.018, .044, .052, -.052, .052), (.18, .0165, .0245, -.0245, .0245)], OR, WALNUT, M)
    tower(f, "shell-back", "metronome", [(.018, -.044, .044, .04, .052), (.18, -.0165, .0165, .0125, .0245)], OR, WALNUT, M)
    tower(f, "cap", "metronome", [(.18, -.029, .029, -.029, .029), (.19, -.0275, .0275, -.0275, .0275), (.215, -.0065, .0065, -.0065, .0065)], BB, WALNUT, M)
    sheet(f, "scale-board", "metronome", [(-.0435, .018), (.0435, .018), (.016, .18), (-.016, .18)], -.008, -.002, BB, BRASS)
    for i, (y, h) in enumerate([(.082, .022), (.128, .016)]):
        sheet(f, f"scale-rung-{i + 1}", "metronome", [(-h, y), (h, y), (h - .001, y + .012), (.001 - h, y + .012)], -.012, -.008, MU, BRASS)
    sheet(f, "cover-board", "cover", [(-.0432, .003), (.0432, .003), (.0162, .164), (-.0162, .164)], -.003, .004, MU, WALNUT)
    f.limb("pendulum-rod", "pendulum", [(-.004, 0, .005, .005, 2), (.09, 0, .0042, .0042, 2)], CR, RUBBED, 0)
    sheet(f, "pendulum-weight", "weight", [(-.013, -.013), (.013, -.009), (.013, .009), (-.013, .013)], -.008, .007, OR, BRASS)
    f.board("fork", "fork", [(0, -.007), (.036, -.007), (.048, -.018), (.12, -.018), (.12, -.006), (.06, -.006), (.06, .006), (.12, .006), (.12, .018), (.048, .018), (.036, .007), (0, .007)], -.003, .009, MU, STEEL, 0)
    round_bar(f, "lower-tube", "stand", [(.085, .015), (.62, .012)], TE, STEEL)
    round_bar(f, "leg-hub", "stand", [(.084, .02), (.095, .03), (.112, .03), (.126, .017)], MU, STEEL)
    round_bar(f, "clamp-collar", "stand", [(.596, .02), (.64, .017)], OR, STEEL)
    for leg in LEGS:
        f.limb(f"{leg}-tube", leg, [(0, 0, .0125, .0125, 2), (.2684, .0032, .0075, .0075, 2)], BB, STEEL, 0)
    round_bar(f, "upper-tube", "upper", [(.24, .0095), (.8, .0085)], MU, STEEL)
    sheet(f, "desk-spine", "desk", [(-.022, -.026), (.022, -.026), (.015, .03), (.014, .25), (-.014, .25), (-.015, .03)], -.027, .006, BB, STEEL)
    for leaf, s in (("leaf-r", -1), ("leaf-l", 1)):
        sheet(f, f"{leaf}-plate", leaf, [(0, 0), (.25, 0), (.25, .192 * s), (.216, .235 * s), (0, .235 * s)], -.0035, .0035, TE, STEEL)
        shelf(f, f"{leaf}-lip", leaf, [(0, -.0035), (.235 * s, -.0035), (.235 * s, -.028), (.224 * s, -.036), (0, -.036)], 0, .011, MU, STEEL)
    order(f, {"fallboard-flap": "fallboard"})
    drawn = decisions(
        ("Poster of the practice corner: a burnt-orange pyramid with a mustard front and a dark hat on a teal and brown-black box, a mustard U of a fork beside it, and a teal mast with two teal leaves on three dark wedges.", "Plakat der Übungsecke: eine gebranntorange Pyramide mit senfgelber Front und dunklem Hut auf einem Kasten in Petrol und Braunschwarz, daneben ein senfgelbes U als Stimmgabel und ein petrolfarbener Mast mit zwei petrolfarbenen Flügeln auf drei dunklen Keilen."),
        ("Outer envelope as built. The plinth is 124 mm wide (true 115) and 18 mm high, its chipped corner cut by 32 mm (true 14); the shell walls are 8 mm at the sides and 12 mm at the back (true 5), the cap 58 mm wide at its eave; the rod is 10 mm (true 2.4) and 90 mm long (true 112) to clear the thicker walls; the weight is 26 x 26 mm; the fork is 36 mm wide (true 18) and 12 mm thick; mast 30 to 24 mm (true 19), upper tube 19 mm (true 13), legs 25 to 15 mm (true 10), leaves 7 mm (true 1.2), ledges 11 mm. Piano sides 40 mm (true 30), front legs 56 to 34 mm.", "Aussenmasse wie gebaut. Der Sockel ist 124 mm breit (wahr 115) und 18 mm hoch, seine abgestossene Ecke um 32 mm geschnitten (wahr 14); die Wände der Pyramide messen seitlich 8 und hinten 12 mm (wahr 5), die Kappe an der Traufe 58 mm; der Stab ist 10 mm stark (wahr 2,4) und 90 mm lang (wahr 112), damit er zwischen den dickeren Wänden frei schwingt; das Gewicht misst 26 x 26 mm; die Gabel ist 36 mm breit (wahr 18) und 12 mm stark; Mast 30 bis 24 mm (wahr 19), oberes Rohr 19 mm (wahr 13), Beine 25 bis 15 mm (wahr 10), Flügel 7 mm (wahr 1,2), Leisten 11 mm. Klavierseiten 40 mm (wahr 30), Vorderbeine 56 bis 34 mm."),
        ("Against 1:50: one plinth without step, two rungs instead of four, the whole rod in cream, cap and top block one hat, both pedals one plate with a notch, toe rail and lower panel one, desk head and spine one wedge, legs without shoes; the cheek is a polygon.", "Gegenüber 1:50: ein Sockel ohne Stufe, zwei statt vier Sprossen, der ganze Stab in Creme, Kappe und Kopfstück ein Hut, beide Pedale eine Platte mit Kerbe, Sockelleiste und Unterrahmen eins, Pultkopf und Mittelsteg ein Keil, Beine ohne Schuhe; die Wange ist ein Vieleck."),
        ("Winding key, pivot, cover notch, clamp screw, desk slots, worn ledges, back posts, side fields and the hinge line of the piano top.", "Aufzugsschlüssel, Achslager, Deckelkerbe, Klemmschraube, Pultschlitze, blanke Leisten, Rückwandpfosten, Seitenfelder und die Scharnierlinie des Klavierdeckels."))
    modelled = decisions(
        ("The poster in the round, every part an unlit solid; the niche of the metronome stays open behind the cover.", "Das Plakat als Körper, jedes Teil ein unbeleuchtetes Volumen; die Nische des Metronoms bleibt hinter dem Deckel offen."),
        ("Squared lofts for shell, hat and piano legs, round lofts for the stand, extruded plates for piano, cover, leaves, weight and fork.", "Kantige Lofts für Schale, Hut und Klavierbeine, runde Lofts für das Pult, extrudierte Platten für Klavier, Deckel, Flügel, Gewicht und Gabel."),
        ("Cover, rod, weight, fork, upper tube, legs and leaves keep their own bones; fields and worn plates stand 3 to 6 mm proud.", "Deckel, Stab, Gewicht, Gabel, oberes Rohr, Beine und Flügel behalten ihre eigenen Knochen; Felder und abgegriffene Platten stehen 3 bis 6 mm vor."),
        ("The inside of the piano is empty.", "Das Innere des Klaviers ist leer."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    cheek = [(0, .29), (1.17, .29), (1.17, -.07), (.9, -.07), (.77, -.17), (.75, -.28), (.6, -.28), (.56, -.07), (0, -.07)]
    shelf(f, "side-left", "piano", cheek, -.725, -.67, TE, LACQUER)
    shelf(f, "side-right", "piano", cheek, .67, .725, TE, LACQUER)
    shelf(f, "top-lid", "piano", [(1.17, -.08), (1.21, -.08), (1.21, .29), (1.17, .29)], -.725, .725, BB, LACQUER)
    sheet(f, "front-panel", "piano", [(-.67, 0), (.67, 0), (.67, 1.17), (-.67, 1.17)], -.07, -.03, BB, LACQUER)
    sheet(f, "upper-field", "piano", rounded(-.62, .62, .825, 1.125, .09, n=3), -.08, -.07, TE, LACQUER)
    sheet(f, "lower-field", "piano", rounded(-.62, .62, .12, .545, .06, n=3), -.08, -.07, TE, LACQUER)
    shelf(f, "fallboard", "piano", [(.65, -.07), (.65, -.275), (.77, -.11), (.77, -.07)], -.67, .67, BB, LACQUER)
    shelf(f, "fallboard-flap", "piano", [(.755, -.07), (.755, -.11), (.715, -.166), (.728, -.184), (.785, -.115), (.785, -.07)], -.67, .67, TE, LACQUER)
    shelf(f, "keybed", "piano", [(.595, -.07), (.595, -.28), (.65, -.28), (.65, -.07)], -.67, .67, MU, LACQUER)
    sheet(f, "back", "piano", [(-.67, 0), (.67, 0), (.67, 1.17), (-.67, 1.17)], .25, .29, OR, LACQUER)
    f.board("bottom-board", "piano", [(-.67, -.03), (.67, -.03), (.67, .25), (-.67, .25)], .02, .06, BB, LACQUER, 0)
    for i, x in enumerate((-.693, .693)):
        tower(f, f"leg-front-{i + 1}", "piano", [(0, x - .021, x + .021, -.273, -.231), (.595, x - .032, x + .032, -.28, -.216)], BB, LACQUER)
    f.board("pedals", "piano", [(-.09, -.08), (.09, -.08), (.11, -.165), (-.11, -.165)], .03, .075, MU, BRASS, 0)
    f.board("top-wear", "piano", [(-.415, .002), (-.19, -.008), (-.178, .21), (-.41, .22)], 1.18, 1.215, OR, WORN, 0)
    f.board("plinth", "metronome", [(-.064, -.064), (.064, -.064), (.064, .064), (-.064, .064)], 0, .026, MU, WALNUT, 0)
    tower(f, "shell-left", "metronome", [(.026, -.055, -.043, -.052, .054), (.175, -.028, -.016, -.0255, .026)], OR, WALNUT, M)
    tower(f, "shell-right", "metronome", [(.026, .043, .055, -.052, .054), (.175, .016, .028, -.0255, .026)], OR, WALNUT, M)
    tower(f, "shell-back", "metronome", [(.026, -.043, .043, .004, .054), (.175, -.016, .016, .004, .026)], OR, WALNUT, M)
    sheet(f, "scale-board", "metronome", [(-.043, .026), (.043, .026), (.016, .175), (-.016, .175)], -.007, .004, BB, BRASS)
    tower(f, "cap", "metronome", [(.175, -.032, .032, -.031, .032), (.215, -.009, .009, -.009, .009)], BB, WALNUT, M)
    sheet(f, "cover-board", "cover", [(-.0425, .012), (.0425, .012), (.016, .161), (-.016, .161)], -.006, .003, MU, WALNUT)
    f.limb("pendulum", "pendulum", [(-.01, 0, .008, .011, 6), (.082, 0, .007, .006, 6)], CR, RUBBED, 0)
    f.board("fork", "fork", [(0, -.012), (.04, -.012), (.055, -.024), (.125, -.024), (.125, .024), (.055, .024), (.04, .012), (0, .012)], -.003, .02, MU, STEEL, 0)
    round_bar(f, "lower-tube", "stand", [(.08, .022), (.62, .018)], TE, STEEL)
    for leg in LEGS:
        f.limb(f"{leg}-tube", leg, [(-.012, 0, .02, .02, 2), (.2684, .0058, .01, .01, 2)], BB, STEEL, 0)
    round_bar(f, "upper-tube", "upper", [(.24, .0145), (.8, .0135)], MU, STEEL)
    sheet(f, "desk-spine", "desk", [(-.03, -.03), (.03, -.03), (.018, .06), (.016, .25), (-.016, .25), (-.018, .06)], -.034, .014, BB, STEEL)
    for leaf, s in (("leaf-r", -1), ("leaf-l", 1)):
        sheet(f, f"{leaf}-plate", leaf, [(.02, 0), (.25, 0), (.25, .185 * s), (.205, .235 * s), (.02, .235 * s)], -.007, .007, TE, STEEL)
        shelf(f, f"{leaf}-lip", leaf, [(0, .007), (.235 * s, .007), (.235 * s, -.036), (0, -.036)], -.004, .02, MU, STEEL)
    order(f, {"fallboard-flap": "fallboard"})
    drawn = decisions(
        ("Stencil: the orange pyramid with its mustard front and dark hat on a dark piano box with teal fields and a mustard key line; beside it the mast with two teal leaves over a mustard ledge.", "Schablone: die orange Pyramide mit senfgelber Front und dunklem Hut auf einem dunklen Klavierkasten mit petrolfarbenen Feldern und senfgelber Tastenlinie; daneben der Mast mit zwei petrolfarbenen Flügeln über senfgelber Leiste."),
        ("Outer envelope as in the realistic 1:200. Metronome plinth 128 x 26 mm (true 115 x 15), shell walls 12 mm (true 5), cap 64 mm wide at the eave (true 50); pendulum a wedge 22 to 12 mm wide and 82 mm long (true 2.4 and 112); fork 48 mm wide and 23 mm thick (true 18 and 6). Mast 44 to 36 mm (true 19), upper tube 28 mm (true 13), legs 40 to 20 mm (true 10), leaves 14 mm (true 1.2), ledges 24 mm. Piano sides 55 mm, top and back 40 mm (true 30, 25 and 20), key line 55 mm (true 35), front legs 64 to 42 mm (true 50); the worn patch on the top is enlarged to 235 x 228 mm.", "Aussenmasse wie in der realistischen Fassung 1:200. Metronomsockel 128 x 26 mm (wahr 115 x 15), Wände 12 mm (wahr 5), Kappe an der Traufe 64 mm (wahr 50); das Pendel ein Keil von 22 auf 12 mm Breite und 82 mm Länge (wahr 2,4 und 112); die Gabel 48 mm breit und 23 mm stark (wahr 18 und 6). Mast 44 bis 36 mm (wahr 19), oberes Rohr 28 mm (wahr 13), Beine 40 bis 20 mm (wahr 10), Flügel 14 mm (wahr 1,2), Leisten 24 mm. Klavierseiten 55 mm, Deckel und Rückwand 40 mm (wahr 30, 25 und 20), Tastenlinie 55 mm (wahr 35), Vorderbeine 64 bis 42 mm (wahr 50); die matte Stelle auf dem Deckel ist auf 235 x 228 mm vergrössert."),
        ("Against 1:100: the scale of the metronome is a plain dark board without rungs, rod and weight one cream wedge on the pendulum bone (the 12 mm travel of the weight is 0.06 mm on paper), the fork a paddle without slot, the pedals one plate, the two upper fields one.", "Gegenüber 1:100: die Skala des Metronoms ist eine glatte dunkle Tafel ohne Sprossen, Stab und Gewicht ein cremefarbener Keil am Pendelknochen (die 12 mm Weg des Gewichts sind 0,06 mm auf Papier), die Gabel ein Paddel ohne Schlitz, die Pedale eine Platte, die beiden oberen Felder eins."),
        ("Scale rungs, chipped corner, leg hub, clamp collar, worn key slip.", "Skalensprossen, abgestossene Ecke, Beinnabe, Klemmring, abgegriffene Schlossleiste."))
    modelled = decisions(
        ("The stencil in the round, unlit solids of four inks and cream for the pendulum.", "Die Schablone als Körper, unbeleuchtete Volumen in vier Farben und Creme für das Pendel."),
        ("Squared lofts for the metronome and the piano legs, round lofts for the stand, plates for everything else.", "Kantige Lofts für Metronom und Klavierbeine, runde Lofts für das Pult, Platten für alles Übrige."),
        ("The niche is still a recess 20 to 46 mm deep behind the cover, so the metronome opens in use.", "Die Nische ist noch eine 20 bis 46 mm tiefe Vertiefung hinter dem Deckel, das Metronom öffnet sich also im Gebrauch."),
        ("Rungs, hub and collar have no solid.", "Sprossen, Nabe und Klemmring haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    cheek = [(0, .29), (1.13, .29), (1.13, -.07), (.87, -.07), (.77, -.28), (.59, -.28), (.55, -.07), (0, -.07)]
    shelf(f, "side-left", "piano", cheek, -.725, -.64, TE, LACQUER)
    shelf(f, "side-right", "piano", cheek, .64, .725, TE, LACQUER)
    f.board("top-lid", "piano", [(-.725, -.07), (.725, -.07), (.725, .29), (-.725, .29)], 1.13, 1.21, BB, LACQUER, 0)
    sheet(f, "front-panel", "piano", [(-.64, 0), (.64, 0), (.64, 1.13), (-.64, 1.13)], -.05, .025, BB, LACQUER)
    sheet(f, "upper-field", "piano", [(-.56, .85), (.56, .85), (.56, 1.08), (-.56, 1.08)], -.07, -.05, TE, LACQUER)
    sheet(f, "lower-field", "piano", [(-.56, .1), (.56, .1), (.56, .52), (-.56, .52)], -.07, -.05, TE, LACQUER)
    shelf(f, "keyboard", "piano", [(.59, -.05), (.59, -.28), (.68, -.28), (.79, -.12), (.79, -.05)], -.64, .64, MU, LACQUER)
    sheet(f, "back", "piano", [(-.64, 0), (.64, 0), (.64, 1.13), (-.64, 1.13)], .215, .29, OR, LACQUER)
    for i, x in enumerate((-.68, .68)):
        tower(f, f"leg-front-{i + 1}", "piano", [(0, x - .032, x + .032, -.274, -.21), (.59, x - .045, x + .045, -.28, -.19)], BB, LACQUER)
    tower(f, "shell-left", "metronome", [(0, -.066, -.04, -.056, .066), (.17, -.036, -.015, -.028, .034)], OR, WALNUT, M)
    tower(f, "shell-right", "metronome", [(0, .04, .066, -.056, .066), (.17, .015, .036, -.028, .034)], OR, WALNUT, M)
    tower(f, "shell-back", "metronome", [(0, -.04, .04, -.006, .066), (.17, -.015, .015, -.006, .034)], OR, WALNUT, M)
    tower(f, "cap", "metronome", [(.17, -.04, .04, -.036, .038), (.215, -.015, .015, -.015, .015)], BB, WALNUT, M)
    sheet(f, "cover-board", "cover", [(-.044, -.012), (.044, -.012), (.018, .156), (-.018, .156)], -.012, 0, MU, WALNUT)
    f.limb("pendulum", "pendulum", [(-.03, 0, .01, .02, 8), (.08, 0, .008, .008, 8)], CR, RUBBED, 0)
    f.board("fork", "fork", [(0, -.022), (.13, -.036), (.13, .036), (0, .022)], -.003, .035, MU, STEEL, 0)
    round_bar(f, "lower-tube", "stand", [(.075, .034), (.62, .026)], TE, STEEL)
    for leg in LEGS:
        f.limb(f"{leg}-tube", leg, [(-.02, 0, .03, .03, 2), (.2684, .0105, .015, .015, 2)], BB, STEEL, 0)
    round_bar(f, "upper-tube", "upper", [(.24, .022), (.8, .02)], MU, STEEL)
    sheet(f, "desk-ledge", "desk", [(-.249, -.014), (.249, -.014), (.249, .03), (-.249, .03)], -.055, .006, MU, STEEL)
    sheet(f, "leaf-r-plate", "leaf-r", [(.028, .01), (.25, .01), (.25, -.17), (.19, -.235), (.028, -.235)], -.013, .013, TE, STEEL)
    sheet(f, "leaf-l-plate", "leaf-l", [(.028, -.01), (.25, -.01), (.25, .17), (.19, .235), (.028, .235)], -.013, .013, TE, STEEL)
    order(f, {})
    drawn = decisions(
        ("Pictogram: a teal and brown-black piano with a mustard keyboard step, the small orange and mustard pyramid under its dark tip on top, and a mast with a teal book of two leaves on three dark legs.", "Piktogramm: ein Klavier in Petrol und Braunschwarz mit senfgelber Tastenstufe, darauf die kleine orange und senfgelbe Pyramide unter dunkler Spitze, und ein Mast mit einem petrolfarbenen Buch aus zwei Flügeln auf drei dunklen Beinen."),
        ("Outer envelope as in the realistic 1:500. Piano sides 85 mm, top 80 mm, front and back 75 mm (true 20 to 30), front legs 90 to 64 mm (true 50). The metronome is widened to 132 mm at its foot and 80 mm under the tip (true 115 and 50), its height stays 215 mm; cover 88 to 36 mm wide; pendulum a wedge 40 to 16 mm wide (true 2.4); fork a wedge 72 mm wide and 38 mm thick (true 18 and 6). Mast 68 to 52 mm, upper tube 44 to 40 mm, legs 60 to 30 mm (true 19, 13 and 10), leaves 26 mm, one ledge bar 44 x 61 mm.", "Aussenmasse wie in der realistischen Fassung 1:500. Klavierseiten 85 mm, Deckel 80 mm, Front und Rückwand 75 mm (wahr 20 bis 30), Vorderbeine 90 bis 64 mm (wahr 50). Das Metronom ist am Fuss auf 132 mm und unter der Spitze auf 80 mm verbreitert (wahr 115 und 50), seine Höhe bleibt 215 mm; Deckel 88 bis 36 mm breit; das Pendel ein Keil von 40 auf 16 mm Breite (wahr 2,4); die Gabel ein Keil von 72 mm Breite und 38 mm Stärke (wahr 18 und 6). Mast 68 bis 52 mm, oberes Rohr 44 bis 40 mm, Beine 60 bis 30 mm (wahr 19, 13 und 10), Flügel 26 mm, eine Leiste von 44 x 61 mm."),
        ("Against 1:200: keybed and fallboard are one mustard step, the metronome stands without plinth and its niche is a plain orange recess, both ledges are one bar on the desk bone, spine and head go into the leaves, all fields have sharp corners.", "Gegenüber 1:200: Spieltisch und Klappe sind eine senfgelbe Stufe, das Metronom steht ohne Sockel und seine Nische ist eine schlichte orange Vertiefung, beide Leisten sind ein Stab am Pultknochen, Mittelsteg und Kopf gehen in den Flügeln auf, alle Felder haben scharfe Ecken."),
        ("Pedals, bottom board, the worn patch on the piano top and every other trace of use; the sliding weight stays part of the pendulum.", "Pedale, Bodenbrett, die matte Stelle auf dem Klavierdeckel und jede andere Gebrauchsspur; das Schiebegewicht bleibt Teil des Pendels."))
    modelled = decisions(
        ("The pictogram in the round, unlit solids.", "Das Piktogramm als Körper, unbeleuchtete Volumen."),
        ("Plates for piano, cover, leaves and fork, squared lofts for metronome and piano legs, round lofts for the stand.", "Platten für Klavier, Deckel, Flügel und Gabel, kantige Lofts für Metronom und Klavierbeine, runde Lofts für das Pult."),
        ("Cover, pendulum, fork, upper tube, legs, desk and leaves still move on their own bones.", "Deckel, Pendel, Gabel, oberes Rohr, Beine, Pult und Flügel bewegen sich weiterhin an ihren eigenen Knochen."),
        ("The piano case is open below, where nobody sees it.", "Das Klaviergehäuse ist unten offen, wo es niemand sieht."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
