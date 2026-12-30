"""🪟️ Retro: nine reclaimed insulating glass units strapped on a steel A-frame, the tenth loose in front of them, its new timber frame on the ground, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/reclaimed-glazing-rack.md
"""
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "reclaimed-glazing-rack", "🧱️components/reclaimed-glazing-rack"
GLASS, SEAL, SILICONE, STEEL, RUBBER, STRAP, TIMBER, BLOCK = "float-glass", "edge-seal", "sealant-remnant", "rack-steel", "epdm-rubber", "strap-polyester", "frame-timber", "setting-block"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the reclaimed glazing rack: tapering teal posts on brown-black sled runners, mustard ties, burnt-orange seats and straps; the glass as cream panes between brown-black edge seals, the outermost pane of the back pack mustard, the loose unit with a teal glint; the new frame in mustard and burnt orange.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Glasbocks gezeichnet: verjüngte petrolfarbene Pfosten auf braunschwarzen Schlittenkufen, senfgelbe Riegel, gebranntorange Auflager und Gurte; das Glas als cremefarbene Scheiben zwischen braunschwarzen Randverbünden, die äusserste Scheibe des hinteren Pakets senfgelb, die lose Einheit mit petrolfarbenem Glanzstreifen; der neue Rahmen in Senfgelb und gebranntem Orange."}
SIDES = ((1, "front"), (-1, "back"))
HANDS = ((-1, "right"), (1, "left"))


def lean(s, points):
    """📐️ World points (ahead, up) of points (u up the leaning glass from the seat, d outwards from the rubber) on the front (1) or back (-1) side."""
    return [(.55 + s * (.41122 - .08716 * u + .99619 * d), .15212 + .99619 * u + .08716 * d) for u, d in points]


def tilt(f, id, bone, s, points, z0, z1, ink, material, z, **kw):
    """🧱️ A plate with an outline on the leaning side frame, swept across from z0 to z1."""
    f.slab(id, bone, lean(s, points), z0, z1, ink, material, z, **kw)


def sheet(f, id, bone, s, u0, u1, d0, d1, half, ink, material, z, **kw):
    """📄️ A leaning sheet of the pack: from u0 to u1 up the glass, d0 to d1 across it, half its width."""
    tilt(f, id, bone, s, [(u0, d0), (u1, d0), (u1, d1), (u0, d1)], -half, half, ink, material, z, **kw)


def face(f, id, outline, proud, ink, material, z, **kw):
    """✂️ A cut-out on the outer pane of the loose unit, outline (up the glass, left), standing proud of the pane."""
    f.board(id, "unit", outline, -.024 - proud, -.012, ink, material, z, **kw)


def box(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, z, **kw):
    """📦️ A squared bar in world rest metres."""
    f.slab(id, bone, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, ink, material, z, **kw)


def hand(sign, near, far):
    """🫲️ The lateral span of a part of the right (-1) or left (1) trestle."""
    return (-far, -near) if sign < 0 else (near, far)


def rung(sign, order):
    """🔢️ The paint order of a trestle part: on the left trestle it lies behind everything in the side elevation."""
    return order if sign < 0 else (order[0] - 1.2, *order[1:])


def s50():
    f = Fig(SLUG, FOLDER, 50)
    for sign, tag in HANDS:
        z0, z1 = hand(sign, .575, .625)
        f.slab(f"runner-{tag}", "rack", [(.025, 0), (.2, 0), (.25, .022), (.85, .022), (.9, 0), (1.075, 0), (1.1, .03), (1.1, .1), (.892, .081), (.208, .081), (0, .1), (0, .03)], z0, z1, BB, STEEL, rung(sign, (10.62, 6.4, 1)))
        t0, t1 = hand(sign, .58, .62)
        f.slab(f"mid-tie-{tag}", "rack", [(.262, 1.042), (.838, 1.042), (.832, 1.106), (.6, 1.092), (.5, 1.092), (.268, 1.106)], t0, t1, MU, STEEL, rung(sign, (10.61, 3.4, 3)))
        f.slab(f"head-tie-{tag}", "rack", [(.33, 1.862), (.4, 1.888), (.7, 1.888), (.77, 1.862), (.765, 1.94), (.335, 1.94)], t0, t1, MU, STEEL, rung(sign, (10.61, 3.5, 4.5)))
        for s, side in SIDES:
            front = 5 if s > 0 else 2.8
            tilt(f, f"post-{side}-{tag}", "rack", s, [(-.066, -.088), (1.8, -.058), (1.8, -.014), (-.066, -.014)], z0, z1, TE, STEEL, rung(sign, (10.627, front, 4)))
            tilt(f, f"post-pad-{side}-{tag}", "rack", s, [(0, -.015), (1.77, -.015), (1.785, 0), (0, 0)], z0, z1, BB, RUBBER, rung(sign, (10.626, front + .1, 4.1)), pen=.1)
    f.path("base-tube", "rack", [(.55, .052, -.576, .03), (.55, .052, .576, .03)], TE, STEEL, (9, 4, 1), n=8)
    f.path("top-tube", "rack", [(.55, 1.914, -.581, .026), (.55, 1.914, .581, .026)], MU, STEEL, (9, 3.6, 4.6), n=8)
    for s, side in SIDES:
        front = 6.6 if s > 0 else 1.6
        sheet(f, f"seat-{side}", "rack", s, -.066, -.014, 0, .135, .625, OR, STEEL, (10.625, front, 2))
        sheet(f, f"seat-pad-{side}", "rack", s, -.015, 0, 0, .13, .62, BB, RUBBER, (10.624, front + .02, 2.1), pen=.1)
        for k, u in ((1, .5), (2, 1.5)):
            sheet(f, f"rail-{side}-{k}", "rack", s, u - .022, u + .022, -.055, -.002, .578, TE, STEEL, (9, 4.4 if s > 0 else 2.6, 3.4))
    for k, d in enumerate((.012, .038, .064, .09), 1):
        sheet(f, f"front-seal-{k}", "pack-front", 1, 0, 2, d - .006, d + .006, .6, BB, SEAL, (10.6, 6 + k * .04, 6 + k * .04), pen=.1)
    sheet(f, "front-pane-1", "pack-front", 1, .004, 1.994, 0, .012, .594, CR, GLASS, (10.594, 6.03, 6.03), pen=.1)
    for k, (d0, d1) in enumerate(((.018, .032), (.044, .058), (.07, .084)), 2):
        sheet(f, f"front-pane-{k}", "pack-front", 1, .004, 1.994, d0, d1, .594, CR, GLASS, (10.594, 5.98 + k * .04, 5.98 + k * .04), pen=.1)
    sheet(f, "front-pane-5", "pack-front", 1, .016, 1.984, .09, .102, .584, CR, GLASS, (10.584, 6.18, 6.18), pen=.1)
    for k, d in enumerate((.012, .038, .064, .09, .116), 1):
        sheet(f, f"back-seal-{k}", "pack-back", -1, 0, 2, d - .006, d + .006, .6, BB, SEAL, (10.6, 2.4 - k * .04, 6 + k * .04), pen=.1)
    sheet(f, "back-pane-1", "pack-back", -1, .016, 1.984, 0, .012, .584, CR, GLASS, (10.584, 2.38, 6.03), pen=.1)
    for k, (d0, d1) in enumerate(((.018, .032), (.044, .058), (.07, .084), (.096, .11)), 2):
        sheet(f, f"back-pane-{k}", "pack-back", -1, .004, 1.994, d0, d1, .594, CR, GLASS, (10.594, 2.42 - k * .04, 5.98 + k * .04), pen=.1)
    sheet(f, "back-pane-6", "pack-back", -1, .016, 1.984, .116, .128, .584, MU, GLASS, (10.584, 2.18, 6.22), pen=.1)
    for s, side, reach in ((1, "front", .105), (-1, "back", .131)):
        bone, front = f"strap-{side}", 7 if s > 0 else 1.2
        for k, u in ((1, .725), (2, 1.425)):
            inner = -.09 if k == 1 else -.078
            sheet(f, f"{bone}-{k}-band", bone, s, u, u + .05, reach - .01, reach, .629, OR, STRAP, (10.629, front, 6.5), pen=.13)
            sheet(f, f"{bone}-{k}-rear", bone, s, u, u + .05, inner, inner + .01, .629, OR, STRAP, (10.629, 5.2 if s > 0 else 2.9, 4.2), pen=.13)
            for sign, tag in HANDS:
                z0, z1 = hand(sign, .615, .629)
                tilt(f, f"{bone}-{k}-{tag}", bone, s, [(u, inner), (u + .05, inner), (u + .05, reach), (u, reach)], z0, z1, OR, STRAP, rung(sign, (10.63, front, 6.4)), pen=.13)
    sheet(f, "unit-seal", "unit", 1, 0, 2, .111, .123, .6, BB, SEAL, (10.6, 8, 7), pen=.1)
    sheet(f, "unit-pane-rear", "unit", 1, .016, 1.984, .105, .117, .584, CR, GLASS, (10.584, 7.9, 6.9), pen=.1)
    sheet(f, "unit-pane-face", "unit", 1, .016, 1.984, .117, .129, .584, CR, GLASS, (10.584, 8.1, 7.1), pen=.1)
    face(f, "glint-broad", [(.76, .54), (1.04, .54), (1.92, -.08), (1.92, -.28)], .003, TE, GLASS, (10.5, 8.2, 7.2), pen=.1)
    face(f, "glint-thin", [(.56, .54), (.65, .54), (1.92, -.355), (1.92, -.42)], .003, TE, GLASS, (10.5, 8.2, 7.2), pen=.1)
    for tag, outline in (("side-low", [(.05, .564), (1.12, .564), (1.1, .575), (.05, .575)]), ("side-high", [(1.3, .564), (1.9, .566), (1.94, .575), (1.28, .575)]), ("sill-right", [(.024, -.56), (.036, -.54), (.036, .06), (.024, .1)]), ("sill-left", [(.024, .2), (.036, .22), (.036, .55), (.024, .55)])):
        face(f, f"dirt-{tag}", outline, .004, MU, SILICONE, (10.51, 8.3, 7.3), pen=.1)
    face(f, "label-trace", [(.1, -.5), (.18, -.5), (.18, -.41), (.155, -.38), (.1, -.38)], .004, MU, GLASS, (10.51, 8.3, 7.3), pen=.1)
    for tag, outline in (("edge-low", [(.35, -.598), (.9, -.598), (.93, -.59), (.9, -.572), (.62, -.578), (.4, -.57), (.35, -.58)]), ("edge-high", [(1.02, -.598), (1.55, -.598), (1.55, -.584), (1.4, -.574), (1.2, -.58), (1.05, -.572)]), ("head", [(1.998, -.5), (1.998, .1), (1.984, .1), (1.974, -.06), (1.98, -.24), (1.972, -.42), (1.984, -.5)])):
        face(f, f"silicone-{tag}", outline, .006, OR, SILICONE, (10.61, 8.4, 7.4), pen=.1)
    f.path("scratch", "unit", [(*lean(1, [(1.32, .131)])[0], .12, .004), (*lean(1, [(1.26, .131)])[0], .2, .006), (*lean(1, [(1.21, .131)])[0], .33, .004)], BB, GLASS, (10.4, 8.5, 7.5), role="texture", slender=True, pen=.1)
    f.path("pad-mark", "unit", [(*lean(1, [(.92, .131)])[0], -.37, .004), (*lean(1, [(.96, .131)])[0], -.32, .006), (*lean(1, [(1.03, .131)])[0], -.3, .006), (*lean(1, [(1.09, .131)])[0], -.33, .004)], BB, GLASS, (10.4, 8.5, 7.5), role="texture", slender=True, pen=.1)
    for tag, x, points in (("runner-front", 0, [(1.01, .004), (1.074, .003), (1.097, .032), (1.097, .058), (1.075, .06), (1.058, .034), (1.03, .03)]), ("runner-back", 0, [(.027, .003), (.085, .004), (.07, .024), (.045, .028), (.03, .058), (.003, .062), (.003, .032)]), ("mid-tie", 0, [(.5, 1.044), (.61, 1.044), (.59, 1.064), (.55, 1.072), (.515, 1.06)]), ("head-tie", 0, [(.405, 1.938), (.485, 1.938), (.468, 1.916), (.425, 1.91)])):
        f.slab(f"rust-{tag}", "rack", points, -.628, -.61, OR, STEEL, (10.6275, 6.45, 4.7), pen=.1)
    for tag, s, points in (("post-front", 1, [(1.5, -.061), (1.66, -.0585), (1.63, -.038), (1.57, -.032), (1.52, -.042)]), ("post-back-low", -1, [(.32, -.08), (.46, -.078), (.44, -.056), (.38, -.048), (.335, -.06)]), ("post-back-high", -1, [(1.16, -.066), (1.28, -.064), (1.265, -.044), (1.2, -.04)])):
        tilt(f, f"chip-{tag}", "rack", s, points, -.628, -.61, CR, STEEL, (10.6285, 5.05 if s > 0 else 2.85, 4.05), pen=.1)
    for tag, a, b in (("right", -.44, -.29), ("left", .17, .28)):
        sections = [f.section("rack", (lean(1, [(-.044, .13)])[0][0], lean(1, [(-.044, .13)])[0][1], z), rise, .008, 4, kit.Y, kit.X) for z, rise in ((a, .008), ((a * 2 + b) / 3, .017), (b, .01))]
        f._loft(f"rust-seat-{tag}", "rack", sections, BB, STEEL, (9, 6.62, 2.05), "body", kit.VIEWS, True, {"pen": .1})
    for tag, z0, z1 in (("right", -.34, -.23), ("left", .4, .49)):
        box(f, f"rust-top-tube-{tag}", "rack", .53, .572, 1.93, 1.943, z0, z1, OR, STEEL, (8.9, 3.65, 4.7), pen=.1)
    box(f, "frame-sill", "frame", 1.1, 1.175, 0, .068, -.68, .68, OR, TIMBER, (10.68, 9, 8))
    box(f, "frame-head", "frame", 3.185, 3.26, 0, .068, -.68, .68, OR, TIMBER, (10.68, 8.9, 8))
    for sign, tag in HANDS:
        z0, z1 = hand(sign, .605, .68)
        box(f, f"frame-jamb-{tag}", "frame", 1.175, 3.185, 0, .068, z0, z1, MU, TIMBER, rung(sign, (10.679, 8.95, 8)))
        y0, y1 = hand(sign, .584, .607)
        for part, low, high, front in (("bead", 0, .022, 8.8), ("stop", .046, .068, 7.8)):
            box(f, f"{part}-jamb-{tag}", "frame", 1.193, 3.167, low, high, y0, y1, BB if part == "bead" else OR, TIMBER, rung(sign, (10.5, front, 7.9)), pen=.1)
        b0, b1 = hand(sign, .39, .51)
        box(f, f"setting-block-{tag}", "frame", 1.173, 1.18, .022, .046, b0, b1, BB, BLOCK, (9, 7.7, 7.8), pen=.1)
    for part, low, high, front in (("bead", 0, .022, 8.8), ("stop", .046, .068, 7.8)):
        ink = BB if part == "bead" else OR
        box(f, f"{part}-sill", "frame", 1.173, 1.193, low, high, -.606, .606, ink, TIMBER, (10.5, front, 7.9), pen=.1)
        box(f, f"{part}-head", "frame", 3.167, 3.187, low, high, -.606, .606, ink, TIMBER, (10.5, front, 7.9), pen=.1)
    drawn = decisions(
        ("A glazier's yard as a mid-century print: a teal A on brown-black sled runners, stacks of cream glass striped by dark edge seals, burnt-orange straps, and in front the loose unit as a big cream sheet with a teal glint in its dark border.", "Ein Glaserhof als Druck der Fünfzigerjahre: ein petrolfarbenes A auf braunschwarzen Schlittenkufen, Stapel aus cremefarbenem Glas, gestreift von dunklen Randverbünden, gebranntorange Gurte und davor die lose Einheit als grosses cremefarbenes Blatt mit petrolfarbenem Glanzstreifen im dunklen Rand."),
        ("Posts taper inwards from 74 mm at the seat to 44 mm at the head on the 5 degree line; runners stand on two feet with an arch of 22 mm; ties swell towards the posts; the seal lines are 12 mm between cream stripes of 14 mm, five units on the back against four on the front.", "Pfosten verjüngen sich nach innen von 74 mm am Auflager auf 44 mm am Kopf, auf der 5-Grad-Linie; Kufen stehen auf zwei Füssen mit einem Bogen von 22 mm; Riegel werden zu den Pfosten hin breiter; die Randverbundlinien sind 12 mm zwischen cremefarbenen Streifen von 14 mm, fünf Einheiten hinten gegen vier vorn."),
        ("Neighbouring panes with their interleaf are one cream sheet; the dark border of 16 mm is the edge seal seen through the pane; two diagonal bands stand for the reflection. Silicone remnants are three burnt-orange strips, dirt lines and label mustard, scratch and pad mark thin dark strokes, rust burnt orange, chipped paint cream. The outermost pane at the back is mustard as the one odd pane.", "Benachbarte Scheiben samt Zwischenlage sind ein cremefarbenes Blatt; der dunkle Rand von 16 mm ist der Randverbund durch die Scheibe gesehen; zwei Diagonalbänder stehen für die Spiegelung. Silikonreste sind drei gebranntorange Streifen, Schmutzlinien und Etikett senfgelb, Kratzer und Saugerabdruck dünne dunkle Striche, Rost gebranntorange, abgeplatzte Farbe cremefarben. Die äusserste Scheibe hinten ist als die eine andere Scheibe senfgelb."),
        ("Rubber on the rails, ratchets and hooks of the straps, tube walls, weld seams, the joints of the timber.", "Gummi auf den Querrohren, Ratschen und Haken der Gurte, Rohrwände, Schweissnähte, die Fugen des Holzes."))
    modelled = decisions(
        ("The cut-out in the round: unlit spot colours, every drawn part one solid.", "Der Scherenschnitt im Raum: unbeleuchtete Schmuckfarben, jedes gezeichnete Teil ein Körper."),
        ("Packs are laminates of dark and cream sheets, posts and runners plates with the tapers of the drawing, tubes boxy lofts.", "Pakete sind Schichtungen aus dunklen und cremefarbenen Blättern, Pfosten und Kufen Platten mit den Verjüngungen der Zeichnung, Rohre kantige Lofts."),
        ("Straps are four runs of 10 to 14 mm instead of 3 mm, sunk into the pack; marks stand 3 to 6 mm proud of the pane; bead and stop leave the rebate open for the unit.", "Gurte sind vier Läufe von 10 bis 14 mm statt 3 mm, in das Paket eingelassen; Spuren stehen 3 bis 6 mm vor der Scheibe; Glasleiste und Anschlag lassen den Falz für die Einheit offen."),
        ("The hollow cavity of the units and everything the drawing of this scale omits.", "Der hohle Scheibenzwischenraum und alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100)
    for sign, tag in HANDS:
        z0, z1 = hand(sign, .575, .625)
        f.slab(f"runner-{tag}", "rack", [(.03, 0), (.22, 0), (.26, .025), (.84, .025), (.88, 0), (1.07, 0), (1.1, .035), (1.1, .1), (.89, .082), (.21, .082), (0, .1), (0, .035)], z0, z1, BB, STEEL, rung(sign, (10.62, 6.4, 1)))
        t0, t1 = hand(sign, .58, .62)
        f.slab(f"mid-tie-{tag}", "rack", [(.262, 1.04), (.838, 1.04), (.833, 1.1), (.267, 1.1)], t0, t1, MU, STEEL, rung(sign, (10.61, 3.4, 3)))
        f.slab(f"head-tie-{tag}", "rack", [(.33, 1.855), (.41, 1.88), (.69, 1.88), (.77, 1.855), (.765, 1.94), (.335, 1.94)], t0, t1, MU, STEEL, rung(sign, (10.61, 3.5, 4.5)))
        for s, side in SIDES:
            tilt(f, f"post-{side}-{tag}", "rack", s, [(-.066, -.09), (1.8, -.055), (1.8, 0), (-.066, 0)], z0, z1, TE, STEEL, rung(sign, (10.627, 5 if s > 0 else 2.8, 4)))
    f.path("base-tube", "rack", [(.55, .056, -.576, .03), (.55, .056, .576, .03)], TE, STEEL, (9, 4, 1), n=8)
    f.path("top-tube", "rack", [(.55, 1.91, -.581, .029), (.55, 1.91, .581, .029)], MU, STEEL, (9, 3.6, 4.6), n=8)
    for s, side in SIDES:
        sheet(f, f"seat-{side}", "rack", s, -.066, 0, 0, .135, .625, OR, STEEL, (10.625, 6.6 if s > 0 else 1.6, 2))
        for k, u in ((1, .5), (2, 1.5)):
            sheet(f, f"rail-{side}-{k}", "rack", s, u - .025, u + .025, -.056, -.002, .578, TE, STEEL, (9, 4.4 if s > 0 else 2.6, 3.4))
    sheet(f, "front-pane-inner", "pack-front", 1, .004, 1.99, 0, .018, .592, CR, GLASS, (10.592, 6, 6), pen=.1)
    sheet(f, "front-pane-middle", "pack-front", 1, .004, 1.99, .034, .068, .592, CR, GLASS, (10.592, 6.08, 6.08), pen=.1)
    for k, d in ((1, .026), (2, .076)):
        sheet(f, f"front-seal-{k}", "pack-front", 1, 0, 2, d - .01, d + .01, .6, BB, SEAL, (10.6, 6 + k * .05, 6 + k * .05), pen=.1)
    sheet(f, "front-face", "pack-front", 1, .024, 1.976, .08, .102, .576, CR, GLASS, (10.576, 6.2, 6.2), pen=.1)
    sheet(f, "back-pane-inner", "pack-back", -1, .004, 1.99, 0, .012, .592, CR, GLASS, (10.592, 2.3, 6), pen=.1)
    sheet(f, "back-pane-middle", "pack-back", -1, .004, 1.99, .028, .053, .592, CR, GLASS, (10.592, 2.22, 6.08), pen=.1)
    sheet(f, "back-pane-outer", "pack-back", -1, .004, 1.99, .069, .094, .592, CR, GLASS, (10.592, 2.17, 6.13), pen=.1)
    for k, d in ((1, .02), (2, .061), (3, .102)):
        sheet(f, f"back-seal-{k}", "pack-back", -1, 0, 2, d - .01, d + .01, .6, BB, SEAL, (10.6, 2.3 - k * .05, 6 + k * .05), pen=.1)
    sheet(f, "back-face", "pack-back", -1, .024, 1.976, .106, .128, .576, MU, GLASS, (10.576, 2.1, 6.2), pen=.1)
    for s, side, reach in ((1, "front", .105), (-1, "back", .131)):
        bone, front = f"strap-{side}", 7 if s > 0 else 1.2
        for k, u in ((1, .72), (2, 1.42)):
            sheet(f, f"{bone}-{k}-band", bone, s, u, u + .06, reach - .02, reach, .63, OR, STRAP, (10.629, front, 6.5), pen=.1)
            for sign, tag in HANDS:
                z0, z1 = hand(sign, .61, .63)
                tilt(f, f"{bone}-{k}-{tag}", bone, s, [(u, -.088), (u + .06, -.088), (u + .06, reach), (u, reach)], z0, z1, OR, STRAP, rung(sign, (10.63, front, 6.4)), pen=.1)
    sheet(f, "unit-seal", "unit", 1, 0, 2, .109, .123, .6, BB, SEAL, (10.6, 8, 7), pen=.1)
    sheet(f, "unit-rear", "unit", 1, .024, 1.976, .105, .118, .576, CR, GLASS, (10.576, 7.9, 6.9), pen=.1)
    sheet(f, "unit-face", "unit", 1, .024, 1.976, .113, .129, .576, CR, GLASS, (10.576, 8.1, 7.1), pen=.1)
    face(f, "glint-broad", [(.72, .53), (1.04, .53), (1.91, -.08), (1.91, -.305)], .004, TE, GLASS, (10.5, 8.2, 7.2), pen=.1)
    face(f, "glint-thin", [(.48, .53), (.6, .53), (1.91, -.39), (1.91, -.475)], .004, TE, GLASS, (10.5, 8.2, 7.2), pen=.1)
    face(f, "label-trace", [(.1, -.52), (.2, -.52), (.2, -.41), (.17, -.37), (.1, -.37)], .005, MU, GLASS, (10.51, 8.3, 7.3), pen=.1)
    face(f, "silicone-edge", [(.35, -.599), (1.55, -.599), (1.52, -.57), (1.1, -.574), (.8, -.566), (.38, -.572)], .006, OR, SILICONE, (10.61, 8.4, 7.4), pen=.1)
    f.slab("rust-runner", "rack", [(.98, .004), (1.066, .004), (1.096, .036), (1.096, .07), (1.06, .068), (1.04, .036)], -.63, -.61, OR, STEEL, (10.6275, 6.45, 4.7), pen=.1)
    f.slab("rust-mid-tie", "rack", [(.49, 1.042), (.63, 1.042), (.6, 1.074), (.52, 1.076)], -.63, -.61, OR, STEEL, (10.6275, 3.45, 3.1), pen=.1)
    tilt(f, "chip-post", "rack", -1, [(.3, -.082), (.5, -.078), (.47, -.046), (.34, -.044)], -.63, -.61, CR, STEEL, (10.6285, 2.85, 4.05), pen=.1)
    box(f, "frame-sill", "frame", 1.1, 1.175, 0, .068, -.68, .68, OR, TIMBER, (10.68, 9, 8))
    box(f, "frame-head", "frame", 3.185, 3.26, 0, .068, -.68, .68, OR, TIMBER, (10.68, 8.9, 8))
    for sign, tag in HANDS:
        z0, z1 = hand(sign, .605, .68)
        box(f, f"frame-jamb-{tag}", "frame", 1.175, 3.185, 0, .068, z0, z1, MU, TIMBER, rung(sign, (10.679, 8.95, 8)))
        y0, y1 = hand(sign, .58, .607)
        box(f, f"bead-jamb-{tag}", "frame", 1.2, 3.16, 0, .022, y0, y1, BB, TIMBER, rung(sign, (10.5, 8.8, 7.9)), pen=.1)
    box(f, "bead-sill", "frame", 1.173, 1.2, 0, .022, -.606, .606, BB, TIMBER, (10.5, 8.8, 7.9), pen=.1)
    box(f, "bead-head", "frame", 3.16, 3.187, 0, .022, -.606, .606, BB, TIMBER, (10.5, 8.8, 7.9), pen=.1)
    drawn = decisions(
        ("The glass rack as a poster: teal A with mustard ties on black runners, two striped blocks of glass held by burnt-orange straps, the loose cream sheet with its teal glint, the mustard frame waiting on the ground.", "Der Glasbock als Plakat: petrolfarbenes A mit senfgelben Riegeln auf schwarzen Kufen, zwei gestreifte Glasblöcke in gebranntorangen Gurten, das lose cremefarbene Blatt mit petrolfarbenem Glanz, der senfgelbe Rahmen wartend am Boden."),
        ("Posts taper in one cut from 90 to 55 mm with their rubber included; straps are 60 mm high instead of 50; the dark border of the glass is 24 mm; feet of the runners 190 mm long with an arch of 25 mm between them.", "Pfosten verjüngen sich in einem Schnitt von 90 auf 55 mm einschliesslich Gummi; Gurte sind 60 mm hoch statt 50; der dunkle Rand des Glases ist 24 mm breit; Füsse der Kufen 190 mm lang mit einem Bogen von 25 mm dazwischen."),
        ("Against 1:50: a pack is three cream sheets with two dark lines of 20 mm for four units at the front, four sheets with three lines for five at the back; rubber goes into posts and seats; straps are three runs; one silicone strip instead of three, two rust patches instead of eight, one chip of paint instead of three; the frame keeps its bead alone.", "Gegenüber 1:50: ein Paket ist drei cremefarbene Blätter mit zwei dunklen Linien von 20 mm für vier Einheiten vorn, vier Blätter mit drei Linien für fünf hinten; Gummi geht in Pfosten und Auflager auf; Gurte sind drei Läufe; ein Silikonstreifen statt drei, zwei Rostflecken statt acht, eine Lackabplatzung statt drei; der Rahmen behält nur seine Glasleiste."),
        ("Dirt lines, scratch, pad mark, the stop and the setting blocks, the rear run of the straps and what 1:50 already omits.", "Schmutzlinien, Kratzer, Saugerabdruck, Anschlag und Klötze, der hintere Lauf der Gurte und was schon 1:50 weglässt."))
    modelled = decisions(
        ("The poster cut-out in the round, one solid per drawn part.", "Der Plakat-Scherenschnitt im Raum, ein Körper je gezeichnetem Teil."),
        ("Tapers and thickenings are the numbers of the drawing.", "Verjüngungen und Verdickungen sind die Zahlen der Zeichnung."),
        ("Dark seal sheets lie between the cream sheets and stand 8 mm proud at their edges; the faces are inset panes of 16 to 22 mm; straps are 20 mm thick, sunk into the pack.", "Dunkle Randverbundblätter liegen zwischen den cremefarbenen Blättern und stehen an deren Kanten 8 mm vor; die Ansichtsflächen sind eingesetzte Scheiben von 16 bis 22 mm; Gurte sind 20 mm dick, in das Paket eingelassen."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.13)
    for sign, tag in HANDS:
        z0, z1 = hand(sign, .6, .67)
        f.slab(f"runner-{tag}", "rack", [(.03, 0), (1.07, 0), (1.1, .04), (1.1, .1), (.89, .085), (.21, .085), (0, .1), (0, .04)], z0, z1, BB, STEEL, rung(sign, (10.62, 6.4, 1)))
        t0, t1 = hand(sign, .605, .665)
        f.slab(f"head-tie-{tag}", "rack", [(.335, 1.85), (.765, 1.85), (.765, 1.94), (.335, 1.94)], t0, t1, MU, STEEL, rung(sign, (10.61, 3.5, 4.5)))
        for s, side in SIDES:
            tilt(f, f"post-{side}-{tag}", "rack", s, [(-.066, -.1), (1.8, -.064), (1.8, 0), (-.066, 0)], z0, z1, TE, STEEL, rung(sign, (10.627, 5 if s > 0 else 2.8, 4)))
    f.path("base-tube", "rack", [(.55, .05, -.602, .036), (.55, .05, .602, .036)], TE, STEEL, (9, 4, 1), n=8)
    f.path("top-tube", "rack", [(.55, 1.9, -.606, .036), (.55, 1.9, .606, .036)], MU, STEEL, (9, 3.6, 4.6), n=8)
    for s, side in SIDES:
        sheet(f, f"seat-{side}", "rack", s, -.066, 0, 0, .135, .67, OR, STEEL, (10.625, 6.6 if s > 0 else 1.6, 2))
    sheet(f, "front-body", "pack-front", 1, 0, 1.99, 0, .09, .59, CR, GLASS, (10.592, 6, 6), pen=.1)
    sheet(f, "front-seal", "pack-front", 1, 0, 2, .036, .068, .6, BB, SEAL, (10.6, 6.1, 6.1), pen=.1)
    sheet(f, "front-face", "pack-front", 1, .036, 1.964, .066, .102, .564, CR, GLASS, (10.564, 6.2, 6.2), pen=.1)
    sheet(f, "back-body", "pack-back", -1, 0, 1.99, 0, .1, .59, CR, GLASS, (10.592, 2.3, 6), pen=.1)
    sheet(f, "back-seal", "pack-back", -1, 0, 2, .038, .078, .6, BB, SEAL, (10.6, 2.2, 6.1), pen=.1)
    sheet(f, "back-face", "pack-back", -1, 0, 2, .076, .128, .6, MU, GLASS, (10.601, 2.1, 6.2), pen=.1)
    for s, side, reach in ((1, "front", .105), (-1, "back", .131)):
        for k, u in ((1, .715), (2, 1.415)):
            sheet(f, f"strap-{side}-{k}", f"strap-{side}", s, u, u + .07, .002, reach, .632, OR, STRAP, (10.63, 7 if s > 0 else 1.2, 5.9), pen=.1)
    sheet(f, "unit-seal", "unit", 1, 0, 2, .109, .129, .6, BB, SEAL, (10.6, 8, 7), pen=.1)
    sheet(f, "unit-rear", "unit", 1, .036, 1.964, .105, .12, .564, CR, GLASS, (10.564, 7.9, 6.9), pen=.1)
    face(f, "unit-face", [(.036, -.564), (1.964, -.564), (1.964, .564), (.036, .564)], .003, CR, GLASS, (10.5, 8.1, 7.1), pen=.1)
    face(f, "glint", [(.6, .51), (1.06, .51), (1.88, -.06), (1.88, -.38)], .006, TE, GLASS, (10.5, 8.2, 7.2), pen=.1)
    box(f, "frame-sill", "frame", 1.1, 1.175, 0, .068, -.68, .68, OR, TIMBER, (10.68, 9, 8))
    box(f, "frame-head", "frame", 3.185, 3.26, 0, .068, -.68, .68, OR, TIMBER, (10.68, 8.9, 8))
    for sign, tag in HANDS:
        z0, z1 = hand(sign, .605, .68)
        box(f, f"frame-jamb-{tag}", "frame", 1.175, 3.185, 0, .068, z0, z1, MU, TIMBER, rung(sign, (10.679, 8.95, 8)))
    drawn = decisions(
        ("The rack as a stencil: a teal A with a mustard head on black runners, cream glass at the front, mustard glass at the back, one dark line in each block, orange strap marks, the loose unit as a dark line that opens to a cream sheet with one glint.", "Der Bock als Schablone: ein petrolfarbenes A mit senfgelbem Kopf auf schwarzen Kufen, cremefarbenes Glas vorn, senfgelbes Glas hinten, je eine dunkle Linie im Block, orange Gurtmarken, die lose Einheit als dunkle Linie, die sich zum cremefarbenen Blatt mit einem Glanzstreifen öffnet."),
        ("Posts are widened inwards to 100 mm at the foot and 64 mm at the head, 70 mm across; straps 70 mm; the dark border of the loose unit and of the front pack 36 mm; head tie 90 mm, tubes 72 mm.", "Pfosten sind nach innen auf 100 mm am Fuss und 64 mm am Kopf verbreitert, 70 mm quer; Gurte 70 mm; der dunkle Rand der losen Einheit und des vorderen Pakets 36 mm; Kopfriegel 90 mm, Rohre 72 mm."),
        ("Against 1:100: one dark line of 32 mm at the front and 40 mm at the back stands for all edge seals; the two glints become one broad band; the runner is a plain sled without arch; a strap is one band around the pack.", "Gegenüber 1:100: eine dunkle Linie von 32 mm vorn und 40 mm hinten steht für alle Randverbünde; die zwei Glanzstreifen werden zu einem breiten Band; die Kufe ist ein schlichter Schlitten ohne Bogen; ein Gurt ist ein Band um das Paket."),
        ("Mid ties, rails, the glazing bead, label, silicone, rust and chips and what 1:100 already omits.", "Mittelriegel, Querrohre, Glasleiste, Etikett, Silikon, Rost und Abplatzungen und was schon 1:100 weglässt."))
    modelled = decisions(
        ("The stencil in the round: the open A stays open from both sides.", "Die Schablone im Raum: das offene A bleibt von beiden Seiten offen."),
        ("Widened posts, runners and tubes carry the numbers of the drawing.", "Verbreiterte Pfosten, Kufen und Rohre tragen die Zahlen der Zeichnung."),
        ("Each pack is two cream or mustard sheets with a dark one between them; straps are blocks around the pack whose inside is hidden in it.", "Jedes Paket ist zwei cremefarbene oder senfgelbe Blätter mit einem dunklen dazwischen; Gurte sind Blöcke um das Paket, deren Inneres darin verborgen ist."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    for sign, tag in HANDS:
        z0, z1 = hand(sign, .6, .68)
        f.slab(f"trestle-{tag}", "rack", lean(-1, [(-.06, 0), (1.8, 0)]) + lean(1, [(1.8, 0), (-.06, 0), (-.06, -.105), (1.69, -.08)]) + lean(-1, [(1.69, -.08), (-.06, -.105)]), z0, z1, TE, STEEL, rung(sign, (10.627, 5, 4)))
        f.slab(f"runner-{tag}", "rack", [(.02, 0), (1.08, 0), (1.1, .09), (0, .09)], z0, z1, BB, STEEL, rung(sign, (10.626, 6.4, 1)))
    box(f, "base-tube", "rack", .505, .595, 0, .088, -.602, .602, BB, STEEL, (9, 4, 1.1))
    for s, side in SIDES:
        sheet(f, f"seat-{side}", "rack", s, -.075, 0, 0, .135, .68, OR, STEEL, (10.628, 6.6 if s > 0 else 1.6, 2))
    sheet(f, "pack-front", "pack-front", 1, 0, 2, 0, .102, .6, CR, GLASS, (10.6, 6, 6), pen=.1)
    sheet(f, "pack-back", "pack-back", -1, 0, 2, 0, .128, .6, MU, GLASS, (10.6, 2, 6), pen=.1)
    sheet(f, "unit-seal", "unit", 1, 0, 2, .108, .134, .6, BB, SEAL, (10.61, 8, 7), pen=.1)
    sheet(f, "unit-rear", "unit", 1, .055, 1.945, .102, .12, .545, CR, GLASS, (10.545, 7.9, 6.9), pen=.1)
    face(f, "unit-face", [(.055, -.545), (1.945, -.545), (1.945, .545), (.055, .545)], .008, CR, GLASS, (10.5, 8.1, 7.1), pen=.1)
    face(f, "glint", [(.5, .47), (1.1, .47), (1.8, 0), (1.8, -.4)], .012, TE, GLASS, (10.5, 8.2, 7.2), pen=.1)
    box(f, "frame-sill", "frame", 1.1, 1.18, 0, .075, -.68, .68, OR, TIMBER, (10.68, 9, 8))
    box(f, "frame-head", "frame", 3.18, 3.26, 0, .075, -.68, .68, OR, TIMBER, (10.68, 8.9, 8))
    for sign, tag in HANDS:
        z0, z1 = hand(sign, .6, .68)
        box(f, f"frame-jamb-{tag}", "frame", 1.18, 3.18, 0, .075, z0, z1, MU, TIMBER, rung(sign, (10.679, 8.95, 8)))
    drawn = decisions(
        ("A small sign: the teal A, cream glass on one side, mustard glass on the other, the dark edge of the loose unit, a cream sheet with a glint from ahead.", "Ein kleines Zeichen: das petrolfarbene A, cremefarbenes Glas auf der einen, senfgelbes auf der anderen Seite, die dunkle Kante der losen Einheit, von vorn ein cremefarbenes Blatt mit Glanzstreifen."),
        ("Posts are widened inwards to 105 mm at the foot and 80 mm at the head, 80 mm across; head 110 mm, base tube 90 mm, frame members 80 mm; the loose unit is 32 mm thick instead of 24 mm with a dark border of 55 mm.", "Pfosten sind nach innen auf 105 mm am Fuss und 80 mm am Kopf verbreitert, 80 mm quer; Kopf 110 mm, Bodenrohr 90 mm, Rahmenhölzer 80 mm; die lose Einheit ist 32 mm dick statt 24 mm mit einem dunklen Rand von 55 mm."),
        ("Against 1:200: posts and head are one teal cut-out per trestle, runners plain trapezoids, a pack one block in one ink, the glint one wide band.", "Gegenüber 1:200: Pfosten und Kopf sind je Bock ein petrolfarbener Ausschnitt, Kufen schlichte Trapeze, ein Paket ein Block in einer Farbe, der Glanzstreifen ein breites Band."),
        ("Straps, the top tube, the dark lines in the packs and what 1:200 already omits.", "Gurte, das obere Rohr, die dunklen Linien in den Paketen und was schon 1:200 weglässt."))
    modelled = decisions(
        ("The sign in the round: two open trestles, two leaning blocks, one loose sheet, one frame.", "Das Zeichen im Raum: zwei offene Böcke, zwei lehnende Blöcke, ein loses Blatt, ein Rahmen."),
        ("The widened numbers of the drawing.", "Die verbreiterten Zahlen der Zeichnung."),
        ("Every mass is one plate in one ink; the loose unit is a dark sheet with an inset cream pane on either face.", "Jede Masse ist eine Platte in einer Farbe; die lose Einheit ist ein dunkles Blatt mit je einer eingesetzten cremefarbenen Scheibe auf beiden Seiten."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


for scale in (s50, s100, s200, s500):
    scale()
