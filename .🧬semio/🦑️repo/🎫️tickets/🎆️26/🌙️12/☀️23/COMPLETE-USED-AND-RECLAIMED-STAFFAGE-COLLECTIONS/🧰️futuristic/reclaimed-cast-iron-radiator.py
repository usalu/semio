"""♨️ A fifteen-section cast-iron column radiator stands strapped on a Euro pallet with its sill board: a rank of navy combs under scalloped crowns, the replaced section as the cyan light, the lashing strap in magenta.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

REPLACED = 9
COMB = ".13 -.09 .81 -.09 .81 -.055 .194 -.055 .194 -.015 .81 -.015 .81 .015 .194 .015 .194 .055 .81 .055 .81 .09 .13 .09 .11 .07 .11 -.07"
END_COMB = ".13 -.09 .81 -.09 .81 -.05 .2 -.05 .2 -.02 .81 -.02 .81 .02 .2 .02 .2 .05 .81 .05 .81 .09 .13 .09 .11 .07 .11 -.07"


def n(value):
    """🔢 A length in metres without float noise."""
    return f"{round(value, 4):g}"


def octagon(a, b, r):
    """🛑 The eight corners of an octagon of half width `r` round (`a`, `b`)."""
    k = r * .4142
    return " ".join(f"{n(a + da)} {n(b + db)}" for da, db in ((r, -k), (r, k), (k, r), (-k, r), (-r, k), (-r, -k), (-k, -r), (k, -r)))


def sections():
    """🎹 1:50: every section is a comb (bottom header with three columns, 40 mm wide, the slits 20 mm; the columns of the end section at the valve are 5 mm stouter, so that they alone draw the outline of the open slots) under a crown with a scalloped top; the replaced tenth section has the squarer crown and is the light."""
    for i in range(15):
        a, b = .01 + .06 * i, .05 + .06 * i
        k = .005 if i == REPLACED else .015
        yield f"cross radiator comb-{i + 1:02d} {'C@cast-iron' if i == REPLACED else 'H'}|{n(a)} {n(b)} {END_COMB if i == 14 else COMB}|-|-|-"
        yield f"facet radiator crown-{i + 1:02d} {'C@cast-iron' if i == REPLACED else 'L'}|-.09 .09 {n(a)} .81 {n(b)} .81 {n(b)} {n(.9 - k)} {n(b - k)} .9 {n(a + k)} .9 {n(a)} {n(.9 - k)}|-|-|-"


def fins():
    """🎚️ 1:100: ten typified fins of 63 mm with slits of 30 mm, the seventh over the place of the replaced section."""
    for i in range(10):
        a, b = .093 * i, .093 * i + .063
        yield f"facet radiator fin-{i + 1:02d} {'C@cast-iron' if i == 6 else 'H'}|-|-.09 .09 {n(a)} .11 {n(b)} .11 {n(b)} .88 {n(b - .02)} .9 {n(a + .02)} .9 {n(a)} .88|-|-"


def bands():
    """🎛️ 1:200: the body as seven touching bands that step the navy, the replaced one 90 mm of light."""
    for i, (a, b, swatch, k) in enumerate(((0, .135, "H", .04), (.135, .27, "L", .04), (.27, .405, "H", .04), (.405, .54, "L", .04), (.54, .63, "C@cast-iron", .02), (.63, .765, "H", .04), (.765, .9, "L", .04))):
        yield f"facet radiator band-{i + 1} {swatch}|-|-|-.09 .09 {n(a)} .11 {n(b)} .11 {n(b)} {n(.9 - k)} {n(b - k)} .9 {n(a + k)} .9 {n(a)} {n(.9 - k)}|-"


s = Plant("reclaimed-cast-iron-radiator", "cast-iron", "brass", "🧱️components")
s.cut("\n".join([*sections(), *fins(), *bands()]) + f"""
sail pallet comb-near D@softwood|-.4 -.3 0 0 1.2 0 1.2 .1 1.055 .1 1.055 .04 1.037 .022 .6905 .022 .6725 .04 .6725 .1 .5275 .1 .5275 .04 .5095 .022 .163 .022 .145 .04 .145 .1 0 .1|-.4 -.3 0 0 1.2 0 1.2 .1 1.05 .1 1.05 .06 1.02 .03 .71 .03 .68 .06 .68 .1 .52 .1 .52 .06 .49 .03 .18 .03 .15 .06 .15 .1 0 .1|-.4 -.28 0 0 1.2 0 1.2 .106 1.04 .106 1.04 .036 .68 .036 .68 .106 .52 .106 .52 .036 .16 .036 .16 .106 0 .106|-
sail pallet comb-centre D@softwood|-.0725 .0725 0 0 1.2 0 1.2 .1 1.055 .1 1.055 .04 1.037 .022 .6905 .022 .6725 .04 .6725 .1 .5275 .1 .5275 .04 .5095 .022 .163 .022 .145 .04 .145 .1 0 .1|-.075 .075 0 0 1.2 0 1.2 .1 1.05 .1 1.05 .06 1.02 .03 .71 .03 .68 .06 .68 .1 .52 .1 .52 .06 .49 .03 .18 .03 .15 .06 .15 .1 0 .1|-.075 .075 0 0 1.2 0 1.2 .114 1.05 .114 1.05 .028 .67 .028 .67 .114 .53 .114 .53 .028 .15 .028 .15 .114 0 .114|-
sail pallet comb-far D@softwood|.3 .4 0 0 1.2 0 1.2 .1 1.055 .1 1.055 .04 1.037 .022 .6905 .022 .6725 .04 .6725 .1 .5275 .1 .5275 .04 .5095 .022 .163 .022 .145 .04 .145 .1 0 .1|.3 .4 0 0 1.2 0 1.2 .1 1.05 .1 1.05 .06 1.02 .03 .71 .03 .68 .06 .68 .1 .52 .1 .52 .06 .49 .03 .18 .03 .15 .06 .15 .1 0 .1|.28 .4 0 0 1.2 0 1.2 .114 1.05 .114 1.05 .028 .67 .028 .67 .114 .53 .114 .53 .028 .15 .028 .15 .114 0 .114|-
sail pallet cross-board-rear H@softwood|-.4 .4 0 .1 .145 .1 .145 .122 0 .122|-.4 .4 0 .1 .15 .1 .15 .122 0 .122|-|-
sail pallet cross-board-middle H@softwood|-.4 .4 .5275 .1 .6725 .1 .6725 .122 .5275 .122|-.4 .4 .52 .1 .68 .1 .68 .122 .52 .122|-|-
sail pallet cross-board-front H@softwood|-.4 .4 1.055 .1 1.2 .1 1.2 .122 1.055 .122|-.4 .4 1.05 .1 1.2 .1 1.2 .122 1.05 .122|-|-
sail pallet deck-board-1 L@softwood|-.4 -.255 0 .122 1.2 .122 1.2 .144 0 .144|-|-|-
sail pallet deck-board-2 H@softwood|-.2138 -.1138 0 .122 1.2 .122 1.2 .144 0 .144|-|-|-
sail pallet deck-board-3 L@softwood|-.0725 .0725 0 .122 1.2 .122 1.2 .144 0 .144|-|-|-
sail pallet deck-board-4 H@softwood|.1138 .2138 0 .122 1.2 .122 1.2 .144 0 .144|-|-|-
sail pallet deck-board-5 L@softwood|.255 .4 0 .122 1.2 .122 1.2 .144 0 .144|-|-|-
sail pallet plank-near L@softwood|-|-.4 -.215 0 .122 1.2 .122 1.2 .144 0 .144|-|-
sail pallet plank-centre H@softwood|-|-.088 .088 0 .122 1.2 .122 1.2 .144 0 .144|-|-
sail pallet plank-far L@softwood|-|.215 .4 0 .122 1.2 .122 1.2 .144 0 .144|-|-
sail pallet cross-beam-rear D@softwood|-|-|-.394 .394 .006 .114 .15 .114 .15 .134 .006 .134|-
sail pallet cross-beam-middle D@softwood|-|-|-.394 .394 .53 .114 .67 .114 .67 .134 .53 .134|-
sail pallet cross-beam-front D@softwood|-|-|-.394 .394 1.05 .114 1.194 .114 1.194 .134 1.05 .134|-
sail pallet deck-plank-near H@softwood|-|-|-.4 -.24 0 .106 1.2 .106 1.2 .144 0 .144|-
sail pallet deck-plank-centre H@softwood|-|-|-.09 .09 0 .114 1.2 .114 1.2 .144 0 .144|-
sail pallet deck-plank-far H@softwood|-|-|.24 .4 0 .114 1.2 .114 1.2 .144 0 .144|-
cross pallet pallet-slab D@softwood|-|-|-|0 1.2 0 -.4 0 -.28 .09 -.25 .09 -.1 0 -.07 0 .07 .09 .1 .09 .25 0 .28 0 .4 .144 .4 .144 -.4
cross radiator hub-top D|0 .9 {octagon(.855, 0, .033)}|0 .9 {octagon(.855, 0, .035)}|-|-
cross radiator hub-bottom D|0 .9 {octagon(.155, 0, .033)}|0 .9 {octagon(.155, 0, .035)}|-|-
cross radiator foot-rear-far D|.008 .052 0 .038 0 .09 .015 .09 .045 .076 .11 .09 .11 .046 .045 .054 .015 .038|-|-|-
cross radiator foot-rear-near D|.008 .052 0 -.038 0 -.09 .015 -.09 .045 -.076 .11 -.09 .11 -.046 .045 -.054 .015 -.038|-|-|-
cross radiator foot-front-far D|.848 .892 0 .038 0 .09 .015 .09 .045 .076 .11 .09 .11 .046 .045 .054 .015 .038|-|-|-
cross radiator foot-front-near D|.848 .892 0 -.038 0 -.09 .015 -.09 .045 -.076 .11 -.09 .11 -.046 .045 -.054 .015 -.038|-|-|-
cross radiator legs-rear D|-|0 .063 0 -.09 0 -.04 .07 -.05 .07 .05 0 .04 0 .09 .11 .09 .11 -.09|0 .1 0 -.09 0 -.03 .06 -.04 .06 .04 0 .03 0 .09 .11 .09 .11 -.09|-
cross radiator legs-front D|-|.837 .9 0 -.09 0 -.04 .07 -.05 .07 .05 0 .04 0 .09 .11 .09 .11 -.09|.8 .9 0 -.09 0 -.03 .06 -.04 .06 .04 0 .03 0 .09 .11 .09 .11 -.09|-
facet radiator mass-rear H|-|-|-|-.1 .1 0 0 .16 0 .2 .11 .53 .11 .53 .9 .04 .9 0 .86
facet radiator mass-replaced C@cast-iron|-|-|-|-.1 .1 .53 .11 .63 .11 .63 .9 .53 .9
facet radiator mass-front H|-|-|-|-.1 .1 .63 .11 .7 .11 .74 0 .9 0 .9 .86 .86 .9 .63 .9
cross radiator plug-top L|-.024 0 {octagon(.855, 0, .028)}|-|-|-
cross radiator plug-bottom L|.9 .924 {octagon(.155, 0, .028)}|-|-|-
facet radiator chip-a O@cast-iron|-.093 -.07 .135 .6 .15 .57 .165 .6 .15 .66|-|-|-
facet radiator chip-b O@cast-iron|-.093 -.07 .315 .34 .33 .31 .345 .35 .33 .38|-|-|-
facet radiator chip-c O@cast-iron|-.093 -.07 .735 .7 .75 .68 .765 .71 .75 .75|-|-|-
cross radiator valve-body O@brass|.9 .985 {octagon(.855, 0, .022)}|.9 .96 {octagon(.855, 0, .025)}|-|-
cross radiator valve-wheel C@brass|.985 .997 {octagon(.855, 0, .036)}|.96 .99 {octagon(.855, 0, .04)}|.9 .997 {octagon(.855, 0, .04)}|-
slab radiator valve-tail O@brass|.782 .84 {octagon(.937, 0, .016)}|.72 .84 {octagon(.9375, 0, .0175)}|-|-
slab radiator valve-stub D@pipe-steel|.72 .782 {octagon(.937, 0, .0135)}|-|-|-
cross radiator union-body O@brass|-.052 0 {octagon(.155, 0, .02)}|-.05 0 {octagon(.155, 0, .025)}|-.065 0 {octagon(.155, 0, .04)}|-
slab radiator union-tail O@brass|.087 .16 {octagon(-.036, 0, .016)}|.03 .155 {octagon(-.035, 0, .0175)}|-|-
slab radiator union-stub D@pipe-steel|.03 .087 {octagon(-.036, 0, .0135)}|-|-|-
cross sill sill-board L@softwood|0 1.2 0 .145 .015 .13 .03 .145 .03 .38 0 .38|0 1.2 0 .15 .02 .13 .04 .15 .04 .38 0 .38|0 1.2 0 .17 .02 .15 .05 .15 .05 .4 0 .4|0 1.2 0 .17 .04 .13 .075 .13 .075 .38 0 .38
facet strap strap-near M@polyester|-.096 -.089 .294 .063 .344 .063 .344 .989 .294 .989|-.102 -.09 .289 .063 .349 .063 .349 .989 .289 .989|-.11 -.09 .279 .057 .359 .057 .359 .995 .279 .995|-
slab strap-top-a strap-top-a M@polyester|-.001 .004 -.007 -.025 .09 -.025 .09 .025 -.007 .025|-.001 .007 -.012 -.03 .09 -.03 .09 .03 -.012 .03|-.001 .012 -.02 -.04 .09 -.04 .09 .04 -.02 .04|-
slab strap-top-b strap-top-b M@polyester|0 .005 0 -.025 .097 -.025 .097 .025 0 .025|0 .008 0 -.03 .102 -.03 .102 .03 0 .03|0 .013 0 -.04 .11 -.04 .11 .04 0 .04|-
slab strap-far strap-far M@polyester|-.001 .007 0 -.025 .925 -.025 .925 .025 0 .025|-.001 .012 0 -.03 .925 -.03 .925 .03 0 .03|-.001 .02 0 -.04 .93 -.04 .93 .04 0 .04|-
slab strap-bottom-b strap-bottom-b M@polyester|-.001 .005 -.007 -.025 .09 -.025 .09 .025 -.007 .025|-.001 .008 -.012 -.03 .09 -.03 .09 .03 -.012 .03|-.001 .012 -.02 -.04 .09 -.04 .09 .04 -.02 .04|-
slab strap-bottom-a strap-bottom-a M@polyester|-.005 .001 -.007 -.025 .09 -.025 .09 .025 -.007 .025|-.008 .001 -.012 -.03 .09 -.03 .09 .03 -.012 .03|-.012 .001 -.02 -.04 .09 -.04 .09 .04 -.02 .04|-
facet strap ratchet O@ratchet-steel|-.124 -.096 .289 .51 .349 .51 .349 .6 .337 .62 .301 .62 .289 .6|-.13 -.102 .284 .5 .354 .5 .354 .6 .339 .625 .299 .625 .284 .6|-|-
facet strap ratchet-lever C@ratchet-steel|-.132 -.124 .301 .545 .337 .545 .337 .612 .301 .612|-|-|-
facet strap strap-tail M@polyester|-.104 -.097 .299 .51 .324 .51 .362 .35 .337 .35|-|-|-
""")
s.finish(
    ["A reclaimed fifteen-section cast-iron column radiator stands strapped on a Euro pallet with the sill board of its niche: a rank of navy combs under scalloped crowns, the replaced section glowing cyan.",
     "Ein gebrauchter Gussheizkörper mit fünfzehn Gliedern steht verzurrt auf einer Europalette, daneben das Fensterbrett seiner Nische: eine Reihe marineblauer Kämme unter gezackten Kronen, das ersetzte Glied leuchtet zyanblau.",
     "The rhythm of narrow upright sections with open slits and three columns each, two dark hub strings running through, the body floating on four waisted feet, the small brass valve with a cyan handwheel high at one end and the union low at the other, one magenta strap round everything.",
     "Der Rhythmus schmaler stehender Glieder mit offenen Schlitzen und je drei Säulen, zwei dunkle Nabenstränge laufen durch, der Körper schwebt auf vier taillierten Füssen, das kleine Messingventil mit zyanblauem Handrad oben an einem Ende und die Verschraubung unten am anderen, ein magentafarbener Gurt um alles."],
    [["Each section as a comb (bottom header and three columns of 30 to 35 mm with slots of 40 mm, at the end section 40 mm with slots of 30 mm) under a crown chamfered 15 mm, sections 40 mm wide so that the slits are 20 mm; the replaced tenth section whole in cyan with a 5 mm chamfer; hubs, plugs and fittings as octagons; feet as waisted plates; three paint chips as holo diamonds 3 mm proud; strap 5 to 8 mm thick, its tail swung 40 mm aside; pallet as three combs with gussets, three cross boards and five deck boards.",
      "Jedes Glied als Kamm (unterer Kopf und drei Säulen von 30 bis 35 mm mit Schlitzen von 40 mm, am Endglied 40 mm mit Schlitzen von 30 mm) unter einer 15 mm gefasten Krone, Glieder 40 mm breit, damit die Fugen 20 mm messen; das ersetzte zehnte Glied ganz in Zyan mit 5 mm Fase; Naben, Stopfen und Armaturen als Achtecke; Füsse als taillierte Platten; drei Farbabplatzungen als Holo-Rauten 3 mm vorstehend; Gurt 5 bis 8 mm dick, sein Ende 40 mm zur Seite geschwungen; Palette als drei Kämme mit Zwickeln, drei Querbretter und fünf Deckbretter.",
      "Roundness of the columns, casting relief, three of the six paint chips, rust runs on the feet, bushes and nuts as parts of their own, nails.",
      "Rundung der Säulen, Gussrelief, drei der sechs Farbabplatzungen, Rostläufer an den Füssen, Reduzierstücke und Muttern als eigene Teile, Nägel."],
     ["Ten typified fins of 63 mm with slits of 30 mm, the seventh in cyan over the place of the replaced section; each pair of feet one arch; valve as body and wheel of 80 mm, each tail with its stub one octagon; strap 60 mm wide and 8 to 12 mm thick; pallet as three combs, three cross boards and three planks.",
      "Zehn typisierte Rippen von 63 mm mit Fugen von 30 mm, die siebte in Zyan an der Stelle des ersetzten Glieds; jedes Fusspaar ein Bogen; Ventil als Körper und Handrad von 80 mm, jeder Anschluss samt Stummel ein Achteck; Gurt 60 mm breit und 8 bis 12 mm dick; Palette als drei Kämme, drei Querbretter und drei Bohlen.",
      "Columns and headers, plugs, paint chips, ratchet lever, hanging strap tail, single deck boards.",
      "Säulen und Köpfe, Stopfen, Farbabplatzungen, Ratschenhebel, hängendes Gurtende, einzelne Deckbretter."],
     ["Body as seven touching bands that step the navy, each with a 40 mm scallop, the replaced one 90 mm of cyan; feet as two arches of 100 mm; valve one cyan octagon of 80 mm, union one in holo; strap 80 mm wide and 12 to 20 mm thick; pallet as three planks of 160 to 180 mm with two open gaps of 150 mm on three cross beams and three runners, the near runner and plank 8 to 10 mm fuller so that they alone outline the fork pockets; sill board 50 mm.",
      "Körper als sieben sich berührende Bänder in wechselndem Marineblau, jedes mit 40 mm Zacke, das ersetzte 90 mm Zyan; Füsse als zwei Bögen von 100 mm; Ventil ein zyanblaues Achteck von 80 mm, Verschraubung eines in Holo; Gurt 80 mm breit und 12 bis 20 mm dick; Palette als drei Bohlen von 160 bis 180 mm mit zwei offenen Fugen von 150 mm auf drei Querbalken und drei Kufen, die vordere Kufe und Bohle 8 bis 10 mm voller, damit sie allein die Gabeltaschen umreissen; Fensterbrett 50 mm.",
      "Slits, hub strings, tails and stubs, ratchet, two of the five deck boards.",
      "Fugen, Nabenstränge, Anschlüsse und Stummel, Ratsche, zwei der fünf Deckbretter."],
     ["One outline in three plates with the sloped notch between the feet, the replaced section widened to a full cyan band of 100 mm; pallet one slab with two fork pockets; sill board 75 mm with a chamfered nose.",
      "Ein Umriss aus drei Platten mit der geschrägten Kerbe zwischen den Füssen, das ersetzte Glied zu einem vollen Zyanband von 100 mm verbreitert; Palette eine Platte mit zwei Gabeltaschen; Fensterbrett 75 mm mit gefaster Nase.",
      "Strap, valve and union, scallops, everything inside the outline.",
      "Gurt, Ventil und Verschraubung, Zacken, alles innerhalb des Umrisses."]])
fine_lines(s, {100: 0.12, 200: 0.08, 500: 0.04}, {50: 0.13, 100: 0.11, 200: 0.09, 500: 0.08})
paint_order(s)
