"""🪨️ Retro: reclaimed travertine cladding slabs leaning on edge in a timber A-rack, one slab offered on the near side, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/reclaimed-stone-cladding-slabs.md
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

SLUG, FOLDER = "reclaimed-stone-cladding-slabs", "🧱️components/reclaimed-stone-cladding-slabs"
R, A, B, S = "rack", "stack-a", "stack-b", "slab"
SOILED, SAWN, WOOD = "travertine-weathered", "travertine-sawn", "rack-softwood"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
FULL = [(0, 0), (.9, 0), (.9, .6), (0, .6)]
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the reclaimed stone cladding slabs: cream travertine with mustard weathered faces, the clean cream ghost of a sign with four dark drill holes and teal algae streaks on the offered slab, leaning on a rack of orange sleepers and ridge, mustard seat wedges and brown-black posts and rails.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig der gebrauchten Natursteinplatten gezeichnet: cremefarbener Travertin mit senfgelben verwitterten Sichtflächen, der saubere cremefarbene Abdruck eines Schildes mit vier dunklen Bohrlöchern und petrolfarbene Algenläufer auf der angebotenen Platte, angelehnt an ein Gestell aus orangefarbenen Schwellen und First, senfgelben Keilen und braunschwarzen Pfosten und Riegeln."}


def order(z, x, y):
    """🧭️ Paint order of a part from its near lateral face (the elevation is seen from -z), its forward and its upper face."""
    return (2 - z, x, y)


def sheet(f, id, bone, outline, w0, w1, ink, material, lift=0.0, **kw):
    """🧱️ A leaning plate: its outline (along, up the lean) in the frame of its bone, between two positions across the lean."""
    r = f.rest[bone]
    top = max(r["o"][1] + v * r["v"][1] + w * r["w"][1] for _, v in outline for w in (w0, w1))
    near = min(r["o"][2] + v * r["v"][2] + w * r["w"][2] for _, v in outline for w in (w0, w1))
    f.slab(id, bone, outline, r["o"][2] + w0, r["o"][2] + w1, ink, material, order(near - lift, max(u for u, _ in outline), top + lift), world=False, **kw)


def spot(f, bone, u, v, w):
    """📍️ A point of a leaning bone frame in world rest metres."""
    r = f.rest[bone]
    return tuple(r["o"][i] + u * r["u"][i] + v * r["v"][i] + w * r["w"][i] for i in range(3))


def beam(f, id, x, half, stations, ink, z):
    """🪵️ A timber lying across the rack: sections (left, centre height, half height) of constant half width along the rack."""
    f._loft(id, R, [f.section(R, (x, y, at), half, h, 10, kit.X, kit.Y) for at, y, h in stations], ink, WOOD, z, "body", kit.VIEWS, True, {})


def s50():
    f = Fig(SLUG, FOLDER, 50, pen=.13)
    for i, x in enumerate([.1, .8]):
        f.slab(f"sleeper-{i}", R, [(x - .05, 0), (x + .05, 0), (x + .05, .072), (x + .042, .08), (x - .042, .08), (x - .05, .072)], -.48, .48, OR, WOOD, order(-.48, x + .05, .08))
        beam(f, f"seat-wedge-near-{i}", x, .05, [(-.4235, .109, .029), (-.157, .09, .01)], MU, order(-.4235, x + .05, .138))
        beam(f, f"seat-wedge-far-{i}", x, .05, [(.157, .09, .01), (.4235, .109, .029)], MU, order(.157, x + .05, .138))
        f.path(f"post-near-{i}", R, [(x, .08, -.126, .032), (x, .43, -.078, .029), (x, .78, -.03, .026)], BB, WOOD, order(-.158, x + .032, .78), n=5)
        f.path(f"post-far-{i}", R, [(x, .08, .126, .032), (x, .43, .078, .029), (x, .78, .03, .026)], BB, WOOD, order(.004, x + .032, .78), n=5)
    f.slab("ridge", R, [(.05, .788), (.058, .78), (.842, .78), (.85, .788), (.85, .832), (.842, .84), (.058, .84), (.05, .832)], -.07, .07, OR, WOOD, order(-.07, .85, .84))
    for i, (a, b) in enumerate([(-.42, -.36), (.36, .42)]):
        f.slab(f"base-rail-{i}", R, [(.15, 0), (.75, 0), (.75, .08), (.15, .08)], a, b, BB, WOOD, order(a, .75, .08))
    for k in range(4):
        w = .048 - .042 * k
        sheet(f, f"stock-a-{k}", A, FULL, w + .011, w + .03, CR, SAWN, role="detail")
        sheet(f, f"stock-a-face-{k}", A, FULL, w, w + .011, MU, SOILED)
        for j, u in enumerate([.2, .7]):
            sheet(f, f"lath-a-{k}{j}", A, [(u, 0), (u + .024, 0), (u + .024, .6), (u, .6)], w - .012, w, OR, WOOD)
    for k in range(5):
        w = -.099 + .042 * k
        sheet(f, f"stock-b-{k}", B, FULL, w, w + .019, CR, SAWN, role="detail")
        sheet(f, f"stock-b-face-{k}", B, FULL, w + .019, w + .03, MU, SOILED)
        if k < 4:
            for j, u in enumerate([.2, .7]):
                sheet(f, f"lath-b-{k}{j}", B, [(u, 0), (u + .024, 0), (u + .024, .6), (u, .6)], w + .03, w + .042, OR, WOOD)
    sheet(f, "slab-back", S, [(0, -.3), (.9, -.3), (.9, .272), (.868, .3), (0, .3)], -.004, .015, CR, SAWN, role="detail")
    sheet(f, "slab-face", S, [(0, -.3), (.9, -.3), (.9, .25), (.84, .3), (0, .3)], -.015, -.004, MU, SOILED)
    sheet(f, "sign-ghost", S, [(.3, -.1), (.6, -.1), (.6, .1), (.3, .1)], -.022, -.014, CR, SAWN, lift=.1)
    for i, (u, v) in enumerate([(.33, .07), (.57, .07), (.33, -.07), (.57, -.07)]):
        f.orb(f"drill-hole-{i}", S, spot(f, S, u, v, -.022), (.009, .009, .005), BB, SAWN, order(-.5, u + .009, .9 + v))
    for i, run in enumerate([[(.094, .3), (.118, .3), (.113, .12), (.104, -.02)], [(.236, .3), (.258, .3), (.25, .17)], [(.648, .3), (.674, .3), (.67, .08), (.662, -.12), (.664, -.21)], [(.788, .3), (.812, .3), (.797, .14)], [(.444, -.1), (.468, -.1), (.452, -.27)]]):
        sheet(f, f"algae-streak-{i}", S, run, -.021, -.013, TE, SOILED, lift=.1)
    for i, u in enumerate([.14, .68]):
        sheet(f, f"anchor-slot-{i}", S, [(u, .27), (u + .08, .27), (u + .08, .302), (u, .302)], -.004, .006, BB, SAWN, lift=.02)
    drawn = decisions(
        ("One large mustard slab face with a clean cream sign ghost, four dark drill holes, teal algae streaks and a chipped top corner, leaning on the near side of a narrow A of dark posts on orange sleepers; in the front view two packs of cream slabs with mustard faces and orange laths lean inwards under the orange ridge.", "Eine grosse senfgelbe Plattenfläche mit sauberem cremefarbenem Schildabdruck, vier dunklen Bohrlöchern, petrolfarbenen Algenläufern und abgeschlagener oberer Ecke, angelehnt an die Vorderseite eines schmalen A aus dunklen Pfosten auf orangefarbenen Schwellen; in der Vorderansicht lehnen zwei Pakete cremefarbener Platten mit senfgelben Sichtflächen und orangefarbenen Leisten unter dem orangefarbenen First nach innen."),
        ("Envelope 0.9 x 0.96 x 0.84 m. Posts taper from 64 mm at the sleeper to 52 mm at the ridge; the weathered face is an 11 mm sheet on a 19 mm cream back; the chip is cut 60 x 50 mm into the face and 32 x 28 mm into the back, so the raw stone shows; drill holes are 18 mm (true 14 mm).", "Hüllmass 0,9 x 0,96 x 0,84 m. Die Pfosten verjüngen sich von 64 mm an der Schwelle auf 52 mm am First; die verwitterte Sichtfläche ist eine 11-mm-Schicht auf einem 19 mm starken cremefarbenen Rücken; die Abplatzung ist 60 x 50 mm in die Sichtfläche und 32 x 28 mm in den Rücken geschnitten, so zeigt sich der rohe Stein; die Bohrlöcher messen 18 mm (wahr 14 mm)."),
        ("Each of the ten slabs is a cream back with a mustard face sheet; the sign ghost is a cream plate of 8 mm on the face, the five soiling streaks are teal algae wedges of 24 mm, the two anchor slots of the offered slab dark blocks in its top edge; every lath is an orange strip of 12 mm; seat wedges are mustard.", "Jede der zehn Platten ist ein cremefarbener Rücken mit senfgelber Sichtschicht; der Schildabdruck ist eine cremefarbene 8-mm-Platte auf der Sichtfläche, die fünf Schmutzläufer sind petrolfarbene Algenkeile von 24 mm, die zwei Ankerschlitze der angebotenen Platte dunkle Klötze in ihrer Oberkante; jede Leiste ist ein orangefarbener Streifen von 12 mm; die Sitzkeile sind senfgelb."),
        ("Travertine pores and bedding hatch, the anchor slots of the nine stock slabs and of all bottom edges, the fracture line, nails and end grain of the rack.", "Poren und Lagerschraffur des Travertins, die Ankerschlitze der neun Lagerplatten und aller Unterkanten, die Bruchlinie, Nägel und Hirnholz des Gestells."))
    modelled = decisions(
        ("The same cut-out in the round: 63 unlit solids on rack, two packs and the offered slab.", "Derselbe Scherenschnitt als Körper: 63 unbeleuchtete Volumen an Gestell, zwei Paketen und der angebotenen Platte."),
        ("Leaning plates extruded across their own lean for slabs, faces and laths; posts are square bars through three stations, wedges boxy lofts, sleepers and ridge extruded with cut corners.", "Geneigte Platten, quer zu ihrer eigenen Neigung extrudiert, für Platten, Sichtschichten und Leisten; die Pfosten sind Vierkantstäbe durch drei Stationen, die Keile kantige Lofts, Schwellen und First extrudiert mit gebrochenen Ecken."),
        ("Ghost and streaks stand 6 to 7 mm proud of the face, the drill holes are beads on the ghost, the slots stand 2 mm above the top edge.", "Abdruck und Läufer stehen 6 bis 7 mm vor der Sichtfläche, die Bohrlöcher sind Perlen auf dem Abdruck, die Schlitze stehen 2 mm über der Oberkante."),
        ("Pores, hatch, the slots of the stock slabs and nails have no solid.", "Poren, Schraffur, die Schlitze der Lagerplatten und Nägel haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100, pen=.1)
    for i, x in enumerate([.1, .8]):
        f.slab(f"sleeper-{i}", R, [(x - .05, 0), (x + .05, 0), (x + .05, .08), (x - .05, .08)], -.48, .48, OR, WOOD, order(-.48, x + .05, .08))
        beam(f, f"seat-wedge-near-{i}", x, .05, [(-.4235, .109, .029), (-.157, .095, .015)], MU, order(-.4235, x + .05, .138))
        beam(f, f"seat-wedge-far-{i}", x, .05, [(.157, .095, .015), (.4235, .109, .029)], MU, order(.157, x + .05, .138))
        f.path(f"post-near-{i}", R, [(x, .08, -.126, .032), (x, .78, -.03, .027)], BB, WOOD, order(-.158, x + .032, .78), n=5)
        f.path(f"post-far-{i}", R, [(x, .08, .126, .032), (x, .78, .03, .027)], BB, WOOD, order(.004, x + .032, .78), n=5)
    f.slab("ridge", R, [(.05, .78), (.85, .78), (.85, .84), (.05, .84)], -.07, .07, OR, WOOD, order(-.07, .85, .84))
    for i, (a, b) in enumerate([(-.42, -.36), (.36, .42)]):
        f.slab(f"base-rail-{i}", R, [(.15, 0), (.75, 0), (.75, .08), (.15, .08)], a, b, BB, WOOD, order(a, .75, .08))
    for k, (w0, w1, ink) in enumerate([(.036, .078, CR), (-.006, .036, MU), (-.048, -.006, CR), (-.078, -.048, MU)]):
        sheet(f, f"stock-a-{k}", A, FULL, w0, w1, ink, SAWN if ink == CR else SOILED, role="detail" if ink == CR else "body")
    for k, (w0, w1, ink) in enumerate([(-.099, -.057, MU), (-.057, -.015, CR), (-.015, .027, MU), (.027, .069, CR), (.069, .099, MU)]):
        sheet(f, f"stock-b-{k}", B, FULL, w0, w1, ink, SAWN if ink == CR else SOILED, role="detail" if ink == CR else "body")
    sheet(f, "slab-back", S, [(0, -.3), (.9, -.3), (.9, .26), (.855, .3), (0, .3)], -.004, .027, CR, SAWN, role="detail")
    sheet(f, "slab-face", S, [(0, -.3), (.9, -.3), (.9, .235), (.825, .3), (0, .3)], -.024, -.004, MU, SOILED)
    sheet(f, "sign-ghost", S, [(.3, -.1), (.6, -.1), (.6, .1), (.3, .1)], -.036, -.02, CR, SAWN, lift=.1)
    for i, (u, v) in enumerate([(.34, .06), (.56, .06), (.34, -.06), (.56, -.06)]):
        f.orb(f"drill-hole-{i}", S, spot(f, S, u, v, -.036), (.015, .015, .008), BB, SAWN, order(-.5, u + .015, .9 + v))
    for i, run in enumerate([[(.09, .3), (.13, .3), (.118, .1), (.104, -.04)], [(.64, .3), (.68, .3), (.674, .06), (.662, -.2)]]):
        sheet(f, f"algae-streak-{i}", S, run, -.036, -.02, TE, SOILED, lift=.1)
    for i, u in enumerate([.14, .68]):
        sheet(f, f"anchor-slot-{i}", S, [(u, .26), (u + .08, .26), (u + .08, .303), (u, .303)], -.004, .026, BB, SAWN, lift=.02)
    drawn = decisions(
        ("Poster cut: the mustard slab face with its cream sign ghost, four dark holes and two teal streaks before the dark A of the posts; in the front view the packs are leaning stripes of cream and mustard.", "Plakatschnitt: die senfgelbe Plattenfläche mit cremefarbenem Schildabdruck, vier dunklen Löchern und zwei petrolfarbenen Läufern vor dem dunklen A der Pfosten; in der Vorderansicht sind die Pakete geneigte Streifen in Creme und Senfgelb."),
        ("Envelope 0.9 x 0.96 x 0.84 m. Every stock slab is drawn 42 mm wide with its lath gap (true 30 mm slab and 12 mm gap); the offered slab is 51 mm (true 30 mm): a 31 mm back that closes the gap behind it and a 20 mm face sheet grown 9 mm outwards; drill holes are 30 mm (true 14 mm); posts taper from 64 to 54 mm.", "Hüllmass 0,9 x 0,96 x 0,84 m. Jede Lagerplatte ist mit ihrer Leistenfuge 42 mm breit gezeichnet (wahr 30 mm Platte und 12 mm Fuge); die angebotene Platte misst 51 mm (wahr 30 mm): ein 31-mm-Rücken, der die Fuge dahinter schliesst, und eine 20-mm-Sichtschicht, 9 mm nach aussen gewachsen; die Bohrlöcher messen 30 mm (wahr 14 mm); die Pfosten verjüngen sich von 64 auf 54 mm."),
        ("Against 1:50: back and face sheet of each stock slab are one strip, the strips alternate cream and mustard instead of showing laths; streaks counted down from five to two of 40 mm; the chip grows to 75 x 65 mm; posts have two stations; chamfers of sleepers and ridge are gone.", "Gegenüber 1:50: Rücken und Sichtschicht jeder Lagerplatte sind ein Streifen, die Streifen wechseln zwischen Creme und Senfgelb statt Leisten zu zeigen; die Läufer sind von fünf auf zwei von 40 mm reduziert; die Abplatzung wächst auf 75 x 65 mm; die Pfosten haben zwei Stationen; die Fasen von Schwellen und First entfallen."),
        ("Spacer laths, three of five streaks, all pores and hatch.", "Abstandsleisten, drei von fünf Läufern, alle Poren und Schraffuren."))
    modelled = decisions(
        ("The poster cut in the round: 33 unlit solids.", "Der Plakatschnitt als Körper: 33 unbeleuchtete Volumen."),
        ("Nine leaning strips in two packs, the offered slab as back, face, ghost, holes, streaks and slots; the rack as at 1:50 with plain timbers.", "Neun geneigte Streifen in zwei Paketen, die angebotene Platte als Rücken, Sichtschicht, Abdruck, Löcher, Läufer und Schlitze; das Gestell wie bei 1:50 mit glatten Hölzern."),
        ("Ghost and streaks stand 12 mm proud of the face; 54 % of the 1:50 count, just under the 60 % target, because the laths go at once.", "Abdruck und Läufer stehen 12 mm vor der Sichtfläche; 54 % der Anzahl von 1:50, knapp unter dem Ziel von 60 %, weil die Leisten auf einmal entfallen."),
        ("Laths have no solid.", "Die Leisten haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.1)
    for i, x in enumerate([.1, .8]):
        f.slab(f"sleeper-{i}", R, [(x - .05, 0), (x + .05, 0), (x + .05, .08), (x - .05, .08)], -.48, .48, OR, WOOD, order(-.48, x + .05, .08))
        beam(f, f"seat-wedge-near-{i}", x, .05, [(-.4235, .109, .029), (-.157, .105, .025)], MU, order(-.4235, x + .05, .138))
        beam(f, f"seat-wedge-far-{i}", x, .05, [(.157, .105, .025), (.4235, .109, .029)], MU, order(.157, x + .05, .138))
        f.path(f"post-near-{i}", R, [(x, .08, -.124, .034), (x, .78, -.032, .03)], BB, WOOD, order(-.158, x + .034, .78), n=5)
        f.path(f"post-far-{i}", R, [(x, .08, .124, .034), (x, .78, .032, .03)], BB, WOOD, order(.004, x + .034, .78), n=5)
    f.slab("ridge", R, [(.05, .78), (.85, .78), (.85, .84), (.05, .84)], -.07, .07, OR, WOOD, order(-.07, .85, .84))
    for i, (a, b) in enumerate([(-.42, -.36), (.36, .42)]):
        f.slab(f"base-rail-{i}", R, [(.15, 0), (.75, 0), (.75, .08), (.15, .08)], a, b, BB, WOOD, order(a, .75, .08))
    sheet(f, "pack-a-inner", A, FULL, 0, .078, MU, SOILED)
    sheet(f, "pack-a-outer", A, FULL, -.078, 0, CR, SAWN, role="detail")
    sheet(f, "pack-b-inner", B, FULL, -.099, -.033, MU, SOILED)
    sheet(f, "pack-b-mid", B, FULL, -.033, .033, CR, SAWN, role="detail")
    sheet(f, "pack-b-outer", B, FULL, .033, .099, MU, SOILED)
    sheet(f, "slab", S, [(0, -.3), (.9, -.3), (.9, .22), (.81, .3), (0, .3)], -.023, .027, MU, SOILED)
    sheet(f, "sign-ghost", S, [(.3, -.1), (.6, -.1), (.6, .1), (.3, .1)], -.05, -.02, CR, SAWN, lift=.1)
    drawn = decisions(
        ("Stencil: a mustard slab with a cream ghost field and a cut corner before a dark A on orange sleepers; the packs are two and three leaning bands of cream and mustard.", "Schablone: eine senfgelbe Platte mit cremefarbenem Abdruckfeld und geschnittener Ecke vor einem dunklen A auf orangefarbenen Schwellen; die Pakete sind zwei und drei geneigte Bänder in Creme und Senfgelb."),
        ("Envelope 0.9 x 0.96 x 0.84 m. The offered slab is one 50 mm plate (true 30 mm), grown 8 mm outwards and over the lath gap behind it; pack bands are 78 and 66 mm; posts are 68 to 60 mm (true 60 mm); the inner end of the seat wedges is 50 mm high (true 20 mm); the chip is 90 x 80 mm; the ghost field stands 27 mm proud.", "Hüllmass 0,9 x 0,96 x 0,84 m. Die angebotene Platte ist eine 50-mm-Platte (wahr 30 mm), 8 mm nach aussen und über die Leistenfuge dahinter gewachsen; die Paketbänder messen 78 und 66 mm; die Pfosten 68 bis 60 mm (wahr 60 mm); das innere Ende der Sitzkeile ist 50 mm hoch (wahr 20 mm); die Abplatzung misst 90 x 80 mm; das Abdruckfeld steht 27 mm vor."),
        ("Against 1:100: the four and five stock strips are two and three bands; back and face of the offered slab are one mustard plate; the sign ghost stays as the one cream accent without its holes.", "Gegenüber 1:100: die vier und fünf Lagerstreifen sind zwei und drei Bänder; Rücken und Sichtschicht der angebotenen Platte sind eine senfgelbe Platte; der Schildabdruck bleibt als einziger cremefarbener Akzent ohne seine Löcher."),
        ("Drill holes, algae streaks, anchor slots.", "Bohrlöcher, Algenläufer, Ankerschlitze."))
    modelled = decisions(
        ("The stencil in the round: 20 unlit solids in burnt orange, mustard and brown-black with cream stone.", "Die Schablone als Körper: 20 unbeleuchtete Volumen in Orange, Senfgelb und Braunschwarz mit cremefarbenem Stein."),
        ("Five leaning bands, one offered plate with its ghost field, the rack of thirteen timbers.", "Fünf geneigte Bänder, eine angebotene Platte mit ihrem Abdruckfeld, das Gestell aus dreizehn Hölzern."),
        ("The void of the A stays open; the offered slab keeps its own bone.", "Die Öffnung des A bleibt frei; die angebotene Platte behält ihren eigenen Knochen."),
        ("Holes, streaks and slots have no solid.", "Löcher, Läufer und Schlitze haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.07)
    for i, x in enumerate([.1, .8]):
        beam(f, f"sleeper-{i}", x, .05, [(-.48, .04, .04), (-.4235, .069, .069), (-.158, .05, .05), (-.154, .04, .04), (.154, .04, .04), (.158, .05, .05), (.4235, .069, .069), (.48, .04, .04)], OR, order(-.48, x + .05, .138))
        f.path(f"post-near-{i}", R, [(x, .08, -.119, .0375), (x, .77, -.036, .0375)], BB, WOOD, order(-.157, x + .0375, .78), n=5)
        f.path(f"post-far-{i}", R, [(x, .08, .119, .0375), (x, .77, .036, .0375)], BB, WOOD, order(.004, x + .0375, .78), n=5)
    f.slab("ridge", R, [(.05, .765), (.85, .765), (.85, .84), (.05, .84)], -.07, .07, OR, WOOD, order(-.07, .85, .84))
    sheet(f, "pack-a", A, FULL, -.078, .078, CR, SAWN, role="detail", pen=.1)
    sheet(f, "pack-b", B, FULL, -.099, .099, CR, SAWN, role="detail", pen=.1)
    sheet(f, "slab", S, [(0, -.3), (.9, -.3), (.9, .3), (0, .3)], -.048, .027, MU, SOILED)
    drawn = decisions(
        ("Pictogram: a mustard plate before two cream blocks on a dark A with orange sleepers and ridge.", "Piktogramm: eine senfgelbe Platte vor zwei cremefarbenen Blöcken an einem dunklen A mit orangefarbenen Schwellen und First."),
        ("Envelope 0.9 x 0.96 x 0.84 m. The offered slab is widened from 30 to 75 mm and the ridge from 60 to 75 mm, as in the realistic 1:500; posts are 75 mm (true 60 mm), thickened into the void of the A.", "Hüllmass 0,9 x 0,96 x 0,84 m. Die angebotene Platte ist von 30 auf 75 mm verbreitert, der First von 60 auf 75 mm, wie in der realistischen Fassung 1:500; die Pfosten messen 75 mm (wahr 60 mm), in die Öffnung des A hinein verdickt."),
        ("Against 1:200: each pack is one cream block; sleeper and seat wedges are one timber with raised ends; the slab is a plain rectangle without chip and ghost.", "Gegenüber 1:200: jedes Paket ist ein cremefarbener Block; Schwelle und Sitzkeile sind ein Holz mit erhöhten Enden; die Platte ist ein glattes Rechteck ohne Abplatzung und Abdruck."),
        ("Base rails, sign ghost, chip, the bands of the packs.", "Fussriegel, Schildabdruck, Abplatzung, die Bänder der Pakete."))
    modelled = decisions(
        ("The pictogram in the round: 10 unlit solids in burnt orange, mustard and brown-black with cream stone.", "Das Piktogramm als Körper: 10 unbeleuchtete Volumen in Orange, Senfgelb und Braunschwarz mit cremefarbenem Stein."),
        ("Two lofted sleepers, four square posts, a ridge, two leaning blocks and one leaning plate.", "Zwei geloftete Schwellen, vier Vierkantpfosten, ein First, zwei geneigte Blöcke und eine geneigte Platte."),
        ("The slab keeps its own bone and still lifts off the rack.", "Die Platte behält ihren eigenen Knochen und lässt sich weiter vom Gestell heben."),
        ("Rails, ghost and chip have no solid.", "Riegel, Abdruck und Abplatzung haben kein Volumen."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
