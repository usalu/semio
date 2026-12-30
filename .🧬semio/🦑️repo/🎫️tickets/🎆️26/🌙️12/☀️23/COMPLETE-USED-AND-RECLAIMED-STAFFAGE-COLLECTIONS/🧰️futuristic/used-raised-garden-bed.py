"""🥬 A home-built larch raised bed with bowed long sides: the one fresh top board glows cyan, lettuces are holo bowls, a nasturtium bloom is the magenta gem on the cap.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant

s = Plant("used-raised-garden-bed", "larch-weathered", "leaf-green", "🪑️objects")
s.cut("""
slab frame post-sw D|0 .75 0 -.5 .09 -.5 .09 -.41 0 -.41|0 .75 0 -.5 .09 -.5 .09 -.41 0 -.41|-|-
slab frame post-se D|0 .75 1.91 -.5 2 -.5 2 -.41 1.91 -.41|0 .75 1.91 -.5 2 -.5 2 -.41 1.91 -.41|-|-
slab frame post-ne D|0 .75 1.91 .41 2 .41 2 .5 1.91 .5|0 .75 1.91 .41 2 .41 2 .5 1.91 .5|-|-
slab frame post-nw D|0 .75 0 .41 .09 .41 .09 .5 0 .5|0 .75 0 .41 .09 .41 .09 .5 0 .5|-|-
slab frame plank-south-1 D|0 .15 .09 -.5 .55 -.512 1.45 -.512 1.91 -.5 1.91 -.46 1.45 -.472 .55 -.472 .09 -.46|0 .15 .09 -.5 .55 -.51 1.45 -.51 1.91 -.5 1.91 -.46 1.45 -.47 .55 -.47 .09 -.46|-|-
slab frame plank-north-1 D|0 .15 .09 .46 .55 .468 1.45 .468 1.91 .46 1.91 .5 1.45 .508 .55 .508 .09 .5|0 .15 .09 .46 .55 .47 1.45 .47 1.91 .46 1.91 .5 1.45 .51 .55 .51 .09 .5|-|-
slab frame plank-west-1 D|0 .15 0 -.41 .04 -.41 .04 .41 0 .41|-|-|-
slab frame plank-east-1 D|0 .15 1.96 -.41 2 -.41 2 .41 1.96 .41|-|-|-
slab frame plank-south-2 H|.15 .3 .09 -.5 .55 -.524 1.45 -.524 1.91 -.5 1.91 -.46 1.45 -.484 .55 -.484 .09 -.46|.15 .3 .09 -.5 .55 -.525 1.45 -.525 1.91 -.5 1.91 -.46 1.45 -.485 .55 -.485 .09 -.46|-|-
slab frame plank-north-2 H|.15 .3 .09 .46 .55 .476 1.45 .476 1.91 .46 1.91 .5 1.45 .516 .55 .516 .09 .5|.15 .3 .09 .46 .55 .475 1.45 .475 1.91 .46 1.91 .5 1.45 .515 .55 .515 .09 .5|-|-
slab frame plank-west-2 H|.15 .3 0 -.41 .04 -.41 .04 .41 0 .41|-|-|-
slab frame plank-east-2 H|.15 .3 1.96 -.41 2 -.41 2 .41 1.96 .41|-|-|-
slab frame plank-south-3 L|.3 .45 .09 -.5 .55 -.53 1.45 -.53 1.91 -.5 1.91 -.46 1.45 -.49 .55 -.49 .09 -.46|.3 .45 .09 -.5 .55 -.53 1.45 -.53 1.91 -.5 1.91 -.46 1.45 -.49 .55 -.49 .09 -.46|-|-
slab frame plank-north-3 L|.3 .45 .09 .46 .55 .48 1.45 .48 1.91 .46 1.91 .5 1.45 .52 .55 .52 .09 .5|.3 .45 .09 .46 .55 .48 1.45 .48 1.91 .46 1.91 .5 1.45 .52 .55 .52 .09 .5|-|-
slab frame plank-west-3 L|.3 .45 0 -.41 .04 -.41 .04 .41 0 .41|-|-|-
slab frame plank-east-3 L|.3 .45 1.96 -.41 2 -.41 2 .41 1.96 .41|-|-|-
slab frame plank-south-4 H|.45 .6 .09 -.5 .55 -.522 1.45 -.522 1.91 -.5 1.91 -.46 1.45 -.482 .55 -.482 .09 -.46|.45 .6 .09 -.5 .55 -.52 1.45 -.52 1.91 -.5 1.91 -.46 1.45 -.48 .55 -.48 .09 -.46|-|-
slab frame plank-north-4 H|.45 .6 .09 .46 .55 .474 1.45 .474 1.91 .46 1.91 .5 1.45 .514 .55 .514 .09 .5|.45 .6 .09 .46 .55 .475 1.45 .475 1.91 .46 1.91 .5 1.45 .515 .55 .515 .09 .5|-|-
slab frame plank-west-4 H|.45 .6 0 -.41 .04 -.41 .04 .41 0 .41|-|-|-
slab frame plank-east-4 H|.45 .6 1.96 -.41 2 -.41 2 .41 1.96 .41|-|-|-
slab frame plank-south-5 C@larch-fresh|.6 .75 .09 -.5 .55 -.508 1.45 -.508 1.91 -.5 1.91 -.46 1.45 -.468 .55 -.468 .09 -.46|.6 .75 .09 -.5 .55 -.51 1.45 -.51 1.91 -.5 1.91 -.46 1.45 -.47 .55 -.47 .09 -.46|-|-
slab frame plank-north-5 L|.6 .75 .09 .46 .55 .465 1.45 .465 1.91 .46 1.91 .5 1.45 .505 .55 .505 .09 .5|.6 .75 .09 .46 .55 .465 1.45 .465 1.91 .46 1.91 .5 1.45 .505 .55 .505 .09 .5|-|-
slab frame plank-west-5 L|.6 .75 0 -.41 .04 -.41 .04 .41 0 .41|-|-|-
slab frame plank-east-5 L|.6 .75 1.96 -.41 2 -.41 2 .41 1.96 .41|-|-|-
slab frame wall-west H|-|0 .75 0 -.41 .04 -.41 .04 .41 0 .41|-|-
slab frame wall-east H|-|0 .75 1.96 -.41 2 -.41 2 .41 1.96 .41|-|-
slab frame wall-u H|-|-|0 .75 0 .5 0 -.5 2 -.5 2 .5 1.94 .5 1.94 -.44 .06 -.44 .06 .5|-
slab frame wall-north H|-|-|0 .75 .06 .44 1.94 .44 1.94 .5 .06 .5|-
slab frame fresh-board C@larch-fresh|-|-|.6 .75 0 -.52 2 -.52 2 -.44 0 -.44|.59 .79 -.02 -.52 2.02 -.52 2.02 -.42 -.02 -.42
slab frame box-u H|-|-|-|0 .79 -.02 -.42 -.02 .52 2.02 .52 2.02 -.42 1.92 -.42 1.92 .42 .08 .42 .08 -.42
slab frame box-south H|-|-|-|0 .59 -.02 -.52 2.02 -.52 2.02 -.42 -.02 -.42
slab frame cap-south H|.75 .79 -.02 -.52 2.008 -.52 1.858 -.37 .13 -.37|.75 .79 -.02 -.52 2.008 -.52 1.858 -.37 .13 -.37|-|-
slab frame cap-east D|.75 .79 2.02 -.52 2.02 .52 1.87 .37 1.87 -.37|.75 .79 2.02 -.52 2.02 .52 1.87 .37 1.87 -.37|-|-
slab frame cap-north H|.75 .79 2.02 .52 -.02 .52 .13 .37 1.87 .37|.75 .79 2.02 .52 -.02 .52 .13 .37 1.87 .37|.75 .8 .13 .37 1.87 .37 1.87 .52 .13 .52|-
slab frame cap-west D|.75 .79 -.02 .52 -.02 -.52 .13 -.37 .13 .37|.75 .79 -.02 .52 -.02 -.52 .13 -.37 .13 .37|-|-
slab frame cap-u L|-|-|.75 .8 -.02 .52 -.02 -.52 2.02 -.52 2.02 .52 1.87 .52 1.87 -.37 .13 -.37 .13 .52|-
slab frame cap-polish O@larch-weathered|.79 .792 .72 -.52 1.28 -.52 1.3 -.5 1.3 -.37 .7 -.37 .7 -.5|-|-|-
slab frame fill H@woody-fill|0 .3 .04 -.41 .09 -.46 1.91 -.46 1.96 -.41 1.96 .41 1.91 .46 .09 .46 .04 .41|-|-|-
slab soil soil D@soil-moist|.3 .73 .04 -.41 .09 -.46 1.91 -.46 1.96 -.41 1.96 .41 1.91 .46 .09 .46 .04 .41|.3 .73 .04 -.41 .09 -.46 1.91 -.46 1.96 -.41 1.96 .41 1.91 .46 .09 .46 .04 .41|.3 .73 .06 -.4 .1 -.44 1.9 -.44 1.94 -.4 1.94 .4 1.9 .44 .1 .44 .06 .4|0 .73 .08 -.42 1.92 -.42 1.92 .42 .08 .42
""")
from bench_c import octa, r4


def gem(sheet, sid, swatch, material, cx, cz, y0, y1, r0, r1):
    """💎 One faceted plant body on `plants`: an octagon about (`cx`, `cz`) pushed from the height `y0` to `y1`, its half width going from `r0` to `r1`; trapezoids in both elevations, the octagon in plan."""
    big = max(r0, r1)
    ring = [[r4(a), r4(b)] for a, b in octa(cx, cz, big)]
    taper = {} if r0 == r1 else {"taperTo": [r4(r0 / big), r4(r1 / big)]}
    sheet._solid("plants", sid, swatch, material, "body", {"kind": "extrude", "plane": "zx", "profile": [[w, u] for u, w in ring], "from": r4(y0), "to": r4(y1), **taper})
    order = sheet._order("plants", [[cx + a * r, y, cz + b * r] for y, r in ((y0, r0), (y1, r1)) for a in (-1, 1) for b in (-1, 1)], 0)
    side = [[cx - r0, y0], [cx + r0, y0], [cx + r1, y1], [cx - r1, y1]]
    front = [[y0, cz - r0], [y0, cz + r0], [y1, cz + r1], [y1, cz - r1]]
    for view, points, sweep, span in (("e", side, "w", (cz - big, cz + big)), ("f", front, "u", (cx - big, cx + big)), ("p", ring, "v", (y0, y1))):
        sheet._shape("plants", sid, swatch, "body", order, {"kind": "poly", "points": [[r4(p), r4(q)] for p, q in points], "closed": True, "solid": {"kind": "extruded", "sweep": sweep, "z0": r4(span[0]), "z1": r4(span[1])}}, view)


fine, panel, module, glyph = s.sheets
for name, x, z in (("a1", .30, -.20), ("a2", .31, .01), ("b1", .66, -.21), ("b2", .65, .00), ("b3", .67, .21)):
    gem(fine, f"lettuce-{name}", "holo", "leaf-green", x, z, .73, .80, .05, .10)
    gem(fine, f"lettuce-{name}-heart", "visor", "leaf-green", x, z, .80, .84, .045, .03)
    gem(panel, f"lettuce-{name}", "holo", "leaf-green", x, z, .73, .82, .05, .105)
gem(fine, "lettuce-stump", "visor", "leaf-green", .30, .21, .73, .75, .02, .02)
gem(fine, "kale-1-stem", "visor", "leaf-green", 1.10, -.16, .73, .90, .015, .015)
gem(fine, "kale-1-keel", "visor", "leaf-green", 1.10, -.16, .88, 1.02, .05, .16)
gem(fine, "kale-1-crown", "holo", "leaf-green", 1.10, -.16, 1.02, 1.15, .16, .05)
gem(fine, "kale-2-stem", "visor", "leaf-green", 1.24, .19, .73, .88, .015, .015)
gem(fine, "kale-2-keel", "visor", "leaf-green", 1.24, .19, .86, .98, .05, .14)
gem(fine, "kale-2-crown", "holo", "leaf-green", 1.24, .19, .98, 1.10, .14, .05)
gem(fine, "stake", "visor", "leaf-green", 1.17, -.09, .73, 1.15, .00625, .00625)
gem(fine, "chives-1", "visor", "leaf-green", 1.62, .24, .73, .96, .025, .07)
gem(fine, "chives-2", "visor", "leaf-green", 1.75, .05, .73, .92, .025, .06)
gem(fine, "thyme", "visor", "leaf-green", 1.84, -.12, .73, .78, .10, .07)
gem(fine, "nasturtium-leaf-1", "holo", "leaf-green", 1.78, -.32, .74, .748, .05, .05)
gem(fine, "nasturtium-leaf-2", "holo", "leaf-green", 1.93, -.24, .79, .798, .05, .05)
gem(fine, "nasturtium-leaf-3", "holo", "leaf-green", 1.98, -.08, .795, .803, .05, .05)
gem(fine, "nasturtium-bloom", "magenta", "leaf-green", 1.90, -.15, .79, .83, .03, .012)
gem(panel, "kale-1", "holo", "leaf-green", 1.10, -.16, .73, 1.15, .03, .15)
gem(panel, "kale-2", "holo", "leaf-green", 1.24, .19, .73, 1.10, .03, .13)
gem(panel, "chives-1", "visor", "leaf-green", 1.62, .24, .73, .96, .03, .08)
gem(panel, "chives-2", "visor", "leaf-green", 1.75, .05, .73, .92, .03, .07)
gem(panel, "herbs", "visor", "leaf-green", 1.84, -.14, .73, .79, .11, .08)
gem(panel, "nasturtium-bloom", "magenta", "leaf-green", 1.93, -.22, .79, .84, .03, .015)
gem(module, "salad-1", "holo", "leaf-green", .31, -.09, .73, .85, .12, .20)
gem(module, "salad-2", "holo", "leaf-green", .66, .00, .73, .86, .14, .24)
gem(module, "kale-1", "visor", "leaf-green", 1.10, -.14, .73, 1.15, .05, .17)
gem(module, "kale-2", "visor", "leaf-green", 1.28, .19, .73, 1.10, .05, .15)
gem(module, "chives", "holo", "leaf-green", 1.68, .15, .73, .95, .05, .10)
gem(module, "herbs", "holo", "leaf-green", 1.82, -.15, .73, .80, .12, .08)
gem(module, "nasturtium-bloom", "magenta", "leaf-green", 1.94, -.20, .80, .86, .04, .02)
gem(glyph, "salad", "holo", "leaf-green", .48, .00, .73, .90, .22, .30)
gem(glyph, "kale", "visor", "leaf-green", 1.20, .02, .73, 1.15, .10, .22)
gem(glyph, "herbs", "holo", "leaf-green", 1.72, .03, .73, .88, .12, .17)

s.finish(
    ["A used larch raised bed 2 m by 1 m, 0.79 m high, home-built from five plank courses per side in changing navy; the one fresh top board on the south side is the cyan light.",
     "Ein gebrauchtes Lärchen-Hochbeet von 2 m mal 1 m, 0,79 m hoch, selbst gebaut aus fünf Brettlagen je Seite in wechselndem Marineblau; das eine frische oberste Brett der Südseite ist das Zyanlicht.",
     "Corner posts show at the corners, the long sides bow outwards between them, most at the third course; a mitred cap of 150 mm; low holo lettuce bowls, two tall kale crystals to 1.15 m, a nasturtium bloom as the magenta gem on the east cap.",
     "Eckpfosten zeigen sich an den Ecken, die Längsseiten bauchen dazwischen aus, am stärksten an der dritten Lage; eine Abdeckung von 150 mm auf Gehrung; niedrige Holo-Salatschalen, zwei hohe Kohlkristalle bis 1,15 m, eine Kapuzinerblüte als Magenta-Stein auf der Ostabdeckung."],
    [["Every plank a plate, the bow of the long ones as a faceted bulge of 8 to 30 mm; the splash zone is the dark bottom course; cap in four mitred boards with the south-east mitre opened 12 mm and the polished stretch as a holo plate; lettuce as bowl and heart, kale as stem, keel and crown, chives as flaring tufts, nasturtium as three octagonal leaves.",
      "Jedes Brett eine Platte, der Bauch der langen als facettierte Wölbung von 8 bis 30 mm; die Spritzwasserzone ist die dunkle unterste Lage; Abdeckung in vier Brettern auf Gehrung mit der um 12 mm geöffneten Südost-Gehrung und der blank gescheuerten Strecke als Holo-Platte; Salat als Schale und Herz, Kohl als Strunk, Kiel und Krone, Schnittlauch als sich öffnende Büschel, Kapuzinerkresse als drei achteckige Blätter.",
      "Screws, drying checks, single leaves and blades, vines, plank set-back.",
      "Schrauben, Trockenrisse, einzelne Blätter und Halme, Ranken, Brettversatz."],
     ["End walls one plate each; bows rounded to 5 mm; lettuce one bowl, kale one inverted cone, thyme and nasturtium one pad; bloom a node of 60 mm.",
      "Stirnwände je eine Platte; Bäuche auf 5 mm gerundet; Salat eine Schale, Kohl ein umgekehrter Kegel, Thymian und Kapuzinerkresse ein Polster; Blüte ein Knoten von 60 mm.",
      "Woody fill, end plank joints, polished stretch, lettuce hearts and stump, stake, nasturtium leaves.",
      "Holzfüllung, Fugen der Stirnbretter, blanke Strecke, Salatherzen und Strunk, Stab, Kapuzinerblätter."],
     ["Walls 60 mm as a U and the north wall, posts and plank joints merged in; fresh board as a box 20 mm proud; cap as U and north board; lettuces in two bowls, chives one tuft.",
      "Wände von 60 mm als U und Nordwand, Pfosten und Brettfugen aufgenommen; frisches Brett als Kasten, 20 mm vorstehend; Abdeckung als U und Nordbrett; Salate in zwei Schalen, Schnittlauch ein Büschel.",
      "Bow, posts, single planks, splash zone, opened mitre.",
      "Bauch, Pfosten, einzelne Bretter, Spritzwasserzone, geöffnete Gehrung."],
     ["Box of the cap size with walls widened to 100 mm; the fresh board is the full south course of 0.2 m in cyan; one earth block; planting as salad bowl, kale crystal and herb bowl, raised to 0.90 m so they print.",
      "Kasten in Abdeckungsgrösse mit auf 100 mm verbreiterten Wänden; das frische Brett ist die volle Südlage von 0,2 m in Zyan; ein Erdblock; Bepflanzung als Salatschale, Kohlkristall und Kräuterschale, auf 0,90 m angehoben, damit sie drucken.",
      "Cap as a part of its own, chives, bloom.",
      "Abdeckung als eigenes Teil, Schnittlauch, Blüte."]])
from fine_lines import fine_lines
from paint_order import paint_order
fine_lines(s, {100: 0.12, 200: 0.09, 500: 0.04}, {500: 0.08})
paint_order(s)
