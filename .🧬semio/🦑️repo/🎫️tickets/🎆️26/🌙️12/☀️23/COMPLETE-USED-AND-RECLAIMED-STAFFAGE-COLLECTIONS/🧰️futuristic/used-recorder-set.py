"""🪈 A recorder consort on its peg rack: four octagonal pipes rising like organ pipes, a cyan window on every head, dark worn beaks and the brass crook of the bass bending back.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-recorder-set", "pear-lacquer", "brass-tarnished", "🪑️objects")
s.cut("""
crystal rack board D@beech-oiled|-.31 .31 0 .027 -.1 .1 .006 .16|-.31 .31 0 .027 -.1 .1 .009 .16|-|-
sail rack plinth D@beech-oiled|-|-|-.1 .1 -.31 0 .31 0 .31 .02 .298 .032 -.298 .032 -.31 .02|-.1 .1 -.31 0 .31 0 .31 .025 .29 .045 -.29 .045 -.31 .025
sail rack board-label C@paper-label|-.09 -.055 -.04 .027 .04 .027 .04 .029 -.04 .029|-|-|-
sail rack board-scuff O@beech-oiled|-.102 -.098 -.306 .006 -.16 .006 -.16 .021 -.306 .021|-|-|-
sail rack peg-rail L@beech-oiled|-|-|-.02 .02 -.25 .027 .25 .027 .24 .05 -.24 .05|-
turn peg-soprano peg-soprano L@beech-oiled|1 0 .0145 .007 .006 .058 .006|1 0 .016 .009 .0065 .058 .0065|-|-
turn peg-alto peg-alto L@beech-oiled|1 0 .021 .008 .0065 .078 .0065|1 0 .022 .01 .0065 .078 .0065|-|-
turn peg-tenor peg-tenor L@beech-oiled|1 0 .0265 .009 .008 .108 .0065|1 0 .027 .011 .008 .108 .0065|-|-
turn peg-bass peg-bass L@beech-oiled|1 0 .037 .011 .011 .148 .008|1 0 .037 .013 .011 .148 .008|-|-
turn soprano soprano-foot H|1 0 .0165 .024 .012 .043 .0155 .055 .0155|-|-|-
turn soprano soprano-middle L|1 .055 .012 .205 .013|-|-|-
turn soprano soprano-pipe L|-|1 0 .0175 .028 .0135 .205 .0135|1 0 .028 .04 .025 .29 .025 .325 .018|1 0 .04 .325 .04
turn soprano soprano-head H|1 .205 .0165 .219 .0165 .229 .014 .29 .014|1 .205 .0175 .23 .015 .29 .015|-|-
slab soprano soprano-beak D@pear-worn|-.011 .011 .29 -.014 .325 -.014 .325 -.003 .29 .014|-.0125 .0125 .29 -.015 .325 -.015 .325 -.0025 .29 .015|-|-
facet soprano soprano-window C@pear-worn|-.018 -.011 .262 -.0075 .277 -.0075 .277 .0075 .262 .0075|-.019 -.012 .26 -.0125 .28 -.0125 .28 .0125 .26 .0125|-|-
turn soprano soprano-light C@pear-worn|-|-|1 .255 .03 .285 .03|1 .225 .045 .3 .045
facet soprano soprano-label O@paper-label|-.0175 -.012 .24 -.006 .255 -.006 .255 .006 .24 .006|-|-|-
facet soprano soprano-holes D@pear-worn|-.0145 -.008 .07 -.004 .192 -.004 .192 .004 .07 .004|-|-|-
turn alto alto-foot H|1 0 .023 .032 .0165 .06 .021 .08 .021|-|-|-
turn alto alto-middle L|1 .08 .0155 .3 .017|-|-|-
turn alto alto-pipe L|-|1 0 .024 .036 .017 .3 .0175|1 0 .03 .05 .025 .428 .025 .475 .018|1 0 .04 .475 .04
turn alto alto-head H|1 .3 .0225 .32 .0225 .334 .019 .428 .019|1 .3 .0235 .336 .0195 .428 .0195|-|-
slab alto alto-beak D@pear-worn|-.015 .015 .428 -.019 .475 -.019 .475 -.004 .428 .019|-.016 .016 .428 -.0195 .475 -.0195 .475 -.004 .428 .0195|-|-
facet alto alto-window C@pear-worn|-.024 -.015 .397 -.0095 .412 -.0095 .412 .0095 .397 .0095|-.025 -.0155 .393 -.0125 .415 -.0125 .415 .0125 .393 .0125|-|-
turn alto alto-light C@pear-worn|-|-|1 .39 .03 .42 .03|1 .34 .045 .415 .045
facet alto alto-label O@paper-label|-.0235 -.016 .345 -.009 .375 -.009 .375 .009 .345 .009|-|-|-
facet alto alto-holes D@pear-worn|-.0185 -.011 .1 -.005 .28 -.005 .28 .005 .1 .005|-|-|-
turn tenor tenor-foot D@maple-stained|1 0 .0285 .042 .0205 .084 .026 .115 .026|-|-|-
turn tenor tenor-middle H@maple-stained|1 .115 .0195 .415 .0215|-|-|-
turn tenor tenor-pipe H@maple-stained|-|1 0 .029 .045 .022 .415 .0225|1 0 .034 .06 .026 .585 .027 .645 .019|1 0 .042 .645 .042
turn tenor tenor-head L@maple-stained|1 .415 .028 .44 .028 .456 .0235 .585 .0235|1 .415 .029 .458 .024 .585 .024|-|-
slab tenor tenor-beak D@maple-worn|-.019 .019 .585 -.0235 .645 -.0235 .645 -.005 .585 .0235|-.02 .02 .585 -.024 .645 -.024 .645 -.005 .585 .024|-|-
facet tenor tenor-window C@maple-worn|-.0295 -.019 .546 -.011 .562 -.011 .562 .011 .546 .011|-.0305 -.019 .544 -.013 .566 -.013 .566 .013 .544 .013|-|-
turn tenor tenor-light C@maple-worn|-|-|1 .54 .032 .57 .032|1 .49 .047 .565 .047
facet tenor tenor-label O@paper-label|-.029 -.02 .47 -.012 .515 -.012 .515 .012 .47 .012|-|-|-
facet tenor tenor-holes D@maple-worn|-.023 -.015 .14 -.006 .38 -.006 .38 .006 .14 .006|-|-|-
slab tenor-key tenor-key C@brass-tarnished|-.0095 .003 .004 -.004 .004 .004 -.024 .004 -.03 .0105 -.042 .0105 -.048 .005 -.048 -.005 -.042 -.0105 -.03 -.0105 -.024 -.004|-.008 .004 .006 -.00625 .006 .00625 -.022 .00625 -.03 .0125 -.044 .0125 -.05 .006 -.05 -.006 -.044 -.0125 -.03 -.0125 -.022 -.00625|-|-
turn bass bass-foot D@maple-stained|1 0 .039 .068 .0275 .138 .034 .19 .034|-|-|-
turn bass bass-middle H@maple-stained|1 .19 .026 .6 .0285|-|-|-
turn bass bass-pipe H@maple-stained|-|1 0 .039 .07 .029 .6 .03|1 0 .04 .08 .03 .6 .03 .64 .037 .93 .033|1 0 .045 .93 .045
turn bass bass-head L@maple-stained|1 .6 .036 .637 .036 .658 .031 .85 .031|1 .6 .037 .66 .0315 .85 .0315 .87 .036 .93 .024|-|-
turn bass bass-cap D@maple-stained|1 .85 .0355 .91 .0355 .93 .02|-|-|-
facet bass bass-window C@maple-worn|-.0375 -.026 .79 -.013 .81 -.013 .81 .013 .79 .013|-.0385 -.026 .785 -.015 .815 -.015 .815 .015 .785 .015|-|-
turn bass bass-light C@maple-worn|-|-|1 .78 .042 .81 .042|1 .72 .05 .795 .05
facet bass bass-label O@paper-label|-.037 -.027 .69 -.016 .745 -.016 .745 .016 .69 .016|-|-|-
facet bass bass-holes D@maple-worn|-.03 -.021 .2 -.007 .555 -.007 .555 .007 .2 .007|-|-|-
facet bass bass-strap-eye M@brass-tarnished|.026 .036 .494 -.006 .506 -.006 .506 .006 .494 .006|-|-|-
slab bass-key bass-key C@brass-tarnished|-.0105 .003 .005 -.005 .005 .005 -.046 .005 -.054 .0145 -.072 .0145 -.08 .007 -.08 -.007 -.072 -.0145 -.054 -.0145 -.046 -.005|-.009 .004 .006 -.007 .006 .007 -.044 .007 -.054 .0165 -.074 .0165 -.082 .008 -.082 -.008 -.074 -.0165 -.054 -.0165 -.044 -.007|-|-
slab bass-bocal bass-bocal O@brass-tarnished|-.006 .006 -.012 -.004 .024 -.004 .046 .01 .054 .038 .046 .068 .026 .091 .018 .083 .035 .062 .041 .038 .036 .017 .019 .008 -.012 .008|-.0125 .0125 -.012 -.006 .024 -.006 .046 .01 .054 .038 .046 .068 .026 .091 .012 .076 .027 .058 .031 .038 .026 .022 .012 .016 -.012 .016|-.02 .02 -.02 -.015 .03 -.015 .054 .02 .054 .065 .03 .095 0 .07 .012 .05 .005 .035 -.02 .035|-.0375 .0375 -.03 -.0375 .025 -.0375 .054 0 .054 .06 .02 .095 -.02 .06 -.03 .0375
""")
s.finish(
    ["A recorder consort stands on its peg rack: four octagonal pipes rising like organ pipes from soprano to bass, a cyan window on every head and the holo crook of the bass bending back.",
     "Ein Blockflötenquartett steht auf seinem Zapfenständer: vier achteckige Pfeifen, die wie Orgelpfeifen vom Sopran zum Bass ansteigen, ein zyanblaues Labium an jedem Kopf und der Holo-Bogen des Basses nach hinten gebogen.",
     "A low deep-navy board of 0.62 m carries four pipes 0.15 m apart with heights of 0.33, 0.48, 0.65 and 0.93 m; each pipe flares at the foot and bulges where the head joint begins, the two pear recorders lighter than the two maple ones.",
     "Ein niedriges, tiefmarineblaues Brett von 0,62 m trägt vier Pfeifen im Abstand von 0,15 m mit Höhen von 0,33, 0,48, 0,65 und 0,93 m; jede Pfeife weitet sich am Fuss und wölbt sich am Ansatz des Kopfstücks, die zwei Birnbaumflöten heller als die zwei aus Ahorn."],
    [["Every joint an octagonal turning in its own navy step (foot, middle, head; the bass with a dark domed cap), the worn beak as a dark wedge cut away on the lip side, window and labium as one cyan plate, the seven finger holes as one dark groove, inventory stickers as holo labels, the two keys as cyan paddles on their hinges, the crook as a flat holo hook, the strap eye as the one magenta mark; board with a cyan label and a holo scuff on the front edge.",
      "Jedes Teilstück eine achteckige Drehform in eigener Marinestufe (Fuss, Mittelstück, Kopf; der Bass mit dunkler, gewölbter Kappe), der abgegriffene Schnabel als dunkler, zur Lippe hin abgeschnittener Keil, Aufschnitt und Labium als eine zyanblaue Platte, die sieben Grifflöcher als eine dunkle Nut, Inventaraufkleber als Holo-Etiketten, die zwei Klappen als zyanblaue Paddel an ihren Achsen, der Bogen als flacher Holo-Haken, die Gurtöse als einzige Magentamarke; Brett mit zyanblauem Etikett und Holo-Schürfstelle an der Vorderkante.",
      "Single finger holes and thumb holes, key saddles and touch plates, the bore, the chamfer of the board.",
      "Einzelne Grifflöcher und Daumenlöcher, Klappenböckchen und Drücker, die Bohrung, die Fase des Bretts."],
     ["Foot and middle joint fused into one pipe per recorder with the flare kept, tenor and bass keeping the socket ring that carries the key; heads at least 30 mm wide, windows as full-width cyan bands of 20 to 30 mm, keys and crook widened to 12.5 and 25 mm, pegs to 13 mm.",
      "Fuss und Mittelstück je Flöte zu einer Pfeife mit erhaltener Weitung verschmolzen, Tenor und Bass behalten den Zapfenring, der die Klappe trägt; Köpfe mindestens 30 mm breit, Labien als zyanblaue Bänder über die ganze Breite von 20 bis 30 mm, Klappen und Bogen auf 12,5 und 25 mm, Zapfen auf 13 mm verbreitert.",
      "Finger-hole grooves, all stickers, board scuff, strap eye, the cap of the bass as a part of its own.",
      "Grifflochnuten, alle Aufkleber, Schürfstelle am Brett, Gurtöse, die Kappe des Basses als eigenes Teil."],
     ["One octagonal pipe per recorder of at least 50 mm with flared foot and tapered beak end, the window as a cyan collar of 30 mm round the head, the board as one chamfered plinth with a single pale rail for the four pegs, the crook as a 40 mm hook.",
      "Eine achteckige Pfeife je Flöte von mindestens 50 mm mit geweitetem Fuss und verjüngtem Schnabelende, das Labium als zyanblauer Kragen von 30 mm um den Kopf, das Brett als ein gefaster Sockel mit einer hellen Leiste für die vier Zapfen, der Bogen als Haken von 40 mm.",
      "Head bulges, beaks as parts of their own, keys, single pegs.",
      "Kopfwulste, Schnäbel als eigene Teile, Klappen, einzelne Zapfen.",],
     ["Four pipes of 80 to 90 mm on a 45 mm plinth, each with a cyan collar of 75 mm where the window sits, and the crook of the bass as one holo plate; the rising row stays the sign.",
      "Vier Pfeifen von 80 bis 90 mm auf einem Sockel von 45 mm, jede mit einem zyanblauen Kragen von 75 mm an der Stelle des Labiums, und der Bogen des Basses als eine Holo-Platte; die ansteigende Reihe bleibt das Zeichen.",
      "Foot flares, beak tapers, peg rail, everything smaller than a pipe.",
      "Fussweitungen, Schnabelverjüngungen, Zapfenleiste, alles, was kleiner ist als eine Pfeife."]])
fine_lines(s, {50: 0.07, 100: 0.05, 200: 0.04, 500: 0.03}, {50: 0.13, 100: 0.11, 200: 0.09, 500: 0.08})
paint_order(s)
