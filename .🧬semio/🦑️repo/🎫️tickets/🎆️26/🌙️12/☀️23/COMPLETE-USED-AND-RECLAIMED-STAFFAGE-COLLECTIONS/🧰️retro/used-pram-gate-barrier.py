"""🚧️ Retro: used pram gate barrier, two banded hoops offset across a worn gravel path, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-pram-gate-barrier.md
"""
import math
import sys
from pathlib import Path
K = Path(__file__).resolve().parents[1]
T2 = next(K.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
sys.path.insert(0, str(next(T2.glob("*retro/retro_c_kit.py")).parent))
import retro_c_kit as kit, own
from retro_c_kit import Fig, decisions
kit.STUDY = next(K.glob("*generated")) / "retro" / "study"
kit.CREATED = "2026-12-24"

SLUG, FOLDER = "used-pram-gate-barrier", "🧱️components/used-pram-gate-barrier"
WHITE, RED, SCUFF, RUST, GALV, CONC, GRAVEL = "steel-white-coated", "steel-red-banded", "steel-scuffed-zinc", "steel-rusted", "steel-galvanised-weathered", "concrete-c20", "gravel-water-bound"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)
BOWS = (("a", -1), ("b", 1))
FEET = (("a-outer", -.78, -1.47), ("a-inner", -.78, -.03), ("b-inner", .78, .03), ("b-outer", .78, 1.47))
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used pram gate barrier: two hoops of tapering tube with a wide bend, banded in teal and burnt orange instead of white and red (a cream tube would vanish on the paper), burnt-orange rust feet, the scuffed free end worn bare in brown-black, a thin knee rail (bent on bow A), mustard lock lugs, teal concrete collars with open brown-black sleeves in a mustard gravel path and the worn line as a cream S round the two free ends.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Umlaufsperre gezeichnet: zwei Bügel aus verjüngtem Rohr mit weitem Bogen, in Petrol und Rostorange statt Weiss und Rot gebändert (ein cremefarbenes Rohr verschwände auf dem Papier), rostorange Rostfüsse, das abgewetzte freie Ende blank gescheuert in Braunschwarz, ein dünner Knieholm (an Bügel A verbogen), senfgelbe Schlosslaschen, petrolfarbene Betonkragen mit offenen braunschwarzen Hülsen in einem senfgelben Kiesweg und die Trittspur als cremefarbenes S um die beiden freien Enden."}


def order(near, ahead, up):
    """🧭️ Paint order of a part: the side elevation is seen from -z, the front from +x, the plan from above."""
    return (10 - near, 10 + ahead, 10 + up)


def tube(f, id, bone, stations, ref, ink, material, role="body"):
    """🪈️ One band of a tube through world stations (x, y, z, radius); `ref` is the world axis square to its run, so no section twists in a bend."""
    out = []
    for i, s in enumerate(stations):
        a, b = stations[max(i - 1, 0)], stations[min(i + 1, len(stations) - 1)]
        along = kit.unit(kit.sub(b[:3], a[:3]))
        side = kit.unit(kit.cross(along, ref))
        out.append(f.section(bone, s[:3], s[3], s[3], 2, kit.cross(side, along), side))
    r = max(s[3] for s in stations)
    z = order(min(s[2] for s in stations) - r, max(s[0] for s in stations) + r, max(s[1] for s in stations) + r)
    f._loft(id, bone, out, ink, material, z, role, kit.VIEWS, True, {})


def bend(x, zc, yc, radius, out, n, r):
    """↪️ The quarter bend of a hoop in its own plane: from the post tangent at height yc up to the rail tangent above zc; `out` is the side of the post."""
    return [(x, yc + radius * math.sin(a), zc + out * radius * math.cos(a), r) for a in (math.pi / 2 * i / (n - 1) for i in range(n))]


def ring(zc, xc, r, n):
    """⭕️ A level circle as (across, ahead) points, counter-clockwise like every outline of a level plate."""
    return [(zc + r * math.cos(2 * math.pi * i / n), xc + r * math.sin(2 * math.pi * i / n)) for i in range(n)]


def footing(f, name, xc, zc, hole, base, n):
    """🧱️ One concrete collar with its open socket: a block in the drawing, a plate with a real hole on a closed base in the body."""
    f.slab(f"footing-{name}", "ground", [(xc - .15, 0), (xc + .15, 0), (xc + .15, base[0]), (xc + base[1], -.5), (xc - base[1], -.5), (xc - .15, base[0])], zc - .15, zc + .15, TE, CONC, order(zc - .15, xc + .15, 0), d3=False)
    f.solid(f"footing-{name}", "extrude", "ground", TE, CONC, "body", {"profile": kit.pts([(zc - .15, xc - .15), (zc + .15, xc - .15), (zc + .15, xc + .15), (zc - .15, xc + .15)]), "plane": "zx", "from": -.4, "to": 0, "holes": [kit.pts(ring(zc, xc, hole, n))]})
    f.plate(f"footing-base-{name}", "ground", "xy", [(xc - .15, -.4), (xc + .15, -.4), (xc + .15, base[0]), (xc + base[1], -.5), (xc - base[1], -.5), (xc - .15, base[0])], zc - .15, zc + .15, TE, CONC)


def mouth(f, name, xc, zc, r, n, up):
    """🕳️ The dark socket mouth of the plan, seen when a bow is lifted out."""
    f.flat("plan", f"sleeve-mouth-{name}", "ground", [(a, z) for z, a in ring(zc, xc, r, n)], BB, 10 + up)


def lining(f, name, xc, zc, r, bore, n):
    """🕳️ The dark steel lining of an open socket: a ring in the collar, so a lifted bow leaves a hole that reads from above."""
    f.solid(f"sleeve-mouth-{name}", "extrude", "ground", BB, GALV, "body", {"profile": kit.pts(ring(zc, xc, r, n)), "plane": "zx", "from": -.4, "to": .003, "holes": [kit.pts(ring(zc, xc, bore, n))]})


def gravel(f, top, chamfer):
    """🟨️ The path sample: a slab in the drawing, in the body a plate notched and pierced for the four collars so the sockets stay open."""
    f.slab("path", "path", [(-1.6, top), (1.6, top), (1.6, -.1 + chamfer), (1.6 - chamfer, -.1), (-1.6 + chamfer, -.1), (-1.6, -.1 + chamfer)], -1.5, 1.5, MU, GRAVEL, order(-1.5, 1.6, top), d3=False)
    outline = [(-1.5, -1.6), (1.5, -1.6), (1.5, .63), (1.32, .63), (1.32, .93), (1.5, .93), (1.5, 1.6), (-1.5, 1.6), (-1.5, -.63), (-1.32, -.63), (-1.32, -.93), (-1.5, -.93)]
    holes = [[(-.18, -.93), (.12, -.93), (.12, -.63), (-.18, -.63)], [(-.12, .63), (.18, .63), (.18, .93), (-.12, .93)]]
    f.solid("path", "extrude", "path", MU, GRAVEL, "body", {"profile": kit.pts(outline), "plane": "zx", "from": -.1, "to": top, "holes": [kit.pts(h) for h in holes]})


def s50():
    f = Fig(SLUG, FOLDER, 50)
    gravel(f, -.005, .015)
    f.board("worn-line", "path", [(-1.3, .52), (-1.2, .61), (-1.05, .68), (-.85, .7), (-.62, .65), (-.4, .55), (-.2, .43), (0, .3), (.2, .16), (.4, .05), (.62, -.05), (.85, -.1), (1.05, -.12), (1.2, -.18), (1.3, -.28), (1.3, -.52), (1.2, -.61), (1.05, -.68), (.85, -.7), (.62, -.65), (.4, -.55), (.2, -.43), (0, -.3), (-.2, -.16), (-.4, -.05), (-.62, .05), (-.85, .1), (-1.05, .12), (-1.2, .18), (-1.3, .28)], -.025, -.003, CR, GRAVEL, order(-.7, 1.3, -.003), role="detail")
    for name, xc, zc in FEET:
        footing(f, name, xc, zc, .042, (-.47, .12), 16)
        f.stack(f"sleeve-{name}", "ground", [(-.4, xc, .042, .042, 2), (.004, xc, .042, .042, 2)], BB, GALV, order(zc - .042, xc + .042, .004), zc=zc, d3=False)
        f.solid(f"sleeve-{name}", "extrude", "ground", BB, GALV, "body", {"profile": kit.pts(ring(zc, xc, .042, 16)), "plane": "zx", "from": -.4, "to": .004, "holes": [kit.pts(ring(zc, xc, .031, 16))]})
        mouth(f, name, xc, zc, .031, 16, .006)
    for tag, s in BOWS:
        x, rail, knee = s * .78, f"bow-{tag}-rail", f"bow-{tag}-knee"
        for end, z, low, material in (("outer", s * 1.469, TE, WHITE), ("inner", s * .031, BB, SCUFF)):
            bone = f"bow-{tag}-post-{end}"
            tube(f, f"bow-{tag}-spigot-{end}", bone, [(x, -.4, z, .016), (x, -.372, z, .026), (x, 0, z, .026)], X, TE, GALV)
            tube(f, f"bow-{tag}-post-{end}-1-rust", bone, [(x, 0, z, .0302), (x, .09, z, .0294)], X, OR, RUST)
            tube(f, f"bow-{tag}-post-{end}-2-{'white' if end == 'outer' else 'scuff'}", bone, [(x, .09, z, .0294), (x, .33, z, .0279)], X, low, material)
            tube(f, f"bow-{tag}-post-{end}-3-red", bone, [(x, .33, z, .0279), (x, .58, z, .0263)], X, OR, RED)
            tube(f, f"bow-{tag}-post-{end}-4-white", bone, [(x, .58, z, .0263), (x, .785, z, .025)], X, TE, WHITE)
        tube(f, f"bow-{tag}-bend-outer-red", rail, bend(x, s * 1.279, .785, .19, s, 6, .025), X, OR, RED)
        cuts = [1.279, 1.067, .856, .644, .433, .221]
        for k in range(5):
            tube(f, f"bow-{tag}-top-{k + 1}-{'red' if k % 2 else 'white'}", rail, [(x, .975, s * cuts[k], .025), (x, .975, s * cuts[k + 1], .025)], X, OR if k % 2 else TE, RED if k % 2 else WHITE)
        tube(f, f"bow-{tag}-bend-inner-scuff", rail, bend(x, s * .221, .785, .19, -s, 6, .025)[::-1], X, BB, SCUFF)
        d1, d2 = (.024, .04) if tag == "a" else (0, 0)
        tube(f, f"bow-{tag}-knee-1-white", knee, [(x, .5, s * 1.445, .016), (x + d1, .5, s * .99, .016)], Y, TE, WHITE)
        tube(f, f"bow-{tag}-knee-2-red", knee, [(x + d1, .5, s * .99, .016), (x + d2, .5, s * .75, .016), (x + d1, .5, s * .51, .016)], Y, OR, RED)
        tube(f, f"bow-{tag}-knee-3-white", knee, [(x + d1, .5, s * .51, .016), (x, .5, s * .055, .016)], Y, TE, WHITE)
        f.slab(f"bow-{tag}-lock-lug", f"bow-{tag}-post-outer", [(x - .022, .03), (x + .022, .03), (x + .026, .052), (x + .014, .092), (x - .014, .092), (x - .026, .052)], min(s * 1.495, s * 1.537), max(s * 1.495, s * 1.537), MU, SCUFF, order(s * 1.516 - .021, x + .026, .092))
    x = .78
    f.orb("padlock-shackle", "bow-b-post-outer", (x, .02, 1.524), (.008, .016, .013), BB, SCUFF, order(1.511, x + .008, .036))
    for i, (y0, y1, dx) in enumerate([(.13, .165, .014), (.19, .22, -.012), (.255, .285, .01)]):
        tube(f, f"pedal-scratch-{i + 1}", "bow-b-post-inner", [(x - dx, y0, .0015, .005), (x + dx, y1, .0015, .005)], Z, CR, SCUFF)
    tube(f, "rust-run-1", "bow-b-post-inner", [(x + .0285, .3, .026, .005), (x + .029, .2, .029, .006)], X, OR, RUST)
    tube(f, "rust-run-2", "bow-b-post-inner", [(x + .0285, .25, .046, .005), (x + .0295, .12, .043, .006)], X, OR, RUST)
    f.orb("sticker-residue", "bow-b-rail", (x + .022, .975, .545), (.006, .018, .045), CR, WHITE, order(.5, x + .028, .993), role="detail")
    tube(f, "handlebar-scratch-1", "bow-b-rail", [(x - .012, .994, .25, .005), (x + .012, .994, .3, .005)], Y, BB, SCUFF)
    tube(f, "handlebar-scratch-2", "bow-b-rail", [(x + .013, .994, .33, .005), (x - .01, .994, .39, .005)], Y, BB, SCUFF)
    for i, (gx, gz) in enumerate([(-.6, -.9), (.35, 1.02), (1.25, .55)]):
        f.orb(f"chewing-gum-{i + 1}", "path", (gx, -.004, gz), (.02, .006, .02), CR, GRAVEL, order(gz - .02, gx + .02, .002), role="detail")
    drawn = decisions(
        ("Two hoops as poster cut-outs, offset across the path so the passage is an S: tubes tapering upwards with a wide bend, banded teal and burnt orange (posts: orange rust foot, teal, orange, teal; top rail five bands), the free-end post band and the free-end bend worn bare in brown-black, a thin knee rail in three bands, mustard lock lugs, teal collars with brown-black sleeves in a mustard path, the worn line a cream S.", "Zwei Bügel als Plakatschnitt, versetzt über dem Weg, sodass der Durchgang ein S ist: nach oben verjüngte Rohre mit weitem Bogen, petrol und rostorange gebändert (Pfosten: oranger Rostfuss, Petrol, Orange, Petrol; Oberholm fünf Bänder), das Pfostenband und der Bogen am freien Ende blank gescheuert in Braunschwarz, ein dünner Knieholm in drei Bändern, senfgelbe Schlosslaschen, petrolfarbene Kragen mit braunschwarzen Hülsen in einem senfgelben Weg, die Trittspur ein cremefarbenes S."),
        ("Envelope 3.20 x 3.24 x 1.50 m with 0.50 m below the ground. The tube tapers from 60 mm at the foot to 50 mm at the rail instead of a constant 60 mm, thinned inwards; the bend radius is 190 mm instead of 150 mm; the knee rail is 32 mm instead of 42 mm; the rust foot is 90 mm high instead of 80 mm; the knee rail of bow A is bent 40 mm instead of 25 mm.", "Hüllmass 3,20 x 3,24 x 1,50 m mit 0,50 m unter dem Boden. Das Rohr verjüngt sich von 60 mm am Fuss auf 50 mm am Holm statt durchgehend 60 mm, nach innen; der Bogenradius ist 190 mm statt 150 mm; der Knieholm hat 32 mm statt 42 mm; der Rostfuss ist 90 mm statt 80 mm hoch; der Knieholm von Bügel A ist 40 mm statt 25 mm verbogen."),
        ("White is teal and red is burnt orange; the worn line is one flat cream band of 0.6 m with pointed ends instead of a 25 mm hollow with contours; bare zinc is brown-black and concrete is teal, because cream vanishes on paper; pedal scratches are three cream bars of 10 mm, rust runs two orange drips of 100 and 130 mm, handlebar scratches two bars, the sticker residue one cream patch of 90 x 36 mm, the padlock shackle one dark bead, chewing gum three cream dots of 40 mm; the socket mouth is a dark disc in the plan.", "Weiss ist Petrol und Rot ist Rostorange; die Trittspur ist ein flaches cremefarbenes Band von 0,6 m mit spitzen Enden statt einer 25 mm tiefen Mulde mit Höhenlinien; blankes Zink ist Braunschwarz und Beton ist Petrol, weil Creme auf dem Papier verschwindet; Pedalkratzer sind drei cremefarbene Stäbe von 10 mm, Rostläufe zwei orange Tropfen von 100 und 130 mm, Lenkerkratzer zwei Stäbe, der Kleberrest ein cremefarbener Fleck von 90 x 36 mm, der Schlossbügel eine dunkle Perle, Kaugummi drei cremefarbene Punkte von 40 mm; die Hülsenmündung ist in der Draufsicht eine dunkle Scheibe."),
        ("Weld seams, the padlock body, the tube bore, the torn edge of the sticker, the fourth chewing gum, gravel stipple.", "Schweissnähte, der Schlosskörper, die Rohrbohrung, der Rissrand des Klebers, der vierte Kaugummi, Kiespunktierung."))
    modelled = decisions(
        ("The same cut-out in the round: 68 unlit solids, every band its own loft on the bone of its post, rail or knee rail, so bow A lifts out whole and leaves two open sockets.", "Derselbe Scherenschnitt als Körper: 68 unbeleuchtete Volumen, jedes Band ein eigener Loft am Knochen seines Pfostens, Holms oder Knieholms, sodass Bügel A als Ganzes herausgehoben wird und zwei offene Hülsen zurücklässt."),
        ("Round tubes of 60 to 50 mm through six stations per bend; collars of 300 x 300 x 400 mm with an 84 mm hole on a closed base of 100 mm with cut corners; sleeves are rings of 84 mm with a 62 mm bore standing 4 mm proud; the path plate is 95 mm thick, notched and pierced for the four collars.", "Runde Rohre von 60 bis 50 mm durch sechs Stationen je Bogen; Kragen von 300 x 300 x 400 mm mit 84-mm-Loch auf geschlossenem Sockel von 100 mm mit gebrochenen Ecken; die Hülsen sind Ringe von 84 mm mit 62 mm Bohrung, 4 mm überstehend; die Wegplatte ist 95 mm stark, für die vier Kragen ausgeklinkt und durchbrochen."),
        ("The worn line is a cream plate 2 mm proud of the path instead of a hollow; scratches and rust runs are bars of 10 to 12 mm on the tube, sticker and gum flat ellipsoids.", "Die Trittspur ist eine cremefarbene Platte 2 mm über dem Weg statt einer Mulde; Kratzer und Rostläufe sind Stäbe von 10 bis 12 mm auf dem Rohr, Kleber und Kaugummi flache Ellipsoide."),
        ("The tubes are solid; welds and the padlock body are not modelled.", "Die Rohre sind massiv; Schweissnähte und Schlosskörper sind nicht modelliert."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    gravel(f, -.006, 0)
    f.board("worn-line", "path", [(-1.3, .5), (-1.1, .66), (-.82, .7), (-.45, .57), (0, .3), (.45, .03), (.82, -.1), (1.1, -.14), (1.3, -.3), (1.3, -.5), (1.1, -.66), (.82, -.7), (.45, -.57), (0, -.3), (-.45, -.03), (-.82, .1), (-1.1, .14), (-1.3, .3)], -.03, -.003, CR, GRAVEL, order(-.7, 1.3, -.003), role="detail")
    for name, xc, zc in FEET:
        footing(f, name, xc, zc, .04, (-.46, .11), 12)
        mouth(f, name, xc, zc, .04, 12, .004)
        lining(f, name, xc, zc, .04, .031, 12)
    for tag, s in BOWS:
        x, rail, knee = s * .78, f"bow-{tag}-rail", f"bow-{tag}-knee"
        zo, zi = s * 1.47, s * .03
        tube(f, f"bow-{tag}-spigot-outer", f"bow-{tag}-post-outer", [(x, -.4, zo, .028), (x, 0, zo, .028)], X, TE, GALV)
        tube(f, f"bow-{tag}-post-outer-1-rust", f"bow-{tag}-post-outer", [(x, 0, zo, .03), (x, .1, zo, .03)], X, OR, RUST)
        tube(f, f"bow-{tag}-post-outer-2-white", f"bow-{tag}-post-outer", [(x, .1, zo, .03), (x, .45, zo, .028)], X, TE, WHITE)
        tube(f, f"bow-{tag}-post-outer-3-red", f"bow-{tag}-post-outer", [(x, .45, zo, .028), (x, .794, zo, .026)], X, OR, RED)
        tube(f, f"bow-{tag}-spigot-inner", f"bow-{tag}-post-inner", [(x, -.4, zi, .028), (x, 0, zi, .028)], X, TE, GALV)
        tube(f, f"bow-{tag}-post-inner-1-rust", f"bow-{tag}-post-inner", [(x, 0, zi, .03), (x, .1, zi, .03)], X, OR, RUST)
        tube(f, f"bow-{tag}-post-inner-2-scuff", f"bow-{tag}-post-inner", [(x, .1, zi, .03), (x, .34, zi, .029)], X, BB, SCUFF)
        tube(f, f"bow-{tag}-post-inner-3-white", f"bow-{tag}-post-inner", [(x, .34, zi, .029), (x, .794, zi, .026)], X, TE, WHITE)
        tube(f, f"bow-{tag}-bend-outer-white", rail, bend(x, s * 1.29, .794, .18, s, 5, .026), X, TE, WHITE)
        tube(f, f"bow-{tag}-top-1-red", rail, [(x, .974, s * 1.29, .026), (x, .974, s * .93, .026)], X, OR, RED)
        tube(f, f"bow-{tag}-top-2-white", rail, [(x, .974, s * .93, .026), (x, .974, s * .57, .026)], X, TE, WHITE)
        tube(f, f"bow-{tag}-top-3-red", rail, [(x, .974, s * .57, .026), (x, .974, s * .21, .026)], X, OR, RED)
        tube(f, f"bow-{tag}-bend-inner-scuff", rail, bend(x, s * .21, .794, .18, -s, 5, .026)[::-1], X, BB, SCUFF)
        dent = .04 if tag == "a" else 0
        tube(f, f"bow-{tag}-knee-1-white", knee, [(x, .5, s * 1.445, .018), (x + dent, .5, s * .75, .018)], Y, TE, WHITE)
        tube(f, f"bow-{tag}-knee-2-red", knee, [(x + dent, .5, s * .75, .018), (x, .5, s * .055, .018)], Y, OR, RED)
        f.slab(f"bow-{tag}-lock-lug", f"bow-{tag}-post-outer", [(x - .03, .03), (x + .03, .03), (x + .018, .095), (x - .018, .095)], min(s * 1.495, s * 1.545), max(s * 1.495, s * 1.545), MU, SCUFF, order(s * 1.52 - .025, x + .03, .095))
    f.orb("sticker-residue", "bow-b-rail", (.806, .974, .64), (.012, .022, .05), CR, WHITE, order(.59, .818, .996), role="detail")
    f.orb("rust-run", "bow-b-post-inner", (.808, .2, .04), (.012, .07, .014), OR, RUST, order(.026, .82, .27))
    f.orb("chewing-gum-1", "path", (-.6, -.006, -.9), (.032, .012, .032), CR, GRAVEL, order(-.932, -.568, .006), role="detail")
    f.orb("chewing-gum-2", "path", (.35, -.006, 1.02), (.032, .012, .032), CR, GRAVEL, order(.988, .382, .006), role="detail")
    drawn = decisions(
        ("Poster cut: two offset hoops with a wide bend in fewer, longer bands (outer post: orange rust foot, teal, orange; bend teal; top rail orange, teal, orange), the scuffed post band and the free-end bend in brown-black, the knee rail half teal, half orange and bent on bow A, mustard lugs, teal collars with dark socket mouths in the mustard path and the cream S of the worn line.", "Plakatschnitt: zwei versetzte Bügel mit weitem Bogen in weniger, längeren Bändern (Aussenpfosten: oranger Rostfuss, Petrol, Orange; Bogen Petrol; Oberholm Orange, Petrol, Orange), das abgewetzte Pfostenband und der Bogen am freien Ende in Braunschwarz, der Knieholm halb Petrol, halb Orange und an Bügel A verbogen, senfgelbe Laschen, petrolfarbene Kragen mit dunklen Hülsenmündungen im senfgelben Weg und das cremefarbene S der Trittspur."),
        ("Envelope 3.20 x 3.24 x 1.50 m. The tube tapers from 60 mm to 52 mm, thinned inwards; bend radius 180 mm instead of 150 mm; knee rail 36 mm instead of 42 mm; rust foot 100 mm instead of 80 mm; the lock lug is 60 x 65 x 50 mm instead of 50 x 60 x 40 mm; the socket mouth is 80 mm instead of 70 mm; the bend of the knee rail is 40 mm instead of 25 mm.", "Hüllmass 3,20 x 3,24 x 1,50 m. Das Rohr verjüngt sich von 60 mm auf 52 mm, nach innen; Bogenradius 180 mm statt 150 mm; Knieholm 36 mm statt 42 mm; Rostfuss 100 mm statt 80 mm; die Schlosslasche misst 60 x 65 x 50 mm statt 50 x 60 x 40 mm; die Hülsenmündung 80 mm statt 70 mm; die Verbiegung des Knieholms 40 mm statt 25 mm."),
        ("Against 1:50: post bands merged from four to three, top rail bands from five to three, knee rail bands from three to two, the bend drawn through five stations; sleeves merged into the collars; the worn line has 18 instead of 30 points; small marks counted down from eleven to four and enlarged: one rust run of 28 x 140 mm, the sticker as a cream patch of 100 x 44 mm, two gums of 64 mm.", "Gegenüber 1:50: Pfostenbänder von vier auf drei, Oberholmbänder von fünf auf drei, Knieholmbänder von drei auf zwei zusammengefasst, der Bogen durch fünf Stationen gezeichnet; die Hülsen sind in den Kragen aufgegangen; die Trittspur hat 18 statt 30 Punkte; kleine Spuren von elf auf vier reduziert und vergrössert: ein Rostlauf von 28 x 140 mm, der Kleber als cremefarbener Fleck von 100 x 44 mm, zwei Kaugummis von 64 mm."),
        ("Pedal and handlebar scratches, the padlock shackle, the spigot tip, the third gum.", "Pedal- und Lenkerkratzer, der Schlossbügel, die Spitze des Einsteckendes, der dritte Kaugummi."))
    modelled = decisions(
        ("The cut-out in the round with 50 unlit solids: each band a loft on the bone of its post, rail or knee rail, the collars pierced so the sockets of a lifted bow stay open.", "Der Scherenschnitt als Körper mit 50 unbeleuchteten Volumen: jedes Band ein Loft am Knochen seines Pfostens, Holms oder Knieholms, die Kragen durchbrochen, sodass die Hülsen eines ausgehobenen Bügels offen bleiben."),
        ("Tubes of 60 to 52 mm, knee rail 36 mm; collars of 300 x 300 x 400 mm with an 80 mm hole on a closed base of 100 mm; spigots of 56 mm; the path plate is 94 mm thick, notched and pierced for the collars.", "Rohre von 60 bis 52 mm, Knieholm 36 mm; Kragen von 300 x 300 x 400 mm mit 80-mm-Loch auf geschlossenem Sockel von 100 mm; Einsteckenden von 56 mm; die Wegplatte ist 94 mm stark, für die Kragen ausgeklinkt und durchbrochen."),
        ("The sleeve is one dark ring of 80 mm with a 62 mm bore in the hole of the collar; the worn line is a cream plate 3 mm proud of the path; rust run, sticker and gum are flat ellipsoids half sunk into their surface.", "Die Hülse ist ein dunkler Ring von 80 mm mit 62 mm Bohrung im Loch des Kragens; die Trittspur ist eine cremefarbene Platte 3 mm über dem Weg; Rostlauf, Kleber und Kaugummi sind flache, halb eingelassene Ellipsoide."),
        ("The tubes are solid; scratches, shackle and welds are not modelled.", "Die Rohre sind massiv; Kratzer, Schlossbügel und Schweissnähte sind nicht modelliert."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.13)
    gravel(f, -.008, 0)
    f.board("worn-line", "path", [(-1.3, .42), (-.9, .7), (-.4, .56), (.4, .04), (.9, -.1), (1.3, -.38), (1.3, -.42), (.9, -.7), (.4, -.56), (-.4, -.04), (-.9, .1), (-1.3, .38)], -.03, -.004, CR, GRAVEL, order(-.7, 1.3, -.004), role="detail")
    for name, xc, zc in FEET:
        footing(f, name, xc, zc, .05, (-.45, .1), 8)
        mouth(f, name, xc, zc, .05, 8, .004)
        lining(f, name, xc, zc, .05, .044, 8)
    for tag, s in BOWS:
        x, zo, zi = s * .78, s * 1.455, s * .045
        tube(f, f"bow-{tag}-spigot-outer", f"bow-{tag}-post-outer", [(x, -.4, zo, .04), (x, 0, zo, .04)], X, TE, GALV)
        tube(f, f"bow-{tag}-post-outer-1-rust", f"bow-{tag}-post-outer", [(x, 0, zo, .045), (x, .12, zo, .045)], X, OR, RUST)
        tube(f, f"bow-{tag}-post-outer-2-white", f"bow-{tag}-post-outer", [(x, .12, zo, .045), (x, .76, zo, .04)], X, TE, WHITE)
        tube(f, f"bow-{tag}-spigot-inner", f"bow-{tag}-post-inner", [(x, -.4, zi, .04), (x, 0, zi, .04)], X, TE, GALV)
        tube(f, f"bow-{tag}-post-inner-1-rust", f"bow-{tag}-post-inner", [(x, 0, zi, .045), (x, .12, zi, .045)], X, OR, RUST)
        tube(f, f"bow-{tag}-post-inner-2-scuff", f"bow-{tag}-post-inner", [(x, .12, zi, .045), (x, .38, zi, .043)], X, BB, SCUFF)
        tube(f, f"bow-{tag}-post-inner-3-white", f"bow-{tag}-post-inner", [(x, .38, zi, .043), (x, .76, zi, .04)], X, TE, WHITE)
        tube(f, f"bow-{tag}-rail-red", f"bow-{tag}-rail", bend(x, s * 1.255, .76, .2, s, 4, .04) + bend(x, s * .245, .76, .2, -s, 4, .04)[::-1], X, OR, RED)
        tube(f, f"bow-{tag}-knee-1-white", f"bow-{tag}-knee", [(x, .5, s * 1.42, .028), (x, .5, s * .08, .028)], Y, OR, WHITE)
    drawn = decisions(
        ("Two colour blocks per hoop: teal posts on orange rust feet under one burnt-orange rail that runs through both wide bends, the knee rail orange, the scuffed band of the free-end post in brown-black; teal collars with dark socket mouths in the mustard path and the worn line as a cream S.", "Zwei Farbblöcke je Bügel: petrolfarbene Pfosten auf orangen Rostfüssen unter einem rostorangen Holm, der durch beide weiten Bögen läuft, der Knieholm orange, das abgewetzte Band des freien Pfostens in Braunschwarz; petrolfarbene Kragen mit dunklen Hülsenmündungen im senfgelben Weg und die Trittspur als cremefarbenes S."),
        ("Envelope 3.20 x 3.24 x 1.50 m. Tubes thickened inwards to 90 mm at the foot and 80 mm at the rail (real 60 mm), the knee rail to 56 mm (real 42 mm), the spigots to 80 mm; bend radius 200 mm; rust feet 120 mm high (real 80 mm); the scuffed band reaches from 0.12 to 0.38 m; socket mouths 100 mm (real 70 mm).", "Hüllmass 3,20 x 3,24 x 1,50 m. Rohre nach innen auf 90 mm am Fuss und 80 mm am Holm verdickt (real 60 mm), der Knieholm auf 56 mm (real 42 mm), die Einsteckenden auf 80 mm; Bogenradius 200 mm; Rostfüsse 120 mm hoch (real 80 mm); das abgewetzte Band reicht von 0,12 bis 0,38 m; Hülsenmündungen 100 mm (real 70 mm)."),
        ("Against 1:100: the banding is reduced to posts against rail, 9 instead of 16 parts per bow; both bends and the top rail are one bar through eight stations; the knee rail is one straight bar, its bend on bow A is below the smallest feature; the worn line has 12 points.", "Gegenüber 1:100: die Bänderung ist auf Pfosten gegen Holm reduziert, 9 statt 16 Teile je Bügel; beide Bögen und der Oberholm sind ein Stab durch acht Stationen; der Knieholm ist ein gerader Stab, seine Verbiegung an Bügel A liegt unter dem kleinsten Merkmal; die Trittspur hat 12 Punkte."),
        ("Lock lugs, the scuffed free-end bend, rust run, sticker, chewing gum.", "Schlosslaschen, der abgewetzte Bogen am freien Ende, Rostlauf, Kleber, Kaugummi."))
    modelled = decisions(
        ("32 unlit solids: two hoops of three inks that still lift out of four pierced collars with dark linings.", "32 unbeleuchtete Volumen: zwei Bügel in drei Farben, die sich weiterhin aus vier durchbrochenen, dunkel ausgekleideten Kragen heben lassen."),
        ("Tubes of 90 to 80 mm, knee rail 56 mm, spigots 80 mm in holes of 100 mm; collars of 300 x 300 x 400 mm on closed bases of 100 mm; path plate 92 mm thick, notched and pierced for the collars.", "Rohre von 90 bis 80 mm, Knieholm 56 mm, Einsteckenden 80 mm in Löchern von 100 mm; Kragen von 300 x 300 x 400 mm auf geschlossenen Sockeln von 100 mm; Wegplatte 92 mm stark, für die Kragen ausgeklinkt und durchbrochen."),
        ("The socket holes are octagons; the worn line is a cream plate 4 mm proud of the path.", "Die Hülsenlöcher sind Achtecke; die Trittspur ist eine cremefarbene Platte 4 mm über dem Weg."),
        ("Lugs, small marks and the knee rail bend are not modelled; the tubes are solid.", "Laschen, kleine Spuren und die Verbiegung des Knieholms sind nicht modelliert; die Rohre sind massiv."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    f.slab("path", "path", [(-1.6, -.01), (1.6, -.01), (1.6, -.1), (-1.6, -.1)], -1.5, 1.5, MU, GRAVEL, order(-1.5, 1.6, -.01))
    f.board("worn-line", "path", [(-1.3, .45), (-.9, .7), (-.3, .5), (.3, .12), (.9, -.1), (1.3, -.45), (.9, -.7), (.3, -.5), (-.3, -.12), (-.9, .1)], -.03, -.004, CR, GRAVEL, order(-.7, 1.3, -.004), role="detail")
    for name, xc, zc in FEET:
        f.slab(f"footing-{name}", "ground", [(xc - .15, 0), (xc + .15, 0), (xc + .15, -.5), (xc - .15, -.5)], zc - .15, zc + .15, TE, CONC, order(zc - .15, xc + .15, 0))
    for tag, s in BOWS:
        x, zo, zi = s * .78, s * 1.44, s * .06
        tube(f, f"bow-{tag}-spigot-outer", f"bow-{tag}-post-outer", [(x, -.4, zo, .05), (x, 0, zo, .05)], X, TE, GALV)
        tube(f, f"bow-{tag}-spigot-inner", f"bow-{tag}-post-inner", [(x, -.4, zi, .05), (x, 0, zi, .05)], X, TE, GALV)
        tube(f, f"bow-{tag}-hoop", f"bow-{tag}-rail", [(x, 0, zo, .06)] + bend(x, s * 1.22, .72, .22, s, 3, .06) + bend(x, s * .28, .72, .22, -s, 3, .06)[::-1] + [(x, 0, zi, .06)], X, OR, WHITE)
        tube(f, f"bow-{tag}-knee", f"bow-{tag}-knee", [(x, .5, s * 1.4, .045), (x, .5, s * .1, .045)], Y, TE, RED)
    drawn = decisions(
        ("Two burnt-orange hoops offset across a mustard path, each with a teal knee rail, four teal collars and the cream S of the worn line between them.", "Zwei rostorange Bügel versetzt über einem senfgelben Weg, jeder mit petrolfarbenem Knieholm, vier petrolfarbene Kragen und dazwischen das cremefarbene S der Trittspur."),
        ("Envelope 3.20 x 3.24 x 1.50 m. Tubes 120 mm thick as the print minimum of the asset states (real 60 mm), widened inwards; the knee rail 90 mm (real 42 mm) so it still reads thinner than the hoop; bend radius 220 mm; spigots 100 mm.", "Hüllmass 3,20 x 3,24 x 1,50 m. Rohre 120 mm stark, wie das Druckminimum des Assets vorgibt (real 60 mm), nach innen verbreitert; der Knieholm 90 mm (real 42 mm), damit er weiterhin dünner als der Bügel wirkt; Bogenradius 220 mm; Einsteckenden 100 mm."),
        ("Against 1:200: each hoop is one bar through eight stations in one ink from foot to foot, 4 instead of 9 parts per bow; rust feet and the scuffed band are merged into the hoop; the collars are plain blocks; the worn line has 10 points.", "Gegenüber 1:200: jeder Bügel ist ein Stab durch acht Stationen in einer Farbe von Fuss zu Fuss, 4 statt 9 Teile je Bügel; Rostfüsse und abgewetztes Band sind im Bügel aufgegangen; die Kragen sind schlichte Blöcke; die Trittspur hat 10 Punkte."),
        ("Banding, rust feet, the scuffed band, socket mouths, lugs, all small marks.", "Bänderung, Rostfüsse, das abgewetzte Band, Hülsenmündungen, Laschen, alle kleinen Spuren."))
    modelled = decisions(
        ("14 unlit solids: two orange hoops with teal knee rails standing in a mustard plate.", "14 unbeleuchtete Volumen: zwei orange Bügel mit petrolfarbenen Knieholmen in einer senfgelben Platte."),
        ("Hoops of 120 mm, knee rails of 90 mm, spigots of 100 mm, collars of 300 x 300 x 500 mm, path plate 90 mm thick.", "Bügel von 120 mm, Knieholme von 90 mm, Einsteckenden von 100 mm, Kragen von 300 x 300 x 500 mm, Wegplatte 90 mm stark."),
        ("Collars and path are closed blocks without sockets; the worn line is a cream plate 6 mm proud of the path.", "Kragen und Weg sind geschlossene Blöcke ohne Hülsen; die Trittspur ist eine cremefarbene Platte 6 mm über dem Weg."),
        ("Sockets, rust feet and every mark are not modelled.", "Hülsen, Rostfüsse und sämtliche Spuren sind nicht modelliert."))
    f.write(drawn, modelled)


s50()
s100()
s200()
s500()
