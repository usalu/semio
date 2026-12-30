"""🎼️ Retro: stack of four used orchestra chairs with a pile of four folded music stands on the top seat, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-music-stands-and-chairs.md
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

SLUG, FOLDER = "used-music-stands-and-chairs", "🪑️objects/used-music-stands-and-chairs"
STEEL, PLY, CLOTH, CAP, NICKEL, LACQUER, PAPER = "painted-steel", "beech-plywood", "upholstery", "black-plastic", "nickel-steel", "lacquered-steel", "paper"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used music stands and orchestra chairs: the chairs alternate, one with a brown-black frame and teal pads, the next with a teal frame and burnt-orange pads, so that the stack reads chair by chair; the legs are wedges that thin towards the floor and stay apart. The stands are teal tubes with brown-black tripod legs and a mustard desk plate that tilts on its own bone. Traces of use kept as motifs: the kinked leg of the top stand, the bent corners of the desks, a torn seat front showing mustard foam, a teal patch on the top seat and a cream inventory sticker.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Notenpulte und Orchesterstühle gezeichnet: die Stühle wechseln ab, einer mit braunschwarzem Gestell und petrolfarbenen Polstern, der nächste mit petrolfarbenem Gestell und orangebraunen Polstern, damit der Stapel Stuhl für Stuhl lesbar bleibt; die Beine sind Keile, die zum Boden hin dünner werden und getrennt bleiben. Die Pulte sind petrolfarbene Rohre mit braunschwarzen Dreibeinen und einer senfgelben Pultplatte, die an ihrem eigenen Knochen kippt. Gebrauchsspuren als Motive: das geknickte Bein des obersten Pults, die verbogenen Ecken der Platten, eine aufgerissene Sitzkante mit senfgelbem Schaum, ein petrolfarbener Flicken auf dem obersten Sitz und ein cremefarbener Inventarkleber."}


def slab(f, id, bone, k, points, z0, z1, ink, material, **kw):
    """🪑️ A plate of chair k + 1: its side outline is given for the bottom chair and moved 40 mm ahead and 80 mm up per chair of the stack."""
    p = [(x + .04 * k, y + .08 * k) for x, y in points]
    f.slab(id, bone, p, z0, z1, ink, material, (20 - min(z0, z1) + .001 * k, 20 + max(x for x, _ in p), 20 + max(y for _, y in p)), **kw)


def rod(f, id, bone, x0, x1, y, r0, r1, ink, material):
    """🪈️ A lying tube of a folded stand along the pile, at height y."""
    f.path(id, bone, [(x0, y, 0, r0), (x1, y, 0, r1)], ink, material, (20 + r0, 20 + x1, 20 + y + r0))


def leg(f, id, bone, sections, ink, material, w, y):
    """🦵️ A tripod leg or strut in the frame of its own twisted bone; w is its rest place to the left, y its rest height."""
    f.limb(id, bone, sections, ink, material, (20 - w + .006, 20 + .26, 20 + y))


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    for k in range(4):
        n, c = k + 1, f"chair-{k + 1}"
        frame, pad = (BB, TE) if k % 2 == 0 else (TE, OR)
        for side, z0, z1, r0, r1 in [("l", .215, .235, .14, .16), ("r", -.235, -.215, -.16, -.14)]:
            slab(f, f"front-leg-{n}-{side}", c, k, [(.197, 0), (.211, 0), (.184, .42), (.158, .42)], z0, z1, frame, STEEL)
            slab(f, f"back-leg-{n}-{side}", c, k, [(-.249, 0), (-.235, 0), (-.158, .41), (-.162, .435), (-.252, .85), (-.272, .85), (-.186, .42)], z0, z1, frame, STEEL)
            slab(f, f"stretcher-{n}-{side}", c, k, [(-.17, .4), (.17, .4), (.164, .42), (-.164, .42)], r0, r1, frame, STEEL)
        slab(f, f"seat-board-{n}", c, k, [(-.21, .42), (.21, .42), (.21, .43), (-.21, .43)], -.205, .205, MU, PLY)
        slab(f, f"seat-pad-{n}", c, k, [(-.21, .43), (.21, .43), (.21, .456), (.196, .47), (-.2, .47), (-.21, .462)], -.205, .205, pad, CLOTH)
        slab(f, f"back-board-{n}", c, k, [(-.226, .63), (-.214, .63), (-.258, .836), (-.27, .836)], -.215, .215, MU, PLY)
        slab(f, f"back-pad-{n}", c, k, [(-.214, .642), (-.184, .656), (-.232, .822), (-.257, .83)], -.2, .2, pad, CLOTH)
    slab(f, "seat-tear", "chair-1", 0, [(.07, .466), (.196, .473), (.214, .458), (.214, .436), (.207, .436), (.207, .456), (.194, .467)], -.17, -.03, MU, CLOTH)
    slab(f, "seat-patch", "chair-4", 3, [(-.1, .468), (.08, .468), (.08, .474), (-.1, .474)], .07, .195, TE, CLOTH)
    slab(f, "sticker", "chair-4", 3, [(-.241, .7), (-.254, .76), (-.259, .76), (-.246, .7)], .07, .15, CR, PAPER, role="detail")
    for i, y, s, droop in [(1, .723, 1, .008), (2, .76, -1, .016), (3, .797, 1, .006), (4, .834, 1, .018)]:
        rod(f, f"outer-{i}", f"stand-{i}", -.025, .475, y, .009, .008, TE, NICKEL)
        rod(f, f"clamp-{i}", f"stand-{i}", .445, .475, y, .013, .013, MU, NICKEL)
        rod(f, f"inner-{i}", f"inner-{i}", -.005, .497, y, .006, .006, BB, NICKEL)
        f.slab(f"head-{i}", f"inner-{i}", [(.495, y - .014), (.535, y - .006), (.535, y + .02), (.495, y + .014)], -.015, .015, BB, NICKEL, (20.015, 20.535, 20 + y + .02))
        rod(f, f"sleeve-{i}", f"sleeve-{i}", .24, .27, y, .012, .012, MU, NICKEL)
        for q, w, h in [("a", 0, .014), ("b", .012, -.007), ("c", -.012, -.007)]:
            kink = .04 if (i, q) == (4, "a") else 0
            leg(f, f"leg-{i}-{q}", f"leg-{i}-{q}", [(0, 0, .007, .007, 2, 0), (.21, 0, .006, .006, 2, 0), (.34, 0, .005, .005, 2, kink)], BB, NICKEL, w, y + h)
            leg(f, f"foot-{i}-{q}", f"leg-{i}-{q}", [(.328, 0, .008, .008, 2, kink * .92), (.352, 0, .008, .008, 2, kink * 1.08)], OR, CAP, w, y + h + .001)
            leg(f, f"strut-{i}-{q}", f"strut-{i}-{q}", [(0, 0, .005, .005, 2, 0), (.14, 0, .005, .005, 2, 0)], TE, NICKEL, w, y + h - .001)
        yp = y + .02
        f.board(f"plate-{i}", f"desk-{i}", [(-.04, -.232 * s), (-.032, -.24 * s), (.29, -.24 * s), (.29, .24 * s), (0, .24 * s), (0, .1 * s), (-.04, .1 * s)], 0, .009, MU, LACQUER, (20.24, 20.56, 20 + yp))
        f.slab(f"ear-{i}", f"desk-{i}", [(.52, yp), (.556, yp - droop), (.553, yp - droop - .009), (.52, yp - .009)], min(.1 * s, .24 * s), max(.1 * s, .24 * s), OR, LACQUER, (20.24, 20.556, 20 + yp))
        f.board(f"booklet-{i}", f"desk-{i}", [(-.009, -.21), (.288, -.21), (.288, .21), (-.009, .21)], -.005, 0, CR, PAPER, (20.21, 20.529, 20 + yp + .005))
        f.board(f"ledge-{i}", f"ledge-{i}", [(0, -.24), (.035, -.24), (.035, .24), (0, .24)], .001, .007, OR, LACQUER, (20.241, 20.265, 20 + yp + .011))
    drawn = decisions(
        ("A fan of raked chair frames, alternately brown-black and teal, carries the stepped stack of four seats, alternately teal and burnt orange on a mustard plywood line; on the top seat lies the pile of four folded stands: teal tubes, brown-black tripod legs with burnt-orange foot caps, mustard desk plates with cream booklets.", "Ein Fächer geneigter Stuhlgestelle, abwechselnd braunschwarz und petrol, trägt den gestuften Stapel aus vier Sitzen, abwechselnd petrol und orangebraun auf einer senfgelben Sperrholzlinie; auf dem obersten Sitz liegt der Stoss aus vier gefalteten Pulten: petrolfarbene Rohre, braunschwarze Dreibeine mit orangebraunen Fusskappen, senfgelbe Pultplatten mit cremefarbenen Heften."),
        ("Envelope 0.832 x 0.48 x 1.09 m as built. Every leg is a wedge, 26 mm at the seat and 14 mm at the floor instead of a 20 mm tube; the back pad is a wedge of 33 to 24 mm; the desk plate is 9 mm instead of 1 mm, thickened towards its back; stand legs taper from 14 to 10 mm, struts are 10 mm instead of 8 mm.", "Hüllmass 0,832 x 0,48 x 1,09 m wie gebaut. Jedes Bein ist ein Keil, 26 mm am Sitz und 14 mm am Boden statt eines 20-mm-Rohrs; das Rückenpolster ist ein Keil von 33 bis 24 mm; die Pultplatte misst 9 mm statt 1 mm, zur Rückseite hin verdickt; die Pultbeine verjüngen sich von 14 auf 10 mm, die Streben messen 10 mm statt 8 mm."),
        ("Back leg and back upright are one bent wedge; tube bends are sharp corners; the seat pad has one cut front edge; the two bent corners of a desk are one burnt-orange flap per stand, each with its own droop of 6 to 18 mm.", "Hinterbein und Lehnenholm sind ein geknickter Keil; Rohrbögen sind scharfe Ecken; das Sitzpolster hat eine geschnittene Vorderkante; die zwei verbogenen Ecken einer Platte sind eine orangebraune Lasche je Pult, jede mit eigenem Durchhang von 6 bis 18 mm."),
        ("Glides, plugs, stacking buffers, wing screws, end pieces, the perforation of the desks, chipped enamel as texture.", "Gleiter, Stopfen, Stapelpuffer, Flügelschrauben, Endstücke, die Lochung der Platten, abgeplatzter Lack als Textur."))
    modelled = decisions(
        ("115 unlit solids on the bones of the asset: each chair, tube, leg, strut, desk and ledge moves with its own bone, so that the stack parts and every stand unfolds.", "115 unbeleuchtete Volumen an den Knochen des Objekts: jeder Stuhl, jedes Rohr, Bein, jede Strebe, Platte und Leiste bewegt sich mit dem eigenen Knochen, so dass der Stapel sich teilt und jedes Pult sich entfaltet."),
        ("The same numbers as the drawing: frames 20 mm plates in the planes of the chair sides, seats 410 mm wide between them, desks 480 mm wide and 9 mm thick.", "Dieselben Zahlen wie die Zeichnung: Gestelle als 20-mm-Platten in den Ebenen der Stuhlseiten, Sitze 410 mm breit dazwischen, Platten 480 mm breit und 9 mm stark."),
        ("Traces as parts: the top stand's upper leg kinked 40 mm sideways, the torn seat front of the bottom chair as a mustard wedge 7 mm proud, a teal patch 180 x 125 mm on the top seat, a cream sticker 80 x 60 mm on the top chair's back.", "Spuren als Teile: das obere Bein des obersten Pults 40 mm seitlich geknickt, die aufgerissene Sitzkante des untersten Stuhls als senfgelber Keil 7 mm vorstehend, ein petrolfarbener Flicken 180 x 125 mm auf dem obersten Sitz, ein cremefarbener Kleber 80 x 60 mm an der Lehne des obersten Stuhls."),
        ("Everything the drawing omits; players and sheet music in use are loads at the anchors.", "Alles, was die Zeichnung weglässt; Spielende und Noten im Gebrauch sind Lasten an den Ankern."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.13)
    for k in range(4):
        n, c = k + 1, f"chair-{k + 1}"
        frame, pad = (BB, TE) if k % 2 == 0 else (TE, OR)
        for side, z0, z1 in [("l", .213, .235), ("r", -.235, -.213)]:
            slab(f, f"front-leg-{n}-{side}", c, k, [(.192, 0), (.212, 0), (.186, .42), (.156, .42)], z0, z1, frame, STEEL)
            slab(f, f"back-leg-{n}-{side}", c, k, [(-.25, 0), (-.23, 0), (-.154, .41), (-.16, .44), (-.248, .85), (-.272, .85), (-.188, .42)], z0, z1, frame, STEEL)
        slab(f, f"seat-{n}", c, k, [(-.21, .42), (.21, .42), (.21, .452), (.19, .47), (-.21, .47)], -.21, .21, pad, CLOTH)
        slab(f, f"back-{n}", c, k, [(-.228, .63), (-.186, .65), (-.232, .826), (-.268, .836)], -.213, .213, pad, CLOTH)
    slab(f, "seat-tear", "chair-1", 0, [(.05, .465), (.19, .475), (.215, .452), (.215, .43), (.2, .43)], -.19, -.03, MU, CLOTH)
    slab(f, "seat-patch", "chair-4", 3, [(-.1, .466), (.09, .466), (.09, .476), (-.1, .476)], .06, .2, TE, CLOTH)
    slab(f, "sticker", "chair-4", 3, [(-.238, .69), (-.257, .78), (-.264, .78), (-.245, .69)], .05, .16, CR, PAPER, role="detail")
    for i, y, s, droop in [(1, .723, 1, .01), (2, .76, -1, .018), (3, .797, 1, .01), (4, .834, 1, .02)]:
        rod(f, f"outer-{i}", f"stand-{i}", -.03, .475, y, .011, .01, TE, NICKEL)
        rod(f, f"inner-{i}", f"inner-{i}", 0, .535, y, .008, .012, BB, NICKEL)
        rod(f, f"sleeve-{i}", f"sleeve-{i}", .235, .275, y, .014, .014, MU, NICKEL)
        for q, w, h in [("a", 0, .014), ("b", .014, -.007), ("c", -.014, -.007)]:
            kink = .045 if (i, q) == (4, "a") else 0
            leg(f, f"leg-{i}-{q}", f"leg-{i}-{q}", [(0, 0, .009, .009, 2, 0), (.2, 0, .008, .008, 2, 0), (.35, 0, .007, .007, 2, kink)], BB, NICKEL, w, y + h)
        yp = y + .02
        f.board(f"plate-{i}", f"desk-{i}", [(-.04, -.24 * s), (.29, -.24 * s), (.29, .24 * s), (0, .24 * s), (0, .08 * s), (-.04, .08 * s)], 0, .014, MU, LACQUER, (20.24, 20.56, 20 + yp))
        f.slab(f"ear-{i}", f"desk-{i}", [(.52, yp), (.558, yp - droop), (.552, yp - droop - .014), (.52, yp - .014)], min(.08 * s, .24 * s), max(.08 * s, .24 * s), OR, LACQUER, (20.24, 20.558, 20 + yp))
        f.board(f"booklet-{i}", f"desk-{i}", [(0, -.2), (.25, -.2), (.25, .2), (0, .2)], -.006, 0, CR, PAPER, (20.2, 20.52, 20 + yp + .006))
        f.board(f"ledge-{i}", f"ledge-{i}", [(0, -.24), (.04, -.24), (.04, .24), (0, .24)], .002, .009, OR, LACQUER, (20.241, 20.27, 20 + yp + .013))
    drawn = decisions(
        ("The stack as four coloured steps: teal and burnt-orange seats and backs in turn, on frames that alternate brown-black and teal; on top the striped pile of mustard desk plates, cream booklets and burnt-orange ledges over teal tubes.", "Der Stapel als vier farbige Stufen: Sitze und Lehnen abwechselnd petrol und orangebraun, auf Gestellen abwechselnd braunschwarz und petrol; obenauf der gestreifte Stoss aus senfgelben Pultplatten, cremefarbenen Heften und orangebraunen Leisten über petrolfarbenen Rohren."),
        ("Envelope 0.832 x 0.48 x 1.09 m. Legs are wedges of 30 mm at the seat and 20 mm at the floor, 22 mm across; plywood and pad are one seat of 50 mm and one back wedge of 46 to 36 mm; stand tubes 22 and 16 mm, stand legs 18 to 14 mm, desk plates 14 mm, ledges 40 mm wide.", "Hüllmass 0,832 x 0,48 x 1,09 m. Die Beine sind Keile von 30 mm am Sitz und 20 mm am Boden, 22 mm breit; Sperrholz und Polster sind ein Sitz von 50 mm und ein Lehnenkeil von 46 bis 36 mm; Pultrohre 22 und 16 mm, Pultbeine 18 bis 14 mm, Pultplatten 14 mm, Leisten 40 mm breit."),
        ("Against 1:50: boards and pads merged, stretchers dropped behind the seat, clamp, head and foot caps merged into tube and legs, the head as a thickening of the inner tube, the sleeve kept as a mustard ring of 28 mm that slides down the tube when the legs spread; tear, patch and sticker enlarged to at least 30 mm.", "Gegenüber 1:50: Platten und Polster vereint, Stapelbügel hinter dem Sitz entfallen, Klemme, Kopf und Fusskappen in Rohr und Beine aufgenommen, der Kopf als Verdickung des Innenrohrs, die Muffe bleibt ein senfgelber Ring von 28 mm, der beim Spreizen der Beine am Rohr hinabgleitet; Riss, Flicken und Kleber auf mindestens 30 mm vergrössert."),
        ("Struts, stretchers, plywood lines, glides, plugs, buffers, screws.", "Streben, Stapelbügel, Sperrholzlinien, Gleiter, Stopfen, Puffer, Schrauben."))
    modelled = decisions(
        ("67 unlit solids, six per chair and ten per stand, each on its own bone.", "67 unbeleuchtete Volumen, sechs je Stuhl und zehn je Pult, jedes am eigenen Knochen."),
        ("As drawn: side frames 22 mm plates, seats 420 mm wide, desks 480 x 330 x 14 mm.", "Wie gezeichnet: Seitengestelle als 22-mm-Platten, Sitze 420 mm breit, Platten 480 x 330 x 14 mm."),
        ("The kinked leg of the top stand stands 45 mm aside; tear 10 mm proud in mustard, patch 190 x 140 mm in teal, sticker 110 x 90 mm in cream.", "Das geknickte Bein des obersten Pults steht 45 mm zur Seite; Riss 10 mm vorstehend in Senfgelb, Flicken 190 x 140 mm in Petrol, Kleber 110 x 90 mm in Creme."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for k in range(4):
        n, c = k + 1, f"chair-{k + 1}"
        frame, pad = (BB, TE) if k % 2 == 0 else (TE, OR)
        for side, z0, z1 in [("l", .205, .235), ("r", -.235, -.205)]:
            slab(f, f"front-leg-{n}-{side}", c, k, [(.184, 0), (.212, 0), (.19, .41), (.154, .41)], z0, z1, frame, STEEL)
            slab(f, f"back-leg-{n}-{side}", c, k, [(-.25, 0), (-.222, 0), (-.15, .41), (-.158, .45), (-.238, .85), (-.272, .85), (-.192, .42)], z0, z1, frame, STEEL)
        slab(f, f"seat-{n}", c, k, [(-.21, .41), (.21, .41), (.21, .47), (-.21, .47)], -.205, .205, pad, CLOTH)
        slab(f, f"back-{n}", c, k, [(-.232, .62), (-.18, .64), (-.226, .83), (-.27, .84)], -.205, .205, pad, CLOTH)
    slab(f, "seat-patch", "chair-4", 3, [(-.1, .46), (.1, .46), (.1, .48), (-.1, .48)], .05, .2, TE, CLOTH)
    for i, y in [(1, .723), (2, .76), (3, .797), (4, .834)]:
        rod(f, f"outer-{i}", f"stand-{i}", -.03, .475, y, .016, .014, TE, NICKEL)
        rod(f, f"inner-{i}", f"inner-{i}", 0, .535, y, .012, .016, BB, NICKEL)
        for q, w, h in [("a", 0, .012), ("b", .02, -.006), ("c", -.02, -.006)]:
            kink = .06 if (i, q) == (4, "a") else 0
            leg(f, f"leg-{i}-{q}", f"leg-{i}-{q}", [(0, 0, .012, .012, 2, 0), (.19, 0, .011, .011, 2, 0), (.35, 0, .01, .01, 2, kink)], BB, NICKEL, w, y + h)
        f.board(f"plate-{i}", f"desk-{i}", [(-.04, -.24), (.29, -.24), (.29, .24), (-.04, .24)], -.004, .016, MU, LACQUER, (20.24, 20.56, 20 + y + .024))
        f.board(f"ledge-{i}", f"ledge-{i}", [(0, -.24), (.05, -.24), (.05, .24), (0, .24)], .002, .018, OR, LACQUER, (20.241, 20.27, 20 + y + .025))
    drawn = decisions(
        ("Four chairs still countable: seat and back of one chair share one ink, teal, burnt orange, teal, burnt orange, and the leg wedges alternate brown-black and teal with the open space between front and back legs; the stands are a pile of four mustard plates over dark tubes.", "Vier Stühle bleiben zählbar: Sitz und Lehne eines Stuhls teilen eine Farbe, petrol, orangebraun, petrol, orangebraun, und die Beinkeile wechseln braunschwarz und petrol mit dem offenen Raum zwischen Vorder- und Hinterbeinen; die Pulte sind ein Stoss aus vier senfgelben Platten über dunklen Rohren."),
        ("Envelope 0.832 x 0.48 x 1.09 m. Legs thickened inwards to the carrier minimum: 36 mm at the seat, 28 mm at the floor, 30 mm across; seat one block of 60 mm, back a wedge of 55 to 45 mm; stand tubes 32 and 24 mm, stand legs 24 to 20 mm, desk plates 20 mm instead of 1 mm.", "Hüllmass 0,832 x 0,48 x 1,09 m. Beine nach innen auf das Trägerminimum verdickt: 36 mm am Sitz, 28 mm am Boden, 30 mm breit; der Sitz ein Block von 60 mm, die Lehne ein Keil von 55 bis 45 mm; Pultrohre 32 und 24 mm, Pultbeine 24 bis 20 mm, Pultplatten 20 mm statt 1 mm."),
        ("Against 1:100: bent corner and booklet merged into one rectangular plate per stand, the head into the inner tube, the ledge a burnt-orange bar of 50 x 16 mm that folds out under the plate; the patch enlarged to 200 x 150 mm, the kink to 60 mm.", "Gegenüber 1:100: verbogene Ecke und Heft zu einer rechteckigen Platte je Pult vereint, der Kopf im Innenrohr, die Leiste ein orangebrauner Balken von 50 x 16 mm, der unter der Platte ausklappt; der Flicken auf 200 x 150 mm, der Knick auf 60 mm vergrössert."),
        ("Torn seat front, sticker, bent desk corners, booklets, sleeves and everything omitted at 1:100.", "Aufgerissene Sitzkante, Kleber, verbogene Plattenecken, Hefte, Muffen und alles bei 1:100 Weggelassene."))
    modelled = decisions(
        ("53 unlit solids: six per chair, seven per stand, one patch; the legs stay single wedges so that the stack is not a closed box.", "53 unbeleuchtete Volumen: sechs je Stuhl, sieben je Pult, ein Flicken; die Beine bleiben einzelne Keile, damit der Stapel kein geschlossener Kasten wird."),
        ("As drawn: side frames 30 mm plates, seats 410 x 420 x 60 mm, desks 480 x 330 x 20 mm.", "Wie gezeichnet: Seitengestelle als 30-mm-Platten, Sitze 410 x 420 x 60 mm, Platten 480 x 330 x 20 mm."),
        ("The teal patch stands 10 mm proud of the burnt-orange top seat; neighbouring frames differ in ink instead of in a gap.", "Der petrolfarbene Flicken steht 10 mm über dem orangebraunen obersten Sitz; benachbarte Gestelle unterscheiden sich durch die Farbe statt durch eine Fuge."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    for k in range(4):
        n, c = k + 1, f"chair-{k + 1}"
        frame, pad = (BB, TE) if k % 2 == 0 else (TE, OR)
        for side, z0, z1 in [("l", .195, .235), ("r", -.235, -.195)]:
            slab(f, f"frame-{n}-{side}", c, k, [(-.25, 0), (-.175, 0), (-.13, .34), (.125, .34), (.14, 0), (.212, 0), (.196, .42), (-.15, .42), (-.2, .85), (-.272, .85), (-.2, .42)], z0, z1, frame, STEEL)
        slab(f, f"seat-{n}", c, k, [(-.21, .38), (.21, .38), (.21, .47), (-.21, .47)], -.195, .195, pad, CLOTH)
        slab(f, f"back-{n}", c, k, [(-.24, .6), (-.16, .62), (-.2, .84), (-.27, .85)], -.195, .195, pad, CLOTH)
    for i, y in [(1, .723), (2, .76), (3, .797), (4, .834)]:
        rod(f, f"outer-{i}", f"stand-{i}", -.03, .475, y, .024, .02, TE, NICKEL)
        rod(f, f"inner-{i}", f"inner-{i}", 0, .52, y, .018, .018, BB, NICKEL)
        for q, w, h in [("a", 0, .01), ("b", .03, -.004), ("c", -.03, -.004)]:
            kink = .1 if (i, q) == (4, "a") else 0
            leg(f, f"leg-{i}-{q}", f"leg-{i}-{q}", [(0, 0, .016, .016, 2, 0), (.18, 0, .015, .015, 2, 0), (.339, 0, .014, .014, 2, kink)], BB, NICKEL, w, y + h)
        f.board(f"plate-{i}", f"desk-{i}", [(-.04, -.24), (.325, -.24), (.325, .24), (-.04, .24)], -.004, .026, MU, LACQUER, (20.24, 20.56, 20 + y + .024))
    drawn = decisions(
        ("Pictogram: four stepped bars, teal and burnt orange in turn, with raked backs on arched side frames that alternate brown-black and teal, and one mustard block of desk plates overhanging the front.", "Piktogramm: vier gestufte Balken, abwechselnd petrol und orangebraun, mit geneigten Lehnen auf gebogenen Seitengestellen, abwechselnd braunschwarz und petrol, und ein senfgelber Block aus Pultplatten, der vorn übersteht."),
        ("Envelope 0.832 x 0.48 x 1.09 m, widened inwards only: each side frame is one arched plate with legs of 72 to 75 mm and a rail of 80 mm, 40 mm across; seat 90 mm, back 80 to 70 mm; stand tubes 48 and 36 mm, stand legs 32 to 28 mm, desk plates 30 mm thick and lengthened by the ledge to 365 mm, as the realistic drawing of this scale does.", "Hüllmass 0,832 x 0,48 x 1,09 m, nur nach innen verbreitert: jedes Seitengestell ist eine gebogene Platte mit Beinen von 72 bis 75 mm und einem Holm von 80 mm, 40 mm breit; Sitz 90 mm, Lehne 80 bis 70 mm; Pultrohre 48 und 36 mm, Pultbeine 32 bis 28 mm, Pultplatten 30 mm stark und um die Leiste auf 365 mm verlängert, wie es die realistische Zeichnung dieses Massstabs tut."),
        ("Against 1:200: front leg, back leg and upright of a side are one frame with an open arch; the plates of the pile nearly touch and read as one mustard block; the kink of the top stand's leg is enlarged to 100 mm.", "Gegenüber 1:200: Vorderbein, Hinterbein und Holm einer Seite sind ein Gestell mit offenem Bogen; die Platten des Stosses berühren sich fast und lesen sich als ein senfgelber Block; der Knick am Bein des obersten Pults ist auf 100 mm vergrössert."),
        ("Patch, tear, sticker, bent corners, booklets, ledges, heads and every fitting.", "Flicken, Riss, Kleber, verbogene Ecken, Hefte, Leisten, Köpfe und alle Beschläge."))
    modelled = decisions(
        ("40 unlit solids: four per chair and six per stand, so that in the played pose every chair still stands on its own frames and every stand on three legs.", "40 unbeleuchtete Volumen: vier je Stuhl und sechs je Pult, damit in der Spielpose jeder Stuhl noch auf eigenen Gestellen und jedes Pult auf drei Beinen steht."),
        ("As drawn: side frames 40 mm plates, seats 390 mm wide and 90 mm thick, desks 480 x 365 x 30 mm.", "Wie gezeichnet: Seitengestelle als 40-mm-Platten, Sitze 390 mm breit und 90 mm stark, Platten 480 x 365 x 30 mm."),
        ("The arch under each seat stays open; neighbouring frames differ in ink.", "Der Bogen unter jedem Sitz bleibt offen; benachbarte Gestelle unterscheiden sich durch die Farbe."),
        ("Everything the drawing of this scale omits.", "Alles, was die Zeichnung dieses Massstabs weglässt."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    s50()
    s100()
    s200()
    s500()
