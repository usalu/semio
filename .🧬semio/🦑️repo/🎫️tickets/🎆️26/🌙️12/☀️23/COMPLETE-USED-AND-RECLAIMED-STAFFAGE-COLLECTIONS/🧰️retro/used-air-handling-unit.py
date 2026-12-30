"""🌬️ Retro: used modular air handling unit, two framed sections on four bearers with the hand stacker behind, every scale drawn for itself.

@see ../style-notes-retro.md
@see ../reports/used-air-handling-unit.md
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

SLUG, FOLDER = "used-air-handling-unit", "🧱️components/used-air-handling-unit"
BE, FS, NS, ST, SF, FD, ND = "bearers", "filter-section", "fan-section", "stacker", "stacker-forks", "filter-door", "fan-door"
COAT, GALV, PLATE, GHOST, ALU, POLY, MEDIA, PSTEEL, MOTOR, FABRIC, WOOD, SST, RUBBER, FOAM, CABLE = "coated-steel", "galvanised-steel", "galvanised-plate", "label-ghost", "aluminium", "polyamide", "filter-media", "painted-steel", "motor-casing", "connector-fabric", "softwood", "stacker-steel", "rubber", "sealing-foam", "cable-sheath"
OR, MU, TE, BB, CR = "burnt-orange-flat", "mustard-flat", "teal-flat", "brown-black", "cream"
NOTES = {"en": "Retro rendition drawn by hand for each scale on the rig of the used air handling unit: two hollow teal boxes of unequal length in a mustard frame grid with brown-black corner pieces on brown-black base frames, each with a cream door and two dark lever handles; behind the filter door hang mustard and burnt-orange bag wedges on a dark wall, behind the fan door stands a burnt-orange impeller on a cream cone with a dark motor on a burnt-orange pedestal; cream flanges carry the ragged dark stubs of the sawn-off connectors, the panel beside the fan door carries its dent as a dark and a cream chevron, a burnt-orange isolator with a cut cable and the cream ghost of the type plate sit at the discharge end; four bearers in mustard and burnt orange lie below and the brown-black hand stacker with burnt-orange forks stands behind.", "de": "Retro-Fassung, für jeden Massstab von Hand auf dem Rig des gebrauchten Lüftungsgeräts gezeichnet: zwei hohle petrolfarbene Kästen ungleicher Länge in einem senfgelben Rahmenraster mit braunschwarzen Eckstücken auf braunschwarzen Grundrahmen, jeder mit einer cremefarbenen Tür und zwei dunklen Hebelgriffen; hinter der Filtertür hängen senfgelbe und gebranntorange Taschenkeile an einer dunklen Wand, hinter der Ventilatortür steht ein gebranntoranges Laufrad an einer cremefarbenen Düse mit dunklem Motor auf gebranntoranger Konsole; cremefarbene Flansche tragen die ausgefransten dunklen Stümpfe der abgesägten Stutzen, das Paneel neben der Ventilatortür trägt seine Delle als dunklen und cremefarbenen Winkel, am Ausblasende sitzen ein gebranntoranger Reparaturschalter mit gekapptem Kabel und der cremefarbene Schatten des Typenschilds; unten liegen vier Kanthölzer in Senfgelb und Gebranntorange, dahinter steht der braunschwarze Hochhubwagen mit gebranntoranger Gabel."}


def order(z, x, y):
    """🧭️ Paint order of a part from its near lateral face (the elevation is seen from -z), its forward and its upper face."""
    return (2 - z, x, y)


def box(f, id, bone, x0, x1, y0, y1, z0, z1, ink, material, cut=0.0, **kw):
    """📦️ A plate seen in the elevation (ahead x0 to x1, up y0 to y1) between two lateral positions, its four corners cut by `cut`."""
    c = cut
    outline = [(x0, y0 + c), (x0 + c, y0), (x1 - c, y0), (x1, y0 + c), (x1, y1 - c), (x1 - c, y1), (x0 + c, y1), (x0, y1 - c)] if c else [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    f.slab(id, bone, outline, z0, z1, ink, material, order(z0, x1, y1), **kw)


def cut(f, id, bone, outline, z0, z1, ink, material, **kw):
    """✂️ A plate with a free elevation outline between two lateral positions."""
    f.slab(id, bone, outline, z0, z1, ink, material, order(z0, max(p[0] for p in outline), max(p[1] for p in outline)), **kw)


def drum(f, id, bone, stations, cy, ink, material, zc=0.0, **kw):
    """🥁️ A round part lying along the air flow: stations (ahead, radius) about a level axis at height `cy` and lateral position `zc`."""
    r = max(s[1] for s in stations)
    f.run(id, bone, [(x, cy, s, s, 2) for x, s in stations], ink, material, order(zc - r, max(s[0] for s in stations), cy + r), zc=zc, **kw)


def wedge(f, id, bone, x0, x1, a, b, pinch, y0, y1, ink, material, ox, oy):
    """🧶️ A filter bag: a wedge in plan from its mouth (lateral a to b) to a tip pinched by `pinch` on each side, between two heights; `ox`, `oy` is the rest origin of the bone."""
    f.board(id, bone, [(x0 - ox, a), (x1 - ox, a + pinch), (x1 - ox, b - pinch), (x0 - ox, b)], y0 - oy, y1 - oy, ink, material, order(a, x1, y1))


def s50():
    f = Fig(SLUG, FOLDER, 50)
    for i, (x, ink) in enumerate([(.18, MU), (.78, OR), (1.43, MU), (2.53, OR)]):
        box(f, f"bearer-{i}", BE, x, x + .1, 0, .1, -.6, .6, ink, WOOD, .008)
    for tag, bone, a, b, rings in [("filter", FS, .08, .98, [.08, .675, .92]), ("fan", NS, 1.28, 2.78, [1.28, 1.625, 2.375, 2.72])]:
        box(f, f"{tag}-base-rail-right", bone, a, b, .1, .2, -.5, -.45, BB, GALV)
        box(f, f"{tag}-base-rail-left", bone, a, b, .1, .2, .45, .5, BB, GALV)
        box(f, f"{tag}-base-cross-in", bone, a, a + .05, .1, .2, -.45, .45, BB, GALV)
        box(f, f"{tag}-base-cross-out", bone, b - .05, b, .1, .2, -.45, .45, BB, GALV)
        for j, (y0, y1, z0, z1) in enumerate([(.2, .26, -.5, -.44), (.2, .26, .44, .5), (1.14, 1.2, -.5, -.44), (1.14, 1.2, .44, .5)]):
            box(f, f"{tag}-rail-{j}", bone, a + .06, b - .06, y0, y1, z0, z1, MU, ALU)
            box(f, f"{tag}-corner-in-{j}", bone, a, a + .06, y0, y1, z0, z1, BB, POLY, .008)
            box(f, f"{tag}-corner-out-{j}", bone, b - .06, b, y0, y1, z0, z1, BB, POLY, .008)
        for i, x in enumerate(rings):
            box(f, f"{tag}-post-right-{i}", bone, x, x + .06, .26, 1.14, -.5, -.44, MU, ALU)
            box(f, f"{tag}-post-left-{i}", bone, x, x + .06, .26, 1.14, .44, .5, MU, ALU)
            box(f, f"{tag}-roof-bar-{i}", bone, x, x + .06, 1.14, 1.2, -.44, .44, MU, ALU)
            box(f, f"{tag}-floor-bar-{i}", bone, x, x + .06, .2, .26, -.44, .44, MU, ALU)
        box(f, f"{tag}-roof", bone, a + .06, b - .06, 1.15, 1.195, -.44, .44, TE, COAT)
        box(f, f"{tag}-floor", bone, a + .06, b - .06, .205, .25, -.44, .44, TE, COAT)
        box(f, f"{tag}-back", bone, a + .06, b - .06, .26, 1.14, .455, .495, TE, COAT)
    box(f, "filter-side", FS, .735, .92, .26, 1.14, -.495, -.455, TE, COAT)
    box(f, "fan-side-dented", NS, 1.34, 1.625, .26, 1.14, -.495, -.455, TE, COAT)
    box(f, "fan-side-switch", NS, 2.435, 2.72, .26, 1.14, -.495, -.455, TE, COAT)
    box(f, "intake-end-top", FS, .085, .125, 1.04, 1.14, -.44, .44, TE, COAT)
    box(f, "intake-end-bottom", FS, .085, .125, .26, .36, -.44, .44, TE, COAT)
    box(f, "intake-end-right", FS, .085, .125, .36, 1.04, -.44, -.34, TE, COAT)
    box(f, "intake-end-left", FS, .085, .125, .36, 1.04, .34, .44, TE, COAT)
    box(f, "intake-flange-top", FS, .05, .09, 1.04, 1.08, -.38, .38, CR, GALV, role="detail")
    box(f, "intake-flange-bottom", FS, .05, .09, .32, .36, -.38, .38, CR, GALV, role="detail")
    box(f, "intake-flange-right", FS, .05, .09, .36, 1.04, -.38, -.34, CR, GALV, role="detail")
    box(f, "intake-flange-left", FS, .05, .09, .36, 1.04, .34, .38, CR, GALV, role="detail")
    cut(f, "intake-stub-right", FS, [(.05, .36), (.05, 1.04), (.022, 1.04), (.012, .95), (.027, .88), (.016, .78), (.03, .69), (.011, .6), (.024, .5), (.014, .42), (.028, .36)], -.37, -.33, BB, FABRIC)
    cut(f, "intake-stub-left", FS, [(.05, .36), (.05, 1.04), (.014, 1.04), (.026, .93), (.012, .84), (.03, .74), (.018, .63), (.028, .55), (.011, .46), (.02, .36)], .33, .37, BB, FABRIC)
    cut(f, "intake-stub-top", FS, [(.05, 1.03), (.05, 1.07), (.018, 1.07), (.026, 1.03)], -.37, .37, BB, FABRIC)
    cut(f, "intake-stub-bottom", FS, [(.05, .33), (.05, .37), (.026, .37), (.014, .33)], -.37, .37, BB, FABRIC)
    box(f, "filter-wall", FS, .18, .23, .26, 1.14, -.44, .44, BB, GALV)
    for r, (y0, y1) in enumerate([(.277, .829), (.876, 1.123)]):
        for i, (a, b) in enumerate([(-.419, -.289), (-.281, -.151), (-.143, -.013), (-.005, .125), (.18, .295), (.303, .419)]):
            wedge(f, f"bag-{r}{i}", FS, .23, .73 if r == 0 else .71, a, b, .04, y0, y1, MU if (i + r) % 2 else OR, MEDIA, .08, .1)
    box(f, "filter-door-leaf", FD, .143, .672, .263, 1.137, -.503, -.453, CR, COAT, .012, role="detail")
    box(f, "fan-door-leaf", ND, 1.688, 2.372, .263, 1.137, -.503, -.453, CR, COAT, .012, role="detail")
    for tag, bone, section, x, h in [("filter", FD, FS, .16, .635), ("fan", ND, NS, 1.705, 2.335)]:
        for i, y in enumerate([.38, .73]):
            cut(f, f"{tag}-door-handle-{i}", bone, [(x, y), (x + .045, y), (x + .04, y + .15), (x + .005, y + .15)], -.56, -.503, BB, POLY)
        for i, y in enumerate([.335, .995]):
            box(f, f"{tag}-hinge-leaf-{i}", bone, h, h + .04, y, y + .07, -.518, -.503, BB, POLY)
            box(f, f"{tag}-hinge-post-{i}", section, h + .04, h + .08, y, y + .07, -.518, -.5, BB, POLY)
    f.orb("pressure-gauge", FS, (.86, .86, -.5), (.065, .065, .03), BB, POLY, order(-.53, .925, .925))
    f.orb("pressure-gauge-face", FS, (.86, .86, -.515), (.042, .042, .022), CR, POLY, order(-.537, .93, .93), role="detail")
    box(f, "gasket-remnant-0", FS, .95, .982, .42, .74, -.492, -.452, BB, FOAM)
    box(f, "gasket-remnant-1", FS, .95, .982, 1.148, 1.188, -.22, .26, BB, FOAM)
    box(f, "gasket-remnant-2", FS, .95, .982, .7, .98, .452, .492, BB, FOAM)
    box(f, "discharge-end-top", NS, 2.735, 2.775, .94, 1.14, -.44, .44, TE, COAT)
    box(f, "discharge-end-bottom", NS, 2.735, 2.775, .26, .46, -.44, .44, TE, COAT)
    box(f, "discharge-end-right", NS, 2.735, 2.775, .46, .94, -.44, -.34, TE, COAT)
    box(f, "discharge-end-left", NS, 2.735, 2.775, .46, .94, .34, .44, TE, COAT)
    box(f, "discharge-flange-top", NS, 2.77, 2.81, .94, .98, -.38, .38, CR, GALV, role="detail")
    box(f, "discharge-flange-bottom", NS, 2.77, 2.81, .42, .46, -.38, .38, CR, GALV, role="detail")
    box(f, "discharge-flange-right", NS, 2.77, 2.81, .46, .94, -.38, -.34, CR, GALV, role="detail")
    box(f, "discharge-flange-left", NS, 2.77, 2.81, .46, .94, .34, .38, CR, GALV, role="detail")
    cut(f, "discharge-stub-right", NS, [(2.81, .46), (2.81, .94), (2.838, .94), (2.848, .87), (2.83, .8), (2.845, .7), (2.826, .62), (2.848, .54), (2.834, .46)], -.37, -.33, BB, FABRIC)
    cut(f, "discharge-stub-left", NS, [(2.81, .46), (2.81, .94), (2.846, .94), (2.83, .86), (2.848, .76), (2.834, .66), (2.846, .57), (2.828, .46)], .33, .37, BB, FABRIC)
    cut(f, "discharge-stub-top", NS, [(2.81, .93), (2.81, .97), (2.842, .97), (2.83, .93)], -.37, .37, BB, FABRIC)
    cut(f, "discharge-stub-bottom", NS, [(2.81, .43), (2.81, .47), (2.836, .47), (2.848, .43)], -.37, .37, BB, FABRIC)
    box(f, "bulkhead", NS, 1.645, 1.665, .26, 1.14, -.44, .44, MU, PLATE)
    drum(f, "inlet-eye", NS, [(1.633, .17), (1.645, .17)], .7, BB, GALV)
    drum(f, "inlet-cone", NS, [(1.665, .25), (1.7, .215), (1.74, .185), (1.775, .172)], .7, CR, GALV, role="detail")
    drum(f, "impeller-shroud", NS, [(1.765, .172), (1.79, .21), (1.815, .25)], .7, OR, PSTEEL)
    drum(f, "impeller-blades", NS, [(1.815, .236), (1.93, .236)], .7, BB, PSTEEL)
    drum(f, "impeller-backplate", NS, [(1.93, .25), (1.954, .25)], .7, OR, PSTEEL)
    drum(f, "motor", NS, [(1.954, .06), (1.975, .1), (2.29, .1)], .7, BB, MOTOR)
    drum(f, "motor-cowl", NS, [(2.29, .092), (2.33, .092), (2.34, .07)], .7, CR, MOTOR, role="detail")
    box(f, "terminal-box", NS, 2.08, 2.19, .785, .86, -.055, .055, MU, MOTOR, .008)
    cut(f, "pedestal", NS, [(1.975, .31), (2.35, .31), (2.31, .62), (2.005, .62)], -.12, .12, OR, PSTEEL)
    box(f, "skid-right", NS, 1.9, 2.38, .25, .31, -.14, -.1, BB, PSTEEL)
    box(f, "skid-left", NS, 1.9, 2.38, .25, .31, .1, .14, BB, PSTEEL)
    box(f, "isolator", NS, 2.61, 2.71, .84, .98, -.575, -.495, OR, POLY, .01)
    box(f, "isolator-lever", NS, 2.64, 2.68, .87, .95, -.592, -.575, BB, POLY)
    f.path("cable-stub", NS, [(2.66, .845, -.535, .011), (2.662, .8, -.535, .011), (2.655, .775, -.535, .01)], BB, CABLE, order(-.546, 2.673, .845))
    box(f, "type-plate-ghost", NS, 2.455, 2.585, .86, .945, -.499, -.47, CR, GHOST, role="detail")
    for i, x in enumerate([2.475, 2.565]):
        f.orb(f"rivet-hole-{i}", NS, (x, .9025, -.499), (.007, .007, .005), BB, GHOST, order(-.504, x + .007, .91))
    cut(f, "dent-shadow", NS, [(1.35, .62), (1.48, .606), (1.615, .618), (1.615, .63), (1.48, .618), (1.35, .632)], -.499, -.47, BB, COAT)
    cut(f, "dent-light", NS, [(1.35, .636), (1.48, .622), (1.615, .634), (1.615, .644), (1.48, .633), (1.35, .647)], -.499, -.47, CR, COAT, role="detail")
    cut(f, "fork-scratch-0", NS, [(1.78, .125), (1.86, .14), (1.86, .152), (1.78, .137)], -.503, -.47, CR, GALV, role="detail")
    cut(f, "fork-scratch-1", NS, [(2.2, .15), (2.3, .128), (2.3, .14), (2.2, .162)], -.503, -.47, CR, GALV, role="detail")
    for tag, x in [("a", 1.61), ("b", 2.37)]:
        box(f, f"stacker-leg-{tag}", ST, x, x + .08, .02, .075, -.375, .78, BB, SST)
        drum(f, f"stacker-roller-{tag}", ST, [(x + .01, .035), (x + .07, .035)], .035, MU, POLY, zc=-.41)
    box(f, "stacker-crossbeam", ST, 1.69, 2.37, .02, .115, .7, .78, BB, SST)
    for tag, x in [("a", 1.75), ("b", 2.26)]:
        cut(f, f"stacker-post-{tag}", ST, [(x - .008, .115), (x + .058, .115), (x + .05, 1.15), (x, 1.15)], .7, .78, BB, SST)
        drum(f, f"stacker-castor-{tag}", ST, [(x + .005, .05), (x + .045, .05)], .05, MU, POLY, zc=.86)
    box(f, "stacker-top-bar", ST, 1.8, 2.26, 1.09, 1.15, .7, .78, BB, SST)
    f.stack("stacker-cylinder", ST, [(.115, 2.03, .034, .034, 2), (.56, 2.03, .034, .034, 2), (.57, 2.03, .026, .026, 2)], TE, SST, order(.706, 2.064, .57), zc=.74)
    f.stack("stacker-piston-rod", SF, [(.5, 2.03, .014, .014, 2), (.63, 2.03, .014, .014, 2)], MU, SST, order(.726, 2.044, .63), zc=.74)
    box(f, "stacker-chassis", ST, 1.73, 2.33, .1, .16, .78, .92, BB, SST, .01)
    box(f, "stacker-pump", ST, 2.08, 2.16, .16, .3, .8, .9, OR, SST, .01)
    box(f, "stacker-drawbar", ST, 2.015, 2.045, .16, 1.06, .82, .85, BB, SST)
    box(f, "stacker-grip", ST, 1.88, 2.18, 1.06, 1.09, .82, .85, BB, RUBBER)
    for tag, x in [("a", 1.75), ("b", 2.19)]:
        box(f, f"fork-{tag}", SF, x, x + .12, .04, .1, -.52, .65, OR, SST)
        box(f, f"fork-shank-{tag}", SF, x, x + .12, .1, .65, .62, .65, OR, SST)
    box(f, "carriage-bar-0", SF, 1.75, 2.31, .16, .22, .65, .7, OR, SST)
    box(f, "carriage-bar-1", SF, 1.75, 2.31, .57, .63, .65, .7, OR, SST)
    n = len(f.body)
    drawn = decisions(
        ("Two teal boxes of unequal length with a gap between them, each in a mustard frame grid with brown-black corner pieces on a brown-black base frame, lying on four bearers in mustard and burnt orange. Each box has one cream door with two dark lever wedges; the panel left of the fan door carries a dent as a dark and a cream chevron, the last panel a burnt-orange isolator with a dark lever, a cut dark cable and the cream type-plate ghost with two rivet holes, the filter box a dark gauge with a cream face. Cream flanges at both ends hold the ragged dark connector stubs. From the discharge end the burnt-orange impeller and the dark motor with its cream cowl sit in the opening before a mustard bulkhead; the dark stacker with burnt-orange forks stands behind.", "Zwei petrolfarbene Kästen ungleicher Länge mit einer Lücke dazwischen, jeder in einem senfgelben Rahmenraster mit braunschwarzen Eckstücken auf braunschwarzem Grundrahmen, auf vier Kanthölzern in Senfgelb und Gebranntorange. Jeder Kasten hat eine cremefarbene Tür mit zwei dunklen Hebelkeilen; das Paneel links der Ventilatortür trägt die Delle als dunklen und cremefarbenen Winkel, das letzte Paneel einen gebranntorangen Reparaturschalter mit dunklem Hebel, gekapptem dunklem Kabel und dem cremefarbenen Typenschildschatten mit zwei Nietlöchern, der Filterkasten ein dunkles Manometer mit cremefarbenem Zifferblatt. Cremefarbene Flansche an beiden Enden halten die ausgefransten dunklen Stutzenstümpfe. Vom Ausblasende sitzen das gebranntorange Laufrad und der dunkle Motor mit cremefarbener Haube in der Öffnung vor einer senfgelben Trennwand; dahinter steht der dunkle Hochhubwagen mit gebranntoranger Gabel."),
        ("Envelope 2.84 x 1.52 x 1.2 m. Frame profiles and corner pieces are 60 mm (true 50 mm, as the realistic drawing); panels are 40 mm thick and set 5 mm behind the frame (true 50 mm, flush); door leaves stand 3 mm proud; flanges are 40 mm wide rings (true 30 mm); stubs are 40 mm strips with teeth of 10 to 39 mm; lever handles are wedges of 45 to 35 mm, 57 mm proud; the gauge is a 130 mm bead (true 120 x 160 mm); the bulkhead is 20 mm (true 2 mm); stacker posts taper from 66 to 50 mm.", "Hüllmass 2,84 x 1,52 x 1,2 m. Rahmenprofile und Eckstücke messen 60 mm (wahr 50 mm, wie die realistische Zeichnung); Paneele sind 40 mm stark und 5 mm hinter den Rahmen gesetzt (wahr 50 mm, bündig); die Türblätter stehen 3 mm vor; Flansche sind 40 mm breite Ringe (wahr 30 mm); die Stümpfe sind 40 mm starke Streifen mit Zähnen von 10 bis 39 mm; die Hebelgriffe sind Keile von 45 auf 35 mm, 57 mm vorstehend; das Manometer ist eine Perle von 130 mm (wahr 120 x 160 mm); die Trennwand misst 20 mm (wahr 2 mm); die Mastpfosten verjüngen sich von 66 auf 50 mm."),
        ("The dent is two chevrons of 12 mm, 29 mm deep in the panel and 4 mm proud (true a 12 mm hollow); the type-plate ghost is a cream plate 4 mm proud with two dark 14 mm beads (true 5 mm holes); fork scratches are two cream slivers of 12 mm on the fan base rail; gasket remnants are three dark strips standing 2 mm out of the joint face; the dust lies in the burnt-orange bags, every second of twelve wedges; the inlet eye of the bulkhead is a dark disc on its face instead of a hole; the impeller is a shroud cone, a dark blade drum and a back plate; rollers and castors are mustard drums.", "Die Delle besteht aus zwei Winkeln von 12 mm, 29 mm tief im Paneel und 4 mm vorstehend (wahr eine 12 mm tiefe Mulde); der Typenschildschatten ist eine cremefarbene Platte, 4 mm vorstehend, mit zwei dunklen Perlen von 14 mm (wahr Löcher von 5 mm); die Gabelkratzer sind zwei cremefarbene Späne von 12 mm am Grundrahmen des Ventilatorteils; die Dichtungsreste sind drei dunkle Streifen, die 2 mm aus der Trennfläche stehen; der Staub liegt in den gebranntorangen Taschen, jedem zweiten von zwölf Keilen; die Einströmöffnung der Trennwand ist eine dunkle Scheibe auf ihrer Fläche statt eines Lochs; das Laufrad besteht aus Deckscheibenkegel, dunkler Schaufeltrommel und Rückscheibe; Lastrollen und Lenkrollen sind senfgelbe Trommeln."),
        ("Panel joints and folds, mineral wool core, screws, door seals, lever hubs, single blades of the impeller, motor fins and feet, rubber mounts, pocket seams and filter frames, gauge hoses, isolator legend, end grain of the bearers, chain and valve of the stacker.", "Paneelfugen und Kantungen, Mineralwollkern, Schrauben, Türdichtungen, Hebelnaben, einzelne Schaufeln des Laufrads, Motorrippen und Motorfüsse, Gummipuffer, Taschennähte und Filterrahmen, Manometerschläuche, Schalterbeschriftung, Hirnholz der Kanthölzer, Kette und Ventil des Hochhubwagens."))
    modelled = decisions(
        (f"The same cut-out in the round: {n} unlit solids on bearers, both sections, both doors, stacker and fork carriage; both casings are hollow, so the open doors show bags and fan.", f"Derselbe Scherenschnitt als Körper: {n} unbeleuchtete Volumen an Kanthölzern, beiden Teilen, beiden Türen, Hochhubwagen und Gabelschlitten; beide Gehäuse sind hohl, die offenen Türen zeigen also Taschen und Ventilator."),
        ("Each casing is a cage of rails, posts and bars between eight corner cubes with separate roof, floor, back, side and end plates; the end plates are four strips around the opening; the joint faces stay open. Bags are wedges extruded upwards; cone, impeller, motor, eye, rollers and castors are round lofts; cylinder and piston rod are stacked round sections; gauge and rivet holes are beads; everything else is a plate extruded across the unit.", "Jedes Gehäuse ist ein Käfig aus Holmen, Pfosten und Riegeln zwischen acht Eckwürfeln mit getrennten Dach-, Boden-, Rück-, Seiten- und Stirnplatten; die Stirnplatten sind vier Streifen um die Öffnung; die Trennflächen bleiben offen. Die Taschen sind aufwärts extrudierte Keile; Düse, Laufrad, Motor, Einströmscheibe, Lastrollen und Lenkrollen sind runde Lofts; Zylinder und Kolbenstange sind gestapelte runde Querschnitte; Manometer und Nietlöcher sind Perlen; alles Übrige ist eine quer zum Gerät extrudierte Platte."),
        ("Ghost, dent chevrons and scratches are plates sunk 29 mm into their sheet and 3 to 4 mm proud; the piston rod rides on the fork carriage and leaves the cylinder when the section is lifted.", "Schildschatten, Dellenwinkel und Kratzer sind 29 mm in ihr Blech versenkte, 3 bis 4 mm vorstehende Platten; die Kolbenstange fährt mit dem Gabelschlitten und tritt beim Anheben aus dem Zylinder."),
        ("Joints, seals, screws, blades, motor fins, mounts and seams have no solid.", "Fugen, Dichtungen, Schrauben, Schaufeln, Motorrippen, Puffer und Nähte haben kein Volumen."))
    f.write(drawn, modelled, NOTES)


def s100():
    f = Fig(SLUG, FOLDER, 100)
    for i, (x, ink) in enumerate([(.18, MU), (.78, OR), (1.43, MU), (2.53, OR)]):
        box(f, f"bearer-{i}", BE, x, x + .1, 0, .1, -.6, .6, ink, WOOD)
    box(f, "filter-base-rail-right", FS, .08, .98, .1, .2, -.5, -.44, BB, GALV)
    box(f, "filter-base-rail-left", FS, .08, .98, .1, .2, .44, .5, BB, GALV)
    box(f, "filter-base-cross-in", FS, .08, .14, .1, .2, -.44, .44, BB, GALV)
    box(f, "filter-base-cross-out", FS, .92, .98, .1, .2, -.44, .44, BB, GALV)
    box(f, "fan-base-rail-right", NS, 1.28, 2.78, .1, .2, -.5, -.44, BB, GALV)
    box(f, "fan-base-rail-left", NS, 1.28, 2.78, .1, .2, .44, .5, BB, GALV)
    box(f, "fan-base-cross-in", NS, 1.28, 1.34, .1, .2, -.44, .44, BB, GALV)
    box(f, "fan-base-cross-out", NS, 2.72, 2.78, .1, .2, -.44, .44, BB, GALV)
    for j, (y0, y1, z0, z1) in enumerate([(.2, .27, -.5, -.43), (.2, .27, .43, .5), (1.13, 1.2, -.5, -.43), (1.13, 1.2, .43, .5)]):
        box(f, f"filter-rail-{j}", FS, .15, .91, y0, y1, z0, z1, MU, ALU)
        box(f, f"filter-corner-in-{j}", FS, .08, .15, y0, y1, z0, z1, BB, POLY)
        box(f, f"filter-corner-out-{j}", FS, .91, .98, y0, y1, z0, z1, BB, POLY)
        box(f, f"fan-rail-{j}", NS, 1.35, 2.71, y0, y1, z0, z1, MU, ALU)
        box(f, f"fan-corner-in-{j}", NS, 1.28, 1.35, y0, y1, z0, z1, BB, POLY)
        box(f, f"fan-corner-out-{j}", NS, 2.71, 2.78, y0, y1, z0, z1, BB, POLY)
    for tag, bone, x in [("filter-post-0", FS, .08), ("filter-post-1", FS, .67), ("filter-post-2", FS, .91), ("fan-post-0", NS, 1.28), ("fan-post-1", NS, 1.62), ("fan-post-2", NS, 2.37), ("fan-post-3", NS, 2.71)]:
        box(f, f"{tag}-right", bone, x, x + .07, .27, 1.13, -.5, -.43, MU, ALU)
        box(f, f"{tag}-left", bone, x, x + .07, .27, 1.13, .43, .5, MU, ALU)
    for tag, bone, x in [("filter-portal-in", FS, .08), ("filter-portal-out", FS, .91), ("fan-portal-in", NS, 1.28), ("fan-portal-out", NS, 2.71)]:
        box(f, f"{tag}-top", bone, x, x + .07, 1.13, 1.2, -.43, .43, MU, ALU)
        box(f, f"{tag}-bottom", bone, x, x + .07, .2, .27, -.43, .43, MU, ALU)
    box(f, "filter-roof", FS, .15, .91, 1.15, 1.19, -.43, .43, TE, COAT)
    box(f, "filter-floor", FS, .15, .91, .21, .25, -.43, .43, TE, COAT)
    box(f, "filter-back", FS, .15, .91, .27, 1.13, .45, .49, TE, COAT)
    box(f, "filter-side", FS, .74, .91, .27, 1.13, -.49, -.45, TE, COAT)
    box(f, "fan-roof", NS, 1.35, 2.71, 1.15, 1.19, -.43, .43, TE, COAT)
    box(f, "fan-floor", NS, 1.35, 2.71, .21, .25, -.43, .43, TE, COAT)
    box(f, "fan-back", NS, 1.35, 2.71, .27, 1.13, .45, .49, TE, COAT)
    box(f, "fan-side-dented", NS, 1.35, 1.62, .27, 1.13, -.49, -.45, TE, COAT)
    box(f, "fan-side-switch", NS, 2.44, 2.71, .27, 1.13, -.49, -.45, TE, COAT)
    box(f, "intake-end-top", FS, .09, .13, 1.04, 1.13, -.43, .43, TE, COAT)
    box(f, "intake-end-bottom", FS, .09, .13, .27, .36, -.43, .43, TE, COAT)
    box(f, "intake-end-right", FS, .09, .13, .36, 1.04, -.43, -.34, TE, COAT)
    box(f, "intake-end-left", FS, .09, .13, .36, 1.04, .34, .43, TE, COAT)
    box(f, "intake-flange-top", FS, .05, .09, 1.04, 1.08, -.38, .38, CR, GALV, role="detail")
    box(f, "intake-flange-bottom", FS, .05, .09, .32, .36, -.38, .38, CR, GALV, role="detail")
    box(f, "intake-flange-right", FS, .05, .09, .36, 1.04, -.38, -.34, CR, GALV, role="detail")
    box(f, "intake-flange-left", FS, .05, .09, .36, 1.04, .34, .38, CR, GALV, role="detail")
    cut(f, "intake-stub-right", FS, [(.05, .36), (.05, 1.04), (.02, 1.04), (.01, .86), (.03, .7), (.012, .52), (.026, .36)], -.38, -.34, BB, FABRIC)
    cut(f, "intake-stub-left", FS, [(.05, .36), (.05, 1.04), (.012, 1.04), (.03, .88), (.014, .66), (.028, .5), (.012, .36)], .34, .38, BB, FABRIC)
    box(f, "filter-wall", FS, .18, .23, .27, 1.13, -.43, .43, BB, GALV)
    for i, (a, b, y0, y1, ink) in enumerate([(-.42, -.15, .28, .83, OR), (-.13, .13, .28, .83, MU), (.17, .42, .28, .83, OR), (-.42, -.15, .88, 1.12, MU), (-.13, .13, .88, 1.12, OR), (.17, .42, .88, 1.12, MU)]):
        wedge(f, f"bag-{i}", FS, .23, .72, a, b, .07, y0, y1, ink, MEDIA, .08, .1)
    box(f, "filter-door-leaf", FD, .145, .67, .265, 1.135, -.505, -.455, CR, COAT, role="detail")
    box(f, "fan-door-leaf", ND, 1.695, 2.37, .265, 1.135, -.505, -.455, CR, COAT, role="detail")
    for tag, bone, x in [("filter", FD, .16), ("fan", ND, 1.71)]:
        for i, y in enumerate([.38, .73]):
            box(f, f"{tag}-door-handle-{i}", bone, x, x + .05, y, y + .15, -.555, -.505, BB, POLY)
    f.orb("pressure-gauge", FS, (.855, .86, -.5), (.065, .07, .035), CR, POLY, order(-.535, .92, .93), role="detail", steps=5)
    box(f, "gasket-remnant", FS, .95, .985, .42, .78, -.49, -.44, BB, FOAM)
    box(f, "discharge-end-top", NS, 2.73, 2.77, .94, 1.13, -.43, .43, TE, COAT)
    box(f, "discharge-end-bottom", NS, 2.73, 2.77, .27, .46, -.43, .43, TE, COAT)
    box(f, "discharge-end-right", NS, 2.73, 2.77, .46, .94, -.43, -.34, TE, COAT)
    box(f, "discharge-end-left", NS, 2.73, 2.77, .46, .94, .34, .43, TE, COAT)
    box(f, "discharge-flange-top", NS, 2.77, 2.81, .94, .98, -.38, .38, CR, GALV, role="detail")
    box(f, "discharge-flange-bottom", NS, 2.77, 2.81, .42, .46, -.38, .38, CR, GALV, role="detail")
    box(f, "discharge-flange-right", NS, 2.77, 2.81, .46, .94, -.38, -.34, CR, GALV, role="detail")
    box(f, "discharge-flange-left", NS, 2.77, 2.81, .46, .94, .34, .38, CR, GALV, role="detail")
    cut(f, "discharge-stub-right", NS, [(2.81, .46), (2.81, .94), (2.84, .94), (2.85, .8), (2.828, .68), (2.85, .56), (2.834, .46)], -.38, -.34, BB, FABRIC)
    cut(f, "discharge-stub-left", NS, [(2.81, .46), (2.81, .94), (2.85, .94), (2.83, .82), (2.848, .64), (2.826, .46)], .34, .38, BB, FABRIC)
    box(f, "bulkhead", NS, 1.64, 1.67, .27, 1.13, -.43, .43, MU, PLATE)
    drum(f, "inlet-cone", NS, [(1.67, .25), (1.78, .175)], .7, CR, GALV, role="detail")
    drum(f, "impeller", NS, [(1.77, .18), (1.82, .25), (1.955, .25)], .7, OR, PSTEEL)
    drum(f, "motor", NS, [(1.955, .1), (2.34, .1)], .7, BB, MOTOR)
    box(f, "terminal-box", NS, 2.08, 2.19, .78, .86, -.055, .055, MU, MOTOR)
    cut(f, "pedestal", NS, [(1.975, .25), (2.37, .25), (2.31, .62), (2.005, .62)], -.13, .13, OR, PSTEEL)
    box(f, "isolator", NS, 2.61, 2.71, .84, .98, -.57, -.49, OR, POLY)
    box(f, "isolator-lever", NS, 2.64, 2.68, .87, .95, -.6, -.57, BB, POLY)
    f.path("cable-stub", NS, [(2.66, .85, -.535, .015), (2.66, .77, -.535, .015)], BB, CABLE, order(-.55, 2.675, .85))
    box(f, "type-plate-ghost", NS, 2.46, 2.58, .86, .95, -.496, -.46, CR, GHOST, role="detail")
    cut(f, "dent-shadow", NS, [(1.36, .615), (1.485, .59), (1.61, .61), (1.61, .64), (1.485, .62), (1.36, .645)], -.496, -.46, BB, COAT)
    cut(f, "dent-light", NS, [(1.36, .655), (1.485, .63), (1.61, .65), (1.61, .68), (1.485, .66), (1.36, .685)], -.496, -.46, CR, COAT, role="detail")
    cut(f, "fork-scratch", NS, [(2.19, .12), (2.31, .15), (2.31, .18), (2.19, .15)], -.506, -.47, CR, GALV, role="detail")
    for tag, x in [("a", 1.61), ("b", 2.37)]:
        box(f, f"stacker-leg-{tag}", ST, x, x + .08, .02, .075, -.375, .78, BB, SST)
        drum(f, f"stacker-roller-{tag}", ST, [(x + .005, .035), (x + .075, .035)], .035, MU, POLY, zc=-.41)
    box(f, "stacker-crossbeam", ST, 1.69, 2.37, .02, .115, .7, .78, BB, SST)
    for tag, x in [("a", 1.75), ("b", 2.26)]:
        box(f, f"stacker-post-{tag}", ST, x, x + .05, .115, 1.15, .7, .78, BB, SST)
        drum(f, f"stacker-castor-{tag}", ST, [(x, .05), (x + .05, .05)], .05, MU, POLY, zc=.86)
    box(f, "stacker-top-bar", ST, 1.8, 2.26, 1.09, 1.15, .7, .78, BB, SST)
    f.stack("stacker-cylinder", ST, [(.115, 2.03, .034, .034, 2), (.57, 2.03, .034, .034, 2)], TE, SST, order(.706, 2.064, .57), zc=.74)
    box(f, "stacker-chassis", ST, 1.73, 2.33, .1, .16, .78, .92, BB, SST)
    box(f, "stacker-drawbar", ST, 2.015, 2.045, .16, 1.06, .82, .85, BB, SST)
    box(f, "stacker-grip", ST, 1.88, 2.18, 1.06, 1.09, .82, .85, BB, RUBBER)
    for tag, x in [("a", 1.75), ("b", 2.19)]:
        box(f, f"fork-{tag}", SF, x, x + .12, .04, .1, -.52, .65, OR, SST)
        box(f, f"fork-shank-{tag}", SF, x, x + .12, .1, .65, .62, .65, OR, SST)
    box(f, "carriage-plate", SF, 1.75, 2.31, .16, .63, .65, .7, OR, SST)
    n = len(f.body)
    drawn = decisions(
        ("Poster cut: two teal boxes in a mustard frame with dark corner blocks on dark base frames over four bearers, each with a cream door and two dark handle bars; a dark and a cream chevron for the dent, a burnt-orange isolator with a dark lever and cable stub beside a cream plate ghost, a cream gauge bead, cream flanges with two ragged dark stub strips each; six bag wedges, a burnt-orange impeller on a cream cone and a dark motor inside; the dark stacker with burnt-orange forks behind.", "Plakatschnitt: zwei petrolfarbene Kästen im senfgelben Rahmen mit dunklen Eckklötzen auf dunklen Grundrahmen über vier Kanthölzern, jeder mit cremefarbener Tür und zwei dunklen Griffbalken; ein dunkler und ein cremefarbener Winkel für die Delle, ein gebranntoranger Reparaturschalter mit dunklem Hebel und Kabelstummel neben einem cremefarbenen Schildschatten, eine cremefarbene Manometerperle, cremefarbene Flansche mit je zwei ausgefransten dunklen Stumpfstreifen; innen sechs Taschenkeile, ein gebranntoranges Laufrad an cremefarbener Düse und ein dunkler Motor; dahinter der dunkle Hochhubwagen mit gebranntoranger Gabel."),
        ("Envelope 2.84 x 1.52 x 1.2 m. Frame profiles and corner blocks are 70 mm (true 50 mm), thickened inwards; panels are 40 mm, set 10 mm behind the frame; base rails are 60 mm wide (true 50 mm); handles are bars of 50 x 150 mm, 50 mm proud (true 45 mm); the gauge is a bead of 130 x 140 mm; the bulkhead is 30 mm (true 2 mm); the cable stub is 30 mm thick (true 12 mm); the isolator lever stands 30 mm proud; dent chevrons are 30 mm high (true 12 mm).", "Hüllmass 2,84 x 1,52 x 1,2 m. Rahmenprofile und Eckklötze messen 70 mm (wahr 50 mm), nach innen verstärkt; Paneele sind 40 mm stark und 10 mm hinter den Rahmen gesetzt; die Grundrahmenholme sind 60 mm breit (wahr 50 mm); die Griffe sind Balken von 50 x 150 mm, 50 mm vorstehend (wahr 45 mm); das Manometer ist eine Perle von 130 x 140 mm; die Trennwand misst 30 mm (wahr 2 mm); der Kabelstummel ist 30 mm dick (wahr 12 mm); der Schalterhebel steht 30 mm vor; die Dellenwinkel sind 30 mm hoch (wahr 12 mm)."),
        ("Against 1:50: bags counted down from twelve to six wedges; roof and floor bars only at the four portals; hinges, rivet holes, inlet eye, motor cowl, skids, pump and piston rod are gone; shroud, blades and back plate are one impeller; gauge and face are one cream bead; gasket remnants from three to one strip of 35 mm; fork scratches from two to one of 30 mm; the stubs keep only their two upright strips with three teeth; both carriage bars are one plate; cut corners are dropped.", "Gegenüber 1:50: Taschen von zwölf auf sechs Keile heruntergezählt; Dach- und Bodenriegel nur an den vier Portalen; Bänder, Nietlöcher, Einströmscheibe, Motorhaube, Kufen, Pumpe und Kolbenstange entfallen; Deckscheibe, Schaufeln und Rückscheibe sind ein Laufrad; Manometer und Zifferblatt sind eine cremefarbene Perle; Dichtungsreste von drei auf einen Streifen von 35 mm; Gabelkratzer von zwei auf einen von 30 mm; die Stümpfe behalten nur ihre zwei stehenden Streifen mit drei Zähnen; beide Schlittenriegel sind eine Platte; abgeschnittene Ecken entfallen."),
        ("Hinges, rivet holes, skids, cowl, pump, piston rod, top and bottom stub strips, all joints, seals and screws.", "Bänder, Nietlöcher, Kufen, Haube, Pumpe, Kolbenstange, obere und untere Stumpfstreifen, alle Fugen, Dichtungen und Schrauben."))
    modelled = decisions(
        (f"The poster cut in the round: {n} unlit solids, both casings still hollow behind their doors.", f"Der Plakatschnitt als Körper: {n} unbeleuchtete Volumen, beide Gehäuse hinter ihren Türen weiterhin hohl."),
        ("Cages of rails and posts between corner blocks with separate roof, floor, back, side and end plates; wedges for the bags; round lofts for cone, impeller, motor, rollers and castors; one bead for the gauge; plates for the rest.", "Käfige aus Holmen und Pfosten zwischen Eckklötzen mit getrennten Dach-, Boden-, Rück-, Seiten- und Stirnplatten; Keile für die Taschen; runde Lofts für Düse, Laufrad, Motor, Lastrollen und Lenkrollen; eine Perle für das Manometer; Platten für das Übrige."),
        ("Ghost, dent chevrons and scratch are plates sunk 36 mm into their sheet and 6 mm proud; the gasket strip stands 5 mm out of the joint face.", "Schildschatten, Dellenwinkel und Kratzer sind 36 mm in ihr Blech versenkte, 6 mm vorstehende Platten; der Dichtungsstreifen steht 5 mm aus der Trennfläche."),
        ("Hinges, rivet holes, skids, cowl, pump and piston rod have no solid.", "Bänder, Nietlöcher, Kufen, Haube, Pumpe und Kolbenstange haben kein Volumen."))
    f.write(drawn, modelled)


def s200():
    f = Fig(SLUG, FOLDER, 200, pen=.13)
    for i, x in enumerate([.18, .78, 1.43, 2.53]):
        box(f, f"bearer-{i}", BE, x, x + .1, 0, .1, -.6, .6, MU, WOOD)
    box(f, "filter-base", FS, .08, .98, .1, .2, -.5, .5, BB, GALV)
    box(f, "fan-base", NS, 1.28, 2.78, .1, .2, -.5, .5, BB, GALV)
    for j, (y0, y1, z0, z1) in enumerate([(.2, .28, -.5, -.42), (.2, .28, .42, .5), (1.12, 1.2, -.5, -.42), (1.12, 1.2, .42, .5)]):
        box(f, f"filter-rail-{j}", FS, .08, .98, y0, y1, z0, z1, MU, ALU)
        box(f, f"fan-rail-{j}", NS, 1.28, 2.78, y0, y1, z0, z1, MU, ALU)
    for tag, bone, x in [("filter-post-0", FS, .08), ("filter-post-1", FS, .66), ("filter-post-2", FS, .9), ("fan-post-0", NS, 1.28), ("fan-post-1", NS, 1.61), ("fan-post-2", NS, 2.36), ("fan-post-3", NS, 2.7)]:
        box(f, tag, bone, x, x + .08, .28, 1.12, -.5, -.42, MU, ALU)
    for tag, bone, x in [("filter-corner-in", FS, .08), ("filter-corner-out", FS, .9), ("fan-corner-in", NS, 1.28), ("fan-corner-out", NS, 2.7)]:
        box(f, f"{tag}-post", bone, x, x + .08, .28, 1.12, .42, .5, MU, ALU)
        box(f, f"{tag}-head", bone, x, x + .08, 1.12, 1.2, -.42, .42, MU, ALU)
        box(f, f"{tag}-sill", bone, x, x + .08, .2, .28, -.42, .42, MU, ALU)
    box(f, "filter-roof", FS, .16, .9, 1.14, 1.19, -.42, .42, TE, COAT)
    box(f, "filter-floor", FS, .16, .9, .21, .26, -.42, .42, TE, COAT)
    box(f, "filter-back", FS, .16, .9, .28, 1.12, .44, .49, TE, COAT)
    box(f, "filter-side", FS, .74, .9, .28, 1.12, -.49, -.44, TE, COAT)
    box(f, "fan-roof", NS, 1.36, 2.7, 1.14, 1.19, -.42, .42, TE, COAT)
    box(f, "fan-floor", NS, 1.36, 2.7, .21, .26, -.42, .42, TE, COAT)
    box(f, "fan-back", NS, 1.36, 2.7, .28, 1.12, .44, .49, TE, COAT)
    box(f, "fan-side-dented", NS, 1.36, 1.61, .28, 1.12, -.49, -.44, TE, COAT)
    box(f, "fan-side-switch", NS, 2.44, 2.7, .28, 1.12, -.49, -.44, TE, COAT)
    box(f, "intake-end-right", FS, .08, .13, .28, 1.12, -.42, -.32, TE, COAT)
    box(f, "intake-end-left", FS, .08, .13, .28, 1.12, .32, .42, TE, COAT)
    box(f, "discharge-end-right", NS, 2.73, 2.78, .28, 1.12, -.42, -.32, TE, COAT)
    box(f, "discharge-end-left", NS, 2.73, 2.78, .28, 1.12, .32, .42, TE, COAT)
    cut(f, "intake-stub-right", FS, [(.08, .33), (.08, 1.07), (.03, 1.07), (.01, .82), (.04, .62), (.012, .33)], -.38, -.33, BB, FABRIC)
    cut(f, "intake-stub-left", FS, [(.08, .33), (.08, 1.07), (.012, 1.07), (.04, .8), (.014, .56), (.036, .33)], .33, .38, BB, FABRIC)
    box(f, "intake-stub-top", FS, .03, .08, 1.02, 1.07, -.33, .33, BB, FABRIC)
    box(f, "intake-stub-bottom", FS, .03, .08, .33, .38, -.33, .33, BB, FABRIC)
    cut(f, "discharge-stub-right", NS, [(2.78, .43), (2.78, .97), (2.83, .97), (2.85, .76), (2.82, .6), (2.848, .43)], -.38, -.33, BB, FABRIC)
    cut(f, "discharge-stub-left", NS, [(2.78, .43), (2.78, .97), (2.85, .97), (2.82, .74), (2.846, .58), (2.826, .43)], .33, .38, BB, FABRIC)
    box(f, "discharge-stub-top", NS, 2.78, 2.83, .92, .97, -.33, .33, BB, FABRIC)
    box(f, "discharge-stub-bottom", NS, 2.78, 2.83, .43, .48, -.33, .33, BB, FABRIC)
    box(f, "filter-wall", FS, .18, .23, .26, 1.14, -.42, .42, TE, GALV)
    for i, (a, b, ink) in enumerate([(-.41, -.15, MU), (-.13, .13, BB), (.15, .41, MU)]):
        wedge(f, f"bag-column-{i}", FS, .23, .72, a, b, .08, .28, 1.12, ink, MEDIA, .08, .1)
    box(f, "filter-door-leaf", FD, .16, .66, .28, 1.12, -.505, -.455, CR, COAT, role="detail")
    box(f, "fan-door-leaf", ND, 1.69, 2.36, .28, 1.12, -.505, -.455, CR, COAT, role="detail")
    for tag, bone, x in [("filter", FD, .18), ("fan", ND, 1.71)]:
        for i, y in enumerate([.38, .73]):
            box(f, f"{tag}-door-handle-{i}", bone, x, x + .05, y, y + .16, -.555, -.505, BB, POLY)
    box(f, "pressure-gauge", FS, .76, .88, .78, .94, -.54, -.49, BB, POLY)
    box(f, "bulkhead", NS, 1.63, 1.68, .26, 1.14, -.42, .42, BB, PLATE)
    drum(f, "impeller", NS, [(1.68, .18), (1.78, .25), (1.955, .25)], .7, MU, PSTEEL)
    drum(f, "motor", NS, [(1.955, .1), (2.34, .1)], .7, BB, MOTOR)
    box(f, "pedestal", NS, 1.98, 2.34, .26, .62, -.12, .12, BB, PSTEEL)
    box(f, "isolator", NS, 2.6, 2.7, .84, .98, -.59, -.49, MU, POLY)
    box(f, "dent", NS, 1.38, 1.59, .595, .645, -.5, -.45, CR, COAT, role="detail")
    for tag, x in [("a", 1.61), ("b", 2.37)]:
        box(f, f"stacker-leg-{tag}", ST, x, x + .08, 0, .075, -.44, .78, BB, SST)
    box(f, "stacker-crossbeam", ST, 1.69, 2.37, .02, .115, .7, .78, BB, SST)
    for tag, x in [("a", 1.75), ("b", 2.26)]:
        box(f, f"stacker-post-{tag}", ST, x, x + .05, .115, 1.15, .7, .78, BB, SST)
    box(f, "stacker-top-bar", ST, 1.8, 2.26, 1.09, 1.15, .7, .78, BB, SST)
    f.stack("stacker-cylinder", ST, [(.115, 2.03, .034, .034, 2), (.57, 2.03, .034, .034, 2)], TE, SST, order(.706, 2.064, .57), zc=.74)
    box(f, "stacker-chassis", ST, 1.73, 2.33, 0, .16, .78, .9, BB, SST)
    box(f, "stacker-drawbar", ST, 2.01, 2.05, .16, 1.05, .82, .86, BB, SST)
    box(f, "stacker-grip", ST, 1.88, 2.18, 1.05, 1.09, .82, .86, BB, RUBBER)
    for tag, x in [("a", 1.75), ("b", 2.19)]:
        box(f, f"fork-{tag}", SF, x, x + .12, .04, .1, -.52, .65, MU, SST)
        box(f, f"fork-shank-{tag}", SF, x, x + .12, .1, .65, .61, .65, MU, SST)
    box(f, "carriage-plate", SF, 1.75, 2.31, .16, .63, .65, .7, MU, SST)
    n = len(f.body)
    drawn = decisions(
        ("Stencil in three inks beside cream: two teal boxes with mustard rails and posts on dark base blocks over four mustard bearers, each with a cream door and two dark handle bars; one cream bar for the dent, a mustard isolator block, a dark gauge block, ragged dark stub collars at both ends; three bag columns, a mustard impeller and a dark motor inside; the dark stacker with mustard forks behind.", "Schablone in drei Farben neben Creme: zwei petrolfarbene Kästen mit senfgelben Holmen und Pfosten auf dunklen Grundrahmenblöcken über vier senfgelben Kanthölzern, jeder mit cremefarbener Tür und zwei dunklen Griffbalken; ein cremefarbener Balken für die Delle, ein senfgelber Schalterblock, ein dunkler Manometerblock, ausgefranste dunkle Stumpfkragen an beiden Enden; innen drei Taschensäulen, ein senfgelbes Laufrad und ein dunkler Motor; dahinter der dunkle Hochhubwagen mit senfgelber Gabel."),
        ("Envelope 2.84 x 1.52 x 1.2 m. Rails and posts are 80 mm (true 50 mm), thickened inwards; panels and door leaves are 50 mm; stub collars are 50 mm strips reaching 70 mm out of the end (true 40 mm fabric on a 30 mm flange); handles are 50 x 160 mm, 50 mm proud; the dent is a bar of 210 x 50 mm (true 12 mm crease); the isolator is 100 x 140 x 100 mm; the gauge 120 x 160 x 50 mm; the bulkhead 50 mm (true 2 mm); drawbar and grip 40 mm (true 30 mm); fork shanks 40 mm (true 30 mm).", "Hüllmass 2,84 x 1,52 x 1,2 m. Holme und Pfosten messen 80 mm (wahr 50 mm), nach innen verstärkt; Paneele und Türblätter 50 mm; die Stumpfkragen sind 50 mm starke Streifen, die 70 mm aus der Stirn ragen (wahr 40 mm Stoff an einem 30 mm Flansch); Griffe 50 x 160 mm, 50 mm vorstehend; die Delle ist ein Balken von 210 x 50 mm (wahr eine 12 mm Falte); der Schalter misst 100 x 140 x 100 mm; das Manometer 120 x 160 x 50 mm; die Trennwand 50 mm (wahr 2 mm); Deichsel und Griff 40 mm (wahr 30 mm); Gabelrücken 40 mm (wahr 30 mm)."),
        ("Against 1:100: the burnt orange goes, bearers, impeller, isolator and forks turn mustard, bulkhead and pedestal dark; each base frame is one block; corner blocks merge into the rails; the back keeps only its corner posts, a head and a sill bar close each end; the end plates are two uprights; flanges merge into the stub collars; six bags are three columns in mustard and dark on a teal wall; cone and impeller are one cone drum; the dent is one cream bar; rollers and castors merge into legs and chassis.", "Gegenüber 1:100: das Gebranntorange entfällt, Kanthölzer, Laufrad, Schalter und Gabel werden senfgelb, Trennwand und Konsole dunkel; jeder Grundrahmen ist ein Block; die Eckklötze gehen in den Holmen auf; die Rückseite behält nur ihre Eckpfosten, ein Kopf- und ein Schwellenholm schliessen jede Stirn; die Stirnplatten sind zwei Ständer; die Flansche gehen in den Stumpfkragen auf; sechs Taschen sind drei Säulen in Senfgelb und Dunkel an petrolfarbener Wand; Düse und Laufrad sind eine Kegeltrommel; die Delle ist ein cremefarbener Balken; Lastrollen und Lenkrollen gehen in Radarmen und Fahrgestell auf."),
        ("Corner pieces, flanges, type-plate ghost, cable stub, isolator lever, terminal box, gasket remnant, fork scratch, rollers and castors.", "Eckstücke, Flansche, Typenschildschatten, Kabelstummel, Schalterhebel, Klemmenkasten, Dichtungsrest, Gabelkratzer, Lastrollen und Lenkrollen."))
    modelled = decisions(
        (f"The stencil in the round: {n} unlit solids in teal, mustard and brown-black around two cream doors.", f"Die Schablone als Körper: {n} unbeleuchtete Volumen in Petrol, Senfgelb und Braunschwarz um zwei cremefarbene Türen."),
        ("Plates throughout, except the cone drum of the impeller, the motor and the cylinder; the bag columns are wedges.", "Durchwegs Platten, ausser der Kegeltrommel des Laufrads, dem Motor und dem Zylinder; die Taschensäulen sind Keile."),
        ("Both casings stay hollow: roof, floor, back and side plates in a closed frame of four rails, four corner posts and a head and a sill bar at each end, open joint faces, an opening between two end uprights; the doors swing on their own bones and show bags and fan; the stacker keeps legs, mast, cylinder and forks as separate solids.", "Beide Gehäuse bleiben hohl: Dach-, Boden-, Rück- und Seitenplatten in einem geschlossenen Rahmen aus vier Holmen, vier Eckpfosten und je einem Kopf- und Schwellenholm an jeder Stirn, offene Trennflächen, eine Öffnung zwischen zwei Stirnständern; die Türen schwingen an ihren eigenen Knochen und zeigen Taschen und Ventilator; der Hochhubwagen behält Radarme, Mast, Zylinder und Gabel als getrennte Volumen."),
        ("Corner pieces, flanges, ghost, cable, lever, terminal box, gasket and scratch have no solid.", "Eckstücke, Flansche, Schildschatten, Kabel, Hebel, Klemmenkasten, Dichtung und Kratzer haben kein Volumen."))
    f.write(drawn, modelled)


def s500():
    f = Fig(SLUG, FOLDER, 500, pen=.1)
    for i, x in enumerate([.18, .78, 1.43, 2.53]):
        box(f, f"bearer-{i}", BE, x, x + .1, 0, .1, -.6, .6, MU, WOOD)
    box(f, "filter-base", FS, .08, .98, .1, .2, -.5, .5, BB, GALV)
    box(f, "fan-base", NS, 1.28, 2.78, .1, .2, -.5, .5, BB, GALV)
    box(f, "filter-block", FS, .08, .98, .2, 1.2, -.4, .5, TE, COAT)
    box(f, "fan-block", NS, 1.28, 2.78, .2, 1.2, -.4, .5, TE, COAT)
    box(f, "filter-side", FS, .68, .98, .2, 1.2, -.5, -.4, TE, COAT)
    box(f, "fan-side-dented", NS, 1.28, 1.68, .2, 1.2, -.5, -.4, TE, COAT)
    box(f, "fan-side-switch", NS, 2.38, 2.78, .2, 1.2, -.5, -.4, TE, COAT)
    box(f, "filter-door-leaf", FD, .08, .68, .2, 1.2, -.5, -.4, CR, COAT, role="detail")
    box(f, "fan-door-leaf", ND, 1.68, 2.38, .2, 1.2, -.5, -.4, CR, COAT, role="detail")
    box(f, "filter-door-handle", FD, .13, .23, .45, .95, -.55, -.45, BB, POLY)
    box(f, "fan-door-handle", ND, 1.73, 1.83, .45, .95, -.55, -.45, BB, POLY)
    box(f, "intake-stub", FS, 0, .08, .35, 1.05, -.35, .35, BB, FABRIC)
    box(f, "discharge-stub", NS, 2.78, 2.86, .45, .95, -.35, .35, BB, FABRIC)
    box(f, "stacker-leg-a", ST, 1.6, 1.7, 0, .08, -.4, .7, BB, SST)
    box(f, "stacker-leg-b", ST, 2.36, 2.46, 0, .08, -.4, .7, BB, SST)
    box(f, "stacker-mast", ST, 1.75, 2.31, 0, 1.15, .7, .8, BB, SST)
    box(f, "stacker-chassis", ST, 1.73, 2.33, 0, .16, .8, .9, BB, SST)
    box(f, "fork-a", SF, 1.75, 1.87, .02, .1, -.52, .7, MU, SST)
    box(f, "fork-b", SF, 2.19, 2.31, .02, .1, -.52, .7, MU, SST)
    n = len(f.body)
    drawn = decisions(
        ("Pictogram: two teal blocks of unequal length with a gap on dark base strips over four mustard bearers, a cream door field with one dark handle bar on each, a dark stub plate at each outer end, the dark mast plate of the stacker behind with two mustard fork tips below the fan block.", "Piktogramm: zwei petrolfarbene Blöcke ungleicher Länge mit Lücke auf dunklen Grundrahmenstreifen über vier senfgelben Kanthölzern, je ein cremefarbenes Türfeld mit einem dunklen Griffbalken, an jedem äusseren Ende eine dunkle Stumpfplatte, dahinter die dunkle Mastplatte des Hochhubwagens mit zwei senfgelben Gabelspitzen unter dem Ventilatorblock."),
        ("Envelope 2.86 x 1.52 x 1.2 m. The doors are drawn 100 mm thick (true 50 mm) out of the block depth and reach over the whole height and from the hinge post to the next frame, 600 and 700 mm wide (true 535 and 690 mm); the handle is one bar of 100 x 500 mm, 50 mm proud (true two levers of 45 x 150 mm); the stubs are 80 mm plates (true 40 mm fabric on a 30 mm flange), as the realistic 1:500 widens them; stacker legs are 100 x 80 mm (true 80 x 55 mm), forks 80 mm high (true 60 mm), the mast one plate of 100 mm (true two posts of 50 x 80 mm).", "Hüllmass 2,86 x 1,52 x 1,2 m. Die Türen sind 100 mm stark gezeichnet (wahr 50 mm), aus der Blocktiefe genommen, und reichen über die ganze Höhe und vom Bandpfosten bis zum nächsten Rahmen, 600 und 700 mm breit (wahr 535 und 690 mm); der Griff ist ein Balken von 100 x 500 mm, 50 mm vorstehend (wahr zwei Hebel von 45 x 150 mm); die Stümpfe sind Platten von 80 mm (wahr 40 mm Stoff an einem 30 mm Flansch), wie sie das realistische 1:500 verbreitert; die Radarme messen 100 x 80 mm (wahr 80 x 55 mm), die Gabel ist 80 mm hoch (wahr 60 mm), der Mast eine Platte von 100 mm (wahr zwei Pfosten von 50 x 80 mm)."),
        ("Against 1:200: frame, panels and contents of each section are one solid teal block with the door field set into its operating side; two handles are one bar; each stub collar is one plate; the dent, the isolator and the gauge go; the stacker is two legs, a mast plate, a chassis block and two forks; two inks remain beside cream and brown-black.", "Gegenüber 1:200: Rahmen, Paneele und Inhalt jedes Teils sind ein voller petrolfarbener Block, in dessen Bedienseite das Türfeld eingelassen ist; zwei Griffe sind ein Balken; jeder Stumpfkragen ist eine Platte; Delle, Schalter und Manometer entfallen; der Hochhubwagen besteht aus zwei Radarmen, einer Mastplatte, einem Fahrgestellblock und zwei Gabelzinken; neben Creme und Braunschwarz bleiben zwei Farben."),
        ("Frame grid, interior, dent, isolator, gauge, cylinder, drawbar, fork shanks and every other trace of use.", "Rahmenraster, Inneres, Delle, Schalter, Manometer, Zylinder, Deichsel, Gabelrücken und jede weitere Gebrauchsspur."))
    modelled = decisions(
        (f"The pictogram in the round: {n} unlit solids.", f"Das Piktogramm als Körper: {n} unbeleuchtete Volumen."),
        ("Twenty plates and blocks, each extruded across the unit.", "Zwanzig Platten und Blöcke, jeder quer zum Gerät extrudiert."),
        ("The doors keep their own bones and swing out of a recess 100 mm deep, their handle bars ride on them; the fan block, its door and the forks rise together when the section is lifted; the blocks behind the doors are solid.", "Die Türen behalten ihre eigenen Knochen und schwingen aus einer 100 mm tiefen Nische, ihre Griffbalken fahren mit; Ventilatorblock, seine Tür und die Gabel heben sich gemeinsam, wenn das Teil gehoben wird; die Blöcke hinter den Türen sind voll."),
        ("Frame, interior and traces have no solid.", "Rahmen, Inneres und Spuren haben kein Volumen."))
    f.write(drawn, modelled)


if __name__ == "__main__":
    for scale in (s50, s100, s200, s500):
        scale()
