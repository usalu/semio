"""❄️ A used split outdoor unit on a one-way pallet: a navy case with a cyan octagonal guard rim round the pale three-blade rotor, a visor comb of coil fins with a holo dent at the coil end, a bleached holo field on the lid, two cyan valve caps, and beside it the two wall brackets lying upside down with their cut anchors as magenta marks.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from math import cos, radians, sin
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from bench_c import T, octa
from fine_lines import fine_lines
from paint_order import paint_order


def row(points):
    """🧵 Point pairs as the cell text of one part."""
    return " ".join(f"{a:.4f} {b:.4f}" for a, b in points)


def eight(a, b, r, rb=None):
    """🛑 An octagon of the flat half widths `r` and `rb` about (a, b)."""
    return row(octa(a, b, r, rb))


def arch(side, outer, inner):
    """🌗 One half of an octagonal ring about the fan shaft of the bone `unit` (0.30 up, 0.03 to the right), `side` 1 above and -1 below."""
    def half(r):
        return [(0, -r), (r * T, -r), (r, -r * T), (r, r * T), (r * T, r), (0, r)]
    return row([(.30 + side * v, -.03 + w) for v, w in half(outer) + half(inner)[::-1]])


def rotor(*blade):
    """🌀 Three blades of one hand-drawn outline (up, left) joined to one star about the shaft."""
    return row([(v * cos(a) - w * sin(a), v * sin(a) + w * cos(a)) for a in (0, radians(120), radians(240)) for v, w in blade])


def blade(turn):
    """🍃 The single blade of 1:50, turned about the shaft."""
    a = radians(turn)
    return row([(v * cos(a) - w * sin(a), v * sin(a) + w * cos(a)) for v, w in ((.045, -.028), (.115, -.095), (.18, -.06), (.19, .015), (.125, .035), (.045, .028))])


s = Plant("used-split-outdoor-unit", "bleached-paint", "guard-wire", "🧱️components")
s.cut(f"""
facet pallet bearer-near D@spruce-weathered|-.5 -.42 0 .01 .01 0 .6 0 .6 .026 .43 .038 .6 .05 .6 .08 0 .08|-.5 -.42 0 .015 .015 0 .6 0 .6 .02 .4 .036 .6 .052 .6 .075 0 .075|-|-
facet pallet bearer-mid D@spruce-weathered|-.04 .04 0 .01 .01 0 .59 0 .6 .01 .6 .08 0 .08|-.04 .04 0 .015 .015 0 .585 0 .6 .015 .6 .075 0 .075|-|-
facet pallet bearer-far D@spruce-weathered|.42 .5 0 .01 .01 0 .59 0 .6 .01 .6 .08 0 .08|.42 .5 0 .015 .015 0 .585 0 .6 .015 .6 .075 0 .075|-|-
facet pallet board-1 L@spruce-weathered|-.5 .5 0 .08 .1 .08 .1 .094 .094 .1 .006 .1 0 .094|-.5 .5 0 .075 .16 .075 .16 .09 .15 .1 .01 .1 0 .09|-|-
facet pallet board-2 H@spruce-weathered|-.5 .5 .125 .08 .225 .08 .225 .094 .219 .1 .131 .1 .125 .094|-|-|-
facet pallet board-3 L@spruce-weathered|-.5 .5 .25 .08 .35 .08 .35 .094 .344 .1 .256 .1 .25 .094|-.5 .5 .22 .075 .38 .075 .38 .09 .37 .1 .23 .1 .22 .09|-|-
facet pallet board-4 H@spruce-weathered|-.5 .5 .375 .08 .475 .08 .475 .094 .469 .1 .381 .1 .375 .094|-|-|-
facet pallet board-5 L@spruce-weathered|-.5 .5 .5 .08 .6 .08 .6 .094 .594 .1 .506 .1 .5 .094|-.5 .5 .44 .075 .6 .075 .6 .09 .59 .1 .45 .1 .44 .09|-|-
cross pallet pallet-frame D@spruce-weathered|-|-|0 .6 0 -.5 0 -.4 .045 -.4 .045 -.05 0 -.05 0 .05 .045 .05 .045 .4 0 .4 0 .5 .07 .5 .07 -.5|-
facet pallet pallet-deck L@spruce-weathered|-|-|-.5 .5 0 .07 .6 .07 .6 .08 .58 .1 .02 .1 0 .08|-
facet pallet pallet-slab D@spruce-weathered|-|-|-|-.5 .5 0 0 .6 0 .6 .07 .57 .1 .03 .1 0 .07
slab unit foot-right H@galvanised-steel|0 .02 0 -.215 .27 -.215 .28 -.205 .28 -.175 .27 -.165 0 -.165|-|-|-
slab unit foot-left H@galvanised-steel|0 .02 0 .325 .27 .325 .28 .335 .28 .365 .27 .375 0 .375|-|-|-
cross unit base-pan D@galvanised-steel|0 .265 .02 -.29 .03 -.3 .05 -.3 .05 .46 .03 .46 .02 .45|0 .265 0 -.22 0 -.16 .02 -.16 .02 .32 0 .32 0 .38 .02 .38 .02 .445 .035 .46 .055 .46 .055 -.3 .035 -.3 .02 -.285 .02 -.22|0 .265 0 -.27 .03 -.3 .06 -.3 .06 .46 .03 .46 0 .43|-
slab unit coil-core D@fins-aluminium|.05 .53 .01 -.288 .205 -.288 .205 -.262 .036 -.262 .036 .22 .01 .22|.055 .52 0 -.28 .24 -.28 .24 -.25 .03 -.25 .03 .22 0 .22|.06 .5 0 -.27 .235 -.27 .235 -.235 .05 -.235 .05 .22 0 .22|-
facet unit coil-side-fins V@fins-aluminium|-.3 -.288 .005 .05 .205 .05 .205 .53 .17 .53 .17 .08 .15 .08 .15 .53 .115 .53 .115 .08 .095 .08 .095 .53 .06 .53 .06 .08 .04 .08 .04 .53 .005 .53|-.3 -.28 0 .055 .24 .055 .24 .52 .185 .52 .185 .09 .1475 .09 .1475 .52 .0925 .52 .0925 .09 .055 .09 .055 .52 0 .52|-.3 -.27 0 .06 .235 .06 .235 .5 .145 .5 .145 .11 .09 .11 .09 .5 0 .5|-
cross unit coil-back-fins V@fins-aluminium|0 .01 .05 -.3 .53 -.3 .53 -.24 .08 -.24 .08 -.208 .53 -.208 .53 -.148 .08 -.148 .08 -.116 .53 -.116 .53 -.056 .08 -.056 .08 -.024 .53 -.024 .53 .036 .08 .036 .08 .068 .53 .068 .53 .128 .08 .128 .08 .16 .53 .16 .53 .22 .05 .22|-|-|-
facet unit side-dent O@fins-aluminium|-.303 -.3 .042 .31 .07 .275 .125 .285 .155 .345 .135 .415 .08 .43 .048 .39|-.305 -.3 .04 .3 .08 .26 .15 .275 .185 .345 .155 .42 .085 .44 .045 .39|-|-
cross unit back-dent O@fins-aluminium|-.003 0 .165 -.21 .2 -.25 .275 -.24 .315 -.185 .3 -.085 .245 -.035 .185 -.07 .155 -.14|-|-|-
facet unit corner-strip H|-.3 -.288 .205 .05 .25 .05 .25 .53 .205 .53|-|-|-
facet unit corner-rust O|-.303 -.3 .155 .05 .265 .05 .265 .31 .25 .225 .235 .255 .215 .14 .19 .165 .175 .08|-|-|-
cross unit corner-rust-front O|.265 .268 .05 -.3 .31 -.3 .225 -.285 .2 -.27 .15 -.262 .1 -.215 .075 -.195 .05 -.15|-|-|-
facet unit coil-end V@fins-aluminium|-|-|-|-.3 -.2 0 0 .265 0 .265 .46 0 .46
facet unit case H|-|-|-|-.2 .46 0 0 .265 0 .265 .46 0 .46
cross unit front-upper H|.25 .265 .3 -.3 .53 -.3 .53 .22 .3 .22 .3 .175 .385 .175 .505 .055 .505 -.115 .385 -.235 .3 -.235|.24 .265 .3 -.3 .52 -.3 .52 .22 .3 .22 .3 .165 .3808 .165 .495 .0508 .495 -.1108 .3808 -.225 .3 -.225|.235 .265 .3 -.3 .5 -.3 .5 .22 .3 .22 .3 .15 .3746 .15 .48 .0446 .48 -.1046 .3746 -.21 .3 -.21|-
cross unit front-lower H|.25 .265 .3 -.3 .3 -.235 .215 -.235 .095 -.115 .095 .055 .215 .175 .3 .175 .3 .22 .05 .22 .05 -.3|.24 .265 .3 -.3 .3 -.225 .2192 -.225 .105 -.1108 .105 .0508 .2192 .165 .3 .165 .3 .22 .055 .22 .055 -.3|.235 .265 .3 -.3 .3 -.21 .2254 -.21 .12 -.1046 .12 .0446 .2254 .15 .3 .15 .3 .22 .06 .22 .06 -.3|-
cross unit service-panel L|.25 .265 .05 .22 .53 .22 .53 .46 .06 .46 .05 .45|.24 .265 .055 .22 .52 .22 .52 .46 .075 .46 .055 .44|.235 .265 .06 .22 .5 .22 .5 .46 .06 .46|-
cross unit back-panel H|0 .0125 .05 .22 .53 .22 .53 .46 .05 .46|0 .025 .055 .22 .52 .22 .52 .46 .055 .46|-|-
facet unit partition D@galvanised-steel|.22 .2325 .0125 .05 .25 .05 .25 .53 .0125 .53|.22 .245 .025 .055 .24 .055 .24 .52 .025 .52|-|-
facet unit side-panel H|.4475 .46 .0125 .05 .25 .05 .25 .53 .0125 .53|.435 .46 .025 .055 .24 .055 .24 .52 .025 .52|-|-
facet unit chamber H|-|-|.22 .46 0 .06 .235 .06 .235 .5 0 .5|-
cross unit lid L|0 .265 .53 -.3 .54 -.3 .55 -.29 .55 .45 .54 .46 .53 .46|0 .265 .52 -.3 .535 -.3 .55 -.285 .55 .445 .535 .46 .52 .46|0 .265 .5 -.3 .52 -.3 .55 -.27 .55 .43 .52 .46 .5 .46|0 .265 .46 -.3 .51 -.3 .55 -.26 .55 .42 .51 .46 .46 .46
slab unit lid-bleach O|.55 .552 .025 -.27 .215 -.27 .24 -.245 .24 .06 .205 .1 .215 .15 .16 .19 .025 .19|.55 .554 .03 -.26 .2 -.26 .235 -.225 .235 .06 .195 .11 .195 .19 .03 .19|.55 .556 .04 -.25 .19 -.25 .225 -.215 .225 .08 .16 .17 .04 .17|-
slab unit lid-seam D|.55 .552 .01 .214 .255 .214 .255 .228 .01 .228|-|-|-
cross unit label-ghost O|.265 .267 .41 .285 .49 .285 .5 .295 .5 .425 .42 .425 .41 .415|.265 .27 .4 .28 .485 .28 .5 .295 .5 .43 .415 .43 .4 .415|.265 .275 .32 .27 .45 .27 .45 .41 .35 .41 .32 .38|-
cross unit guard-rust O|.265 .268 .05 .05 .05 .215 .135 .215 .1 .185 .105 .15 .07 .11|-|-|-
facet unit side-cover L@cover-plastic|.46 .48 .06 .225 .075 .21 .195 .21 .21 .225 .21 .435 .195 .45 .075 .45 .06 .435|.46 .485 .06 .23 .08 .21 .19 .21 .21 .23 .21 .43 .19 .45 .08 .45 .06 .43|-|-
facet unit liquid-valve O@brass|.46 .486 {eight(.16, .1, .011)}|-|-|-
facet unit gas-valve O@brass|.46 .486 {eight(.16, .155, .013)}|-|-|-
facet unit liquid-cap C@brass|.486 .5 {eight(.16, .1, .015)}|.46 .5 {eight(.16, .095, .017)}|-|-
facet unit gas-cap C@brass|.486 .5 {eight(.16, .155, .018)}|.46 .5 {eight(.16, .155, .02)}|-|-
facet unit valve-block C@brass|-|-|.46 .5 .12 .09 .14 .07 .18 .07 .2 .09 .2 .17 .18 .19 .14 .19 .12 .17|.46 .5 .08 .13 .19 .13 .19 .25 .08 .25
cross unit fan-motor H@galvanised-steel|.085 .165 {eight(.3, -.03, .045)}|.08 .165 {eight(.3, -.03, .05)}|.06 .16 {eight(.3, -.03, .06)}|-
cross unit motor-post H@galvanised-steel|.095 .115 .05 -.045 .53 -.045 .53 -.015 .05 -.015|-|-|-
turn fan hub D@fan-plastic|1 0 .05 .042 .05 .055 .034|1 0 .055 .04 .055|-|-
cross fan blade-a L@fan-plastic|.012 .028 {blade(0)}|-|-|-
cross fan blade-b L@fan-plastic|.012 .028 {blade(120)}|-|-|-
cross fan blade-c L@fan-plastic|.012 .028 {blade(240)}|-|-|-
cross fan rotor L@fan-plastic|-|.01 .035 {rotor((.045, -.03), (.11, -.095), (.17, -.065), (.18, .02), (.045, .03))}|0 .05 {rotor((.05, -.03), (.1, -.095), (.165, -.06), (.165, .03), (.05, .03))}|-
cross unit guard-rim-top C|.265 .28 {arch(1, .225, .195)}|.265 .285 {arch(1, .225, .185)}|.265 .29 {arch(1, .225, .165)}|-
cross unit guard-rim-bottom C|.265 .28 {arch(-1, .225, .195)}|.265 .285 {arch(-1, .225, .185)}|.265 .29 {arch(-1, .225, .165)}|-
cross unit guard-ring-top O|.274 .284 {arch(1, .125, .108)}|-|-|-
cross unit guard-ring-bottom O|.274 .284 {arch(-1, .125, .108)}|-|-|-
facet unit spoke-top O|-.036 -.024 .268 .495 .28 .495 .288 .33 .276 .33|-|-|-
facet unit spoke-bottom O|-.036 -.024 .268 .105 .28 .105 .288 .27 .276 .27|-|-|-
slab unit spoke-right O|.294 .306 .268 -.225 .28 -.225 .288 -.06 .276 -.06|-|-|-
slab unit spoke-left O|.294 .306 .268 .165 .28 .165 .288 0 .276 0|-|-|-
cross unit guard-bar-up O|-|.268 .283 .113 -.0375 .487 -.0375 .487 -.0225 .113 -.0225|-|-
cross unit guard-bar-across O|-|.268 .283 .2925 -.217 .3075 -.217 .3075 .157 .2925 .157|-|-
cross unit guard-cap O|.278 .29 {eight(.3, -.03, .036)}|.275 .29 {eight(.3, -.03, .045)}|.265 .29 {eight(.3, -.03, .05)}|-
cross unit guard-disc C|-|-|-|.265 .28 {eight(.27, -.03, .2)}
cross fan rotor-disc D@fan-plastic|-|-|-|.11 .12 {rotor((.045, -.04), (.11, -.06), (.125, .02), (.1, .045), (.045, .04))}
facet bracket-near angle-near H@bracket-steel|-.02 .02 0 0 .42 0 .42 -.02 .41 -.03 .03 -.03 .03 -.29 .02 -.3 0 -.3|-.02 .02 0 0 .42 0 .42 -.015 .4 -.035 .035 -.035 .035 -.285 .02 -.3 0 -.3|-.02 .02 0 0 .42 0 .38 -.045 .05 -.045 .05 -.3 0 -.3|-.0225 .0925 0 0 .42 0 .37 -.075 .08 -.075 .08 -.3 0 -.3
facet bracket-near strut-near L@bracket-steel|-.008 .008 .03 -.283 .342 -.03 .305 -.03 .03 -.253|-.0125 .0125 .035 -.285 .345 -.035 .3 -.035 .035 -.249|-|-
cross bracket-near anchor-near-upper M@anchor-steel|-.006 .042 {eight(-.075, 0, .013, .023)}|-.01 .05 {eight(-.09, 0, .02, .026)}|-.01 .065 -.1 -.025 -.1 .025 -.16 .025 -.16 -.025|-.01 .095 -.11 -.0325 -.11 .1025 -.19 .1025 -.19 -.0325
cross bracket-near anchor-near-lower M@anchor-steel|-.006 .042 {eight(-.2, 0, .013, .023)}|-|-|-
facet bracket-far angle-far D@bracket-steel|-.02 .02 0 0 .42 0 .42 -.02 .41 -.03 .03 -.03 .03 -.29 .02 -.3 0 -.3|-.02 .02 0 0 .42 0 .42 -.015 .4 -.035 .035 -.035 .035 -.285 .02 -.3 0 -.3|-.02 .02 0 0 .42 0 .38 -.045 .05 -.045 .05 -.3 0 -.3|-
facet bracket-far strut-far L@bracket-steel|-.008 .008 .03 -.283 .342 -.03 .305 -.03 .03 -.253|-.0125 .0125 .035 -.285 .345 -.035 .3 -.035 .035 -.249|-|-
cross bracket-far anchor-far-upper M@anchor-steel|-.006 .042 {eight(-.075, 0, .013, .023)}|-.01 .05 {eight(-.09, 0, .02, .026)}|-.01 .065 -.1 -.025 -.1 .025 -.16 .025 -.16 -.025|-
cross bracket-far anchor-far-lower M@anchor-steel|-.006 .042 {eight(-.2, 0, .013, .023)}|-|-|-
""")
s.finish(
    ["A used split outdoor unit stands on a small one-way pallet: a navy case with a cyan octagonal guard rim around a pale three-blade rotor, a comb of visor fins at the coil end, two cyan valve caps at the other, and beside it the two dismantled wall brackets, upside down, with their cut anchors in magenta.",
     "Ein gebrauchtes Split-Außengerät steht auf einer kleinen Einwegpalette: ein marineblaues Gehäuse mit zyanblauem achteckigem Gitterrand um ein helles dreiflügeliges Laufrad, ein Kamm aus Visierlamellen am Registerende, zwei zyanblaue Ventilkappen am anderen, daneben die zwei abgebauten Wandkonsolen, kopfüber, mit ihren abgeschnittenen Ankern in Magenta.",
     "A case 0.76 m wide, 0.55 m high and 0.265 m deep, 0.80 m over the valves, with a guard of 0.45 m set off-centre towards the coil end; brackets with an arm of 0.42 m and a leg of 0.30 m; a pallet of 1.0 by 0.6 by 0.1 m; 0.65 m high in all.",
     "Ein Gehäuse von 0,76 m Breite, 0,55 m Höhe und 0,265 m Tiefe, 0,80 m über den Ventilen, mit einem Schutzgitter von 0,45 m, das zum Registerende versetzt ist; Konsolen mit 0,42 m Arm und 0,30 m Schenkel; eine Palette von 1,0 mal 0,6 mal 0,1 m; insgesamt 0,65 m hoch."],
    [["The case is a shell of thin plates, open through the guard to the deep coil; the front is two halves around an octagonal opening beside a paler service panel; the coil is a deep core with standing visor fins, its two flattened patches are holo scars; the guard is a cyan rim, one holo ring, four spokes and a cap; the bleached lid carries a holo field, the ghost of the label is a holo plate, rust is a holo wedge at the corner and one under the guard; the near bearer is split; every bracket is one angle with a pale strut and two magenta anchors.",
      "Das Gehäuse ist eine Schale aus dünnen Platten, durch das Gitter offen bis zum tiefen Register; die Front besteht aus zwei Hälften um eine achteckige Öffnung neben einem helleren Serviceblech; das Register ist ein tiefer Kern mit stehenden Visierlamellen, seine zwei plattgedrückten Stellen sind Holo-Narben; das Gitter ist ein zyanblauer Rand, ein Holo-Ring, vier Speichen und eine Kappe; der ausgebleichte Deckel trägt ein Holo-Feld, der Schatten des Etiketts ist eine Holo-Platte, Rost ein Holo-Keil an der Ecke und einer unter dem Gitter; das vordere Kantholz ist gespalten; jede Konsole ist ein Winkel mit heller Strebe und zwei magentafarbenen Ankern.",
      "Compressor, accumulator and control box inside the closed chamber, the other guard wires, stem caps, anchor nuts, the channel section of the brackets.",
      "Verdichter, Abscheider und Schaltkasten in der geschlossenen Kammer, die übrigen Gitterdrähte, Spindelkappen, Ankermuttern, das U-Profil der Konsolen."],
     ["Plates of 25 mm; three broad fins at the coil end; the pan and its feet are one piece; the three blades are one star on a deep hub; the guard is the rim, two crossed bars and a cap; three deck boards; one anchor per bracket.",
      "Platten von 25 mm; drei breite Lamellen am Registerende; Wanne und Füße sind ein Stück; die drei Flügel sind ein Stern auf tiefer Nabe; das Gitter ist der Rand, zwei gekreuzte Stäbe und eine Kappe; drei Deckbretter; ein Anker je Konsole.",
      "Fins and dent at the back, the inner guard ring, rust, the lid seam, the corner strip, the valve bodies.",
      "Lamellen und Delle an der Rückseite, der innere Gitterring, Rost, die Deckelfuge, der Eckstreifen, die Ventilkörper."],
     ["Two broad fins; the machine chamber is one block; the pallet is a frame of three runners under one deck; the guard is a wide cyan rim with a cap in front of the star; the valves are one cyan block; a magenta sleeve marks the anchors on each bracket leg.",
      "Zwei breite Lamellen; die Maschinenkammer ist ein Block; die Palette ist ein Rahmen aus drei Kufen unter einem Deck; das Gitter ist ein breiter zyanblauer Rand mit einer Kappe vor dem Stern; die Ventile sind ein zyanblauer Block; eine magentafarbene Hülse markiert die Anker an jedem Konsolenschenkel.",
      "Bracket struts, spokes, the fin dent, the side cover, the deck gaps, the split in the bearer.",
      "Konsolenstreben, Speichen, die Lamellendelle, die Seitenabdeckung, die Deckfugen, der Spalt im Kantholz."],
     ["Nine plates: the pallet slab, the case with its visor coil end and a lid of 90 mm, the guard as a cyan disc with the rotor as a dark star in front of it, the valve block, both brackets as one angle 115 mm wide with one magenta band.",
      "Neun Platten: die Palettenplatte, das Gehäuse mit seinem Visier-Registerende und einem Deckel von 90 mm, das Gitter als zyanblaue Scheibe mit dem Laufrad als dunklem Stern davor, der Ventilblock, beide Konsolen als ein Winkel von 115 mm Breite mit einem magentafarbenen Band.",
      "The opening of the case, fins, the service panel, the label ghost, the bleached field, every fitting.",
      "Die Öffnung des Gehäuses, Lamellen, das Serviceblech, der Etikettenschatten, das ausgebleichte Feld, alle Beschläge."]])
fine_lines(s, {50: 0.12, 100: 0.1, 200: 0.07, 500: 0.04}, {50: 0.1, 100: 0.08, 200: 0.06, 500: 0.05})
paint_order(s)
