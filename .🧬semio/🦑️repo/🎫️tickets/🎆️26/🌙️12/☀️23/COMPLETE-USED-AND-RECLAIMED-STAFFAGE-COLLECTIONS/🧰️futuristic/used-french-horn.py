"""📯 A double horn lies in its open flight case: two octagonal coil rings, four valve drums with cyan rotor nodes, the bell rim as the one big light.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-french-horn", "case-ply-tolex", "brass-lacquer", "🪑️objects")
s.cut("""
slab case bottom D|-.15 -.1375 .03 .028 .60 .028 .60 .458 .03 .458|-|-|-
cross case rail-mouth O@nickel-steel|-.002 .03 -.15 .036 -.14 .026 -.12 .026 -.12 .46 -.14 .46 -.15 .45|-|-|-
cross case rail-bell O@nickel-steel|.60 .632 -.15 .036 -.14 .026 -.12 .026 -.12 .46 -.14 .46 -.15 .45|-|-|-
facet case wall-near H|.028 .0405 .03 -.1375 .60 -.1375 .60 -.12 .63 -.12 .63 .05 .62 .06 .01 .06 0 .05 0 -.12 .03 -.12|-|-|-
facet case wall-far H|.4455 .458 .03 -.1375 .60 -.1375 .60 -.12 .63 -.12 .63 .05 .62 .06 .01 .06 0 .05 0 -.12 .03 -.12|-|-|-
cross case wall-mouth L|0 .0125 -.12 .0405 .05 .0405 .06 .0505 .06 .4355 .05 .4455 -.12 .4455|0 .025 -.125 .053 .06 .053 .06 .433 -.125 .433|0 .05 -.10 .078 .06 .078 .06 .408 -.10 .408|-
cross case wall-bell L|.6175 .63 -.12 .0405 .05 .0405 .06 .0505 .06 .4355 .05 .4455 -.12 .4455|.605 .63 -.125 .053 .06 .053 .06 .433 -.125 .433|.58 .63 -.10 .078 .06 .078 .06 .408 -.10 .408|-
cross case tray H|-|0 .63 -.15 .048 -.13 .028 .04 .028 .06 .048 .06 .053 -.125 .053 -.125 .433 .06 .433 .06 .438 .04 .458 -.13 .458 -.15 .438|0 .63 -.15 .028 .02 .028 .06 .068 .06 .078 -.10 .078 -.10 .408 .06 .408 .06 .418 .02 .458 -.15 .458|-
slab case bed V@foam-plush|-.1375 .059 .0125 .0405 .385 .0405 .385 .083 .103 .083 .093 .093 .093 .338 .103 .348 .325 .348 .325 .4455 .0125 .4455|-.125 .059 .025 .053 .385 .053 .385 .09 .11 .09 .09 .11 .09 .33 .11 .35 .325 .35 .325 .433 .025 .433|-.10 .059 .05 .078 .14 .078 .14 .30 .18 .34 .33 .34 .33 .408 .05 .408|-
slab case partition O@foam-plush|-.128 .059 .385 .083 .385 .1285 .6175 .1285 .6175 .116 .3975 .116 .3975 .083|-|-|-
slab case cloth V@microfibre|-.01 .002 .56 .04 .608 .04 .618 .05 .618 .112 .56 .112|-|-|-
facet case latch-1 C@nickel-steel|.018 .028 .093 .026 .137 .026 .137 .062 .127 .072 .103 .072 .093 .062|.008 .028 .09 .02 .14 .02 .14 .054 .12 .074 .11 .074 .09 .054|-|-
facet case latch-2 C@nickel-steel|.018 .028 .493 .026 .537 .026 .537 .062 .527 .072 .503 .072 .493 .062|.008 .028 .49 .02 .54 .02 .54 .054 .52 .074 .51 .074 .49 .054|-|-
facet case handle D@handle-pvc|-.011 .028 .24 -.012 .39 -.012 .39 .004 .382 .012 .248 .012 .24 .004|-.011 .028 .24 -.013 .39 -.013 .39 0 .377 .013 .253 .013 .24 0|-.011 .028 .235 -.025 .395 -.025 .395 .025 .235 .025|-.011 .028 .2525 -.0375 .3775 -.0375 .3775 .0375 .2525 .0375
facet case scuffed-edge O@tolex-torn|.026 .028 .055 -.15 .495 -.15 .495 -.138 .055 -.138|.008 .028 .05 -.15 .50 -.15 .50 -.13 .05 -.13|-.011 .028 0 -.15 .63 -.15 .63 -.12 0 -.12|-
facet case tolex-tear O@tolex-torn|.026 .028 .53 -.115 .555 -.12 .60 -.105 .59 -.08 .565 -.07 .54 -.085|-|-|-
slab case scuff-band O@tolex-torn|-|-|-|-.15 -.075 0 .078 .05 .028 .58 .028 .63 .078 .63 .408 .58 .458 .05 .458 0 .408
slab case trunk H|-|-|-|-.075 .06 0 .078 .05 .028 .58 .028 .63 .078 .63 .408 .58 .458 .05 .458 0 .408
slab lid lid-top H|.1375 .15 0 -.42 .01 -.43 .62 -.43 .63 -.42 .63 -.01 .62 0 .01 0 0 -.01|-|-|-
facet lid lid-rim-free L|-.43 -.4175 0 .01 .01 0 .62 0 .63 .01 .63 .1375 0 .1375|-|-|-
facet lid lid-rim-hinge L|-.0125 0 0 .01 .01 0 .62 0 .63 .01 .63 .1375 0 .1375|-|-|-
cross lid lid-end-mouth L|0 .0125 0 -.4175 .1375 -.4175 .1375 -.0125 0 -.0125|0 .025 0 -.405 .125 -.405 .125 -.025 0 -.025|-|-
cross lid lid-end-bell L|.6175 .63 0 -.4175 .1375 -.4175 .1375 -.0125 0 -.0125|.605 .63 0 -.405 .125 -.405 .125 -.025 0 -.025|-|-
cross lid lid-shell H|-|0 .63 0 -.43 .13 -.43 .15 -.41 .15 -.02 .13 0 0 0 0 -.025 .125 -.025 .125 -.405 0 -.405|0 .63 0 -.43 .11 -.43 .15 -.39 .15 -.04 .11 0 0 0 0 -.05 .10 -.05 .10 -.38 0 -.38|-
slab lid lid-foam V@foam-plush|.1175 .1375 .0125 -.4175 .6175 -.4175 .6175 -.0125 .0125 -.0125|.10 .125 .025 -.405 .605 -.405 .605 -.025 .025 -.025|.06 .10 0 -.38 .63 -.38 .63 -.05 0 -.05|-
cross lid lid-rail-mouth O@nickel-steel|-.002 .03 .12 -.432 .142 -.432 .152 -.422 .152 -.008 .142 .002 .12 .002|-|-|-
cross lid lid-rail-bell O@nickel-steel|.60 .632 .12 -.432 .142 -.432 .152 -.422 .152 -.008 .142 .002 .12 .002|-|-|-
slab lid sticker C@tolex-torn|.15 .151 .165 -.325 .245 -.325 .255 -.315 .255 -.265 .165 -.265|.15 .158 .16 -.33 .24 -.33 .26 -.31 .26 -.26 .16 -.26|-|-
slab lid lid-scuff O@tolex-torn|.15 .151 .405 -.15 .44 -.175 .54 -.175 .565 -.13 .55 -.075 .45 -.065|-|-|-
slab lid lid-block D|-|-|-|0 .15 0 -.38 .05 -.43 .58 -.43 .63 -.38 .63 -.05 .58 0 .05 0 0 -.05
turn oil-bottle bottle O@pe-bottle|1 0 .015 .062 .015|1 0 .015 .088 .015|-|-
turn oil-bottle bottle-cap C@pe-bottle|1 .062 .0075 .088 .0075|-|-|-
turn mouthpiece mouthpiece O@silver-plate|1 0 .0045 .04 .0065 .065 .0125|1 0 .0125 .065 .0125|1 0 .02 .065 .02|-
slab horn leadpipe O|-.006 .006 -.202 -.1685 -.19 -.1717 -.134 .0359 -.146 .0391|-.0125 .0125 -.208 -.1668 -.184 -.1734 -.128 .0342 -.152 .0408|-.0125 .0125 -.2153 -.1648 -.1767 -.1752 -.1237 .0228 -.1623 .0332|-
slab horn leadpipe-wear C@brass-worn|-.0075 .0075 -.1862 -.105 -.1718 -.109 -.1458 -.013 -.1602 -.009|-.015 .015 -.1935 -.1031 -.1645 -.1109 -.1385 -.0149 -.1675 -.0071|-|-
slab horn coil-outer-lever O|-.006 .006 0 .151 -.0625 .151 -.151 .0625 -.151 -.0625 -.0625 -.151 0 -.151 0 -.1385 -.0574 -.1385 -.1385 -.0574 -.1385 .0574 -.0574 .1385 0 .1385|-.0125 .0125 0 .151 -.0625 .151 -.151 .0625 -.151 -.0625 -.0625 -.151 0 -.151 0 -.126 -.0522 -.126 -.126 -.0522 -.126 .0522 -.0522 .126 0 .126|-.0155 .0095 0 .151 -.0625 .151 -.151 .0625 -.151 -.0625 -.0625 -.151 0 -.151 0 -.111 -.046 -.111 -.111 -.046 -.111 .046 -.046 .111 0 .111|-
slab horn coil-outer-bell O|-.006 .006 0 .151 .0625 .151 .151 .0625 .151 -.0625 .0625 -.151 0 -.151 0 -.1385 .0574 -.1385 .1385 -.0574 .1385 .0574 .0574 .1385 0 .1385|-.0125 .0125 0 .151 .0625 .151 .151 .0625 .151 -.0625 .0625 -.151 0 -.151 0 -.126 .0522 -.126 .126 -.0522 .126 .0522 .0522 .126 0 .126|-.0155 .0095 0 .151 .0625 .151 .151 .0625 .151 -.0625 .0625 -.151 0 -.151 0 -.111 .046 -.111 .111 -.046 .111 .046 .046 .111 0 .111|-
slab horn coil-inner-lever O|-.017 -.0045 0 .126 -.0522 .126 -.126 .0522 -.126 -.0522 -.0522 -.126 0 -.126 0 -.1135 -.047 -.1135 -.1135 -.047 -.1135 .047 -.047 .1135 0 .1135|-|-|-
slab horn coil-inner-bell O|-.017 -.0045 0 .126 .0522 .126 .126 .0522 .126 -.0522 .0522 -.126 0 -.126 0 -.1135 .047 -.1135 .1135 -.047 .1135 .047 .047 .1135 0 .1135|-|-|-
slab horn coil-disc O|-|-|-|-.019 .019 .151 -.0625 .151 .0625 .0625 .151 -.0625 .151 -.151 .0625 -.151 -.0625 -.0625 -.151 .0625 -.151
turn valve-thumb casing-thumb L@nickel-silver|1 -.033 .019 .029 .019|1 -.033 .0205 .033 .0205|-|-
turn valve-1 casing-1 L@nickel-silver|1 -.033 .019 .029 .019|1 -.033 .0205 .033 .0205|-|-
turn valve-2 casing-2 L@nickel-silver|1 -.033 .019 .029 .019|1 -.033 .0205 .033 .0205|-|-
turn valve-3 casing-3 L@nickel-silver|1 -.033 .019 .029 .019|1 -.033 .0205 .033 .0205|-|-
slab horn valve-block H@nickel-silver|-|-|-.03 .03 -.056 -.077 -.046 -.087 -.024 -.087 -.014 -.077 -.014 .071 -.024 .081 -.046 .081 -.056 .071|-.0375 .0375 -.09 -.05 -.05 -.09 .02 -.09 .06 -.05 .06 .05 .02 .09 -.05 .09 -.09 .05
cross rotor-thumb stop-thumb C@nickel-silver|0 .008 .019 -.004 .019 .004 .006 .0075 -.003 .0075 -.0075 .003 -.0075 -.003 -.003 -.0075 .006 -.0075|-|-|-
cross rotor-1 stop-1 C@nickel-silver|0 .008 .019 -.004 .019 .004 .006 .0075 -.003 .0075 -.0075 .003 -.0075 -.003 -.003 -.0075 .006 -.0075|-|-|-
cross rotor-2 stop-2 C@nickel-silver|0 .008 .019 -.004 .019 .004 .006 .0075 -.003 .0075 -.0075 .003 -.0075 -.003 -.003 -.0075 .006 -.0075|-|-|-
cross rotor-3 stop-3 C@nickel-silver|0 .008 .019 -.004 .019 .004 .006 .0075 -.003 .0075 -.0075 .003 -.0075 -.003 -.003 -.0075 .006 -.0075|-|-|-
slab lever-thumb lever-thumb H@nickel-silver|-.008 .002 -.07 -.004 -.066 -.008 -.022 -.008 -.008 -.005 .046 0 .046 .01 -.008 .005 -.022 .008 -.066 .008 -.07 .004|-.009 .004 -.07 -.009 -.02 -.009 -.008 -.006 .046 -.001 .046 .011 -.008 .006 -.02 .009 -.07 .009|-|-
slab lever-1 lever-1 H@nickel-silver|-.008 .002 -.07 -.004 -.066 -.008 -.022 -.008 -.008 -.005 .046 .0105 .046 .0205 -.008 .005 -.022 .008 -.066 .008 -.07 .004|-.009 .004 -.07 -.009 -.02 -.009 -.008 -.006 .046 .01 .046 .022 -.008 .006 -.02 .009 -.07 .009|-|-
slab lever-2 lever-2 H@nickel-silver|-.008 .002 -.07 -.004 -.066 -.008 -.022 -.008 -.008 -.005 .046 .0285 .046 .0385 -.008 .005 -.022 .008 -.066 .008 -.07 .004|-.009 .004 -.07 -.009 -.02 -.009 -.008 -.006 .046 .028 .046 .04 -.008 .006 -.02 .009 -.07 .009|-|-
slab lever-3 lever-3 H@nickel-silver|-.008 .002 -.07 -.004 -.066 -.008 -.022 -.008 -.008 -.005 .046 .0465 .046 .0565 -.008 .005 -.022 .008 -.066 .008 -.07 .004|-.009 .004 -.07 -.009 -.02 -.009 -.008 -.006 .046 .046 .046 .058 -.008 .006 -.02 .009 -.07 .009|-|-
slab horn lever-plate D@nickel-silver|-|-|.013 .038 -.168 -.062 -.148 -.082 -.05 -.082 -.05 .016 -.148 .016 -.168 -.004|-
facet horn lever-rod C@nickel-silver|-.092 .092 -.102 .026 -.094 .026 -.094 .034 -.102 .034|-|-|-
slab slide-f1 crook-f1 O|-.006 .006 -.075 -.015 .0045 -.015 .0145 -.005 .0145 .005 .0045 .015 -.075 .015 -.075 .005 -.003 .005 -.003 -.005 -.075 -.005|-.007 .007 -.075 -.015 .0055 -.015 .013 -.0075 .013 .0075 .0055 .015 -.075 .015|-|-
slab slide-f2 crook-f2 O|-.006 .006 -.04 -.015 .0045 -.015 .0145 -.005 .0145 .005 .0045 .015 -.04 .015 -.04 .005 -.003 .005 -.003 -.005 -.04 -.005|-.007 .007 -.04 -.015 .0055 -.015 .013 -.0075 .013 .0075 .0055 .015 -.04 .015|-|-
slab slide-f3 crook-f3 O|-.006 .006 -.105 -.015 .0045 -.015 .0145 -.005 .0145 .005 .0045 .015 -.105 .015 -.105 .005 -.003 .005 -.003 -.005 -.105 -.005|-.007 .007 -.105 -.015 .0055 -.015 .013 -.0075 .013 .0075 .0055 .015 -.105 .015|-|-
slab slide-b1 crook-b1 L|-.006 .006 -.045 -.015 .0045 -.015 .0145 -.005 .0145 .005 .0045 .015 -.045 .015 -.045 .005 -.003 .005 -.003 -.005 -.045 -.005|-.007 .007 -.045 -.015 .0055 -.015 .013 -.0075 .013 .0075 .0055 .015 -.045 .015|-|-
slab slide-b2 crook-b2 L|-.006 .006 -.024 -.015 .0045 -.015 .0145 -.005 .0145 .005 .0045 .015 -.024 .015 -.024 .005 -.003 .005 -.003 -.005 -.024 -.005|-.007 .007 -.024 -.015 .0055 -.015 .013 -.0075 .013 .0075 .0055 .015 -.024 .015|-|-
slab slide-b3 crook-b3 L|-.006 .006 -.062 -.015 .0045 -.015 .0145 -.005 .0145 .005 .0045 .015 -.062 .015 -.062 .005 -.003 .005 -.003 -.005 -.062 -.005|-.007 .007 -.062 -.015 .0055 -.015 .013 -.0075 .013 .0075 .0055 .015 -.062 .015|-|-
slab main-slide main-crook O|-.006 .006 -.06 -.017 .007 -.017 .017 -.007 .017 .007 .007 .017 -.06 .017 -.06 .007 -.003 .007 -.003 -.007 -.06 -.007|-.007 .007 -.078 -.017 .0085 -.017 .017 -.0085 .017 .0085 .0085 .017 -.078 .017|-.0125 .0125 -.078 -.025 .0055 -.025 .018 -.0125 .018 .0125 .0055 .025 -.078 .025|-
slab horn slide-deck O|-|-|-.02 .02 -.014 -.036 .066 -.036 .066 .006 .031 .006 .031 .048 .096 .048 .096 .072 -.014 .072|-
slab bell bell-tail O|-.011 .011 -.073 -.182 -.124 -.134 -.125 -.055 -.06 .013 .118 .019 .118 -.019 -.05 -.013 -.104 -.065 -.106 -.126 -.063 -.172|-.0125 .0125 -.08 -.181 -.1275 -.135 -.1275 -.055 -.0606 .0135 .118 .019 .118 -.019 -.0494 -.0135 -.1025 -.065 -.1025 -.125 -.062 -.163|-.02 .02 -.135 -.143 -.095 -.143 -.095 -.045 -.07 -.02 .118 -.02 .118 .02 -.085 .02 -.135 -.03|-
turn bell bell-stem O|1 .118 .019 .24 .034 .33 .076|1 .118 .019 .24 .034 .33 .076|1 .118 .02 .33 .076|1 -.02 .0375 .31 .075
turn bell bell-wear M@brass-worn|1 .33 .078 .35 .099|1 .33 .078 .35 .099|1 .33 .08 .36 .115|-
turn bell bell-mouth D|1 .3876 .135 .3886 .135|1 .3876 .13 .3896 .13|-|-
turn bell bell-flare C|1 .35 .097 .3876 .156|1 .35 .097 .3876 .156|1 .36 .112 .3876 .156|1 .31 .075 .3876 .156
""")
s.finish(
    ["A double horn lies in its open flight case: two octagonal coil rings around four valve drums, the bell flare standing in its well as the one big cyan light.",
     "Ein Doppelhorn liegt im offenen Koffer: zwei achteckige Rohrringe um vier Ventiltrommeln, der Schalltrichter steht in seiner Mulde als das eine grosse zyanblaue Licht.",
     "The flat coil of 0.30 m with the fan of four levers over its edge, the two decks of slide crooks pointing to the bell, and the faceted bell rising above the case rim under the lid held at 105°.",
     "Der flache Ring von 0,30 m mit dem Fächer der vier Hebel über seinem Rand, die zwei Ebenen der Zugbögen zum Schallstück hin und der facettierte Trichter, der unter dem bei 105° gehaltenen Deckel über den Kofferrand ragt."],
    [["Case as plates on two skid rails, lid as top, four rims and foam; coil as two octagonal rings with an open seam, slides as slotted U plates in two decks, rotors as cyan arrow nodes, lever shaft as cyan line; bare brass on the leadpipe in cyan, the bare band on the bell as the one magenta ring, torn tolex, scuffed edge and lid scuff as holo plates, inventory sticker as cyan label.",
      "Koffer als Platten auf zwei Kufenleisten, Deckel als Boden, vier Zargen und Schaum; Windung als zwei Achteckringe mit offener Fuge, Züge als geschlitzte U-Platten in zwei Ebenen, Wechsel als zyanblaue Pfeilknoten, Hebelachse als Zyanlinie; blankes Messing am Mundrohr zyan, das blanke Band am Schallstück als der eine Magentaring, gerissenes Tolex, gescheuerte Kante und Deckelschramme als Holo-Platten, Inventarkleber als Zyan-Etikett.",
      "Hinges, eight corner caps (drawn as four end rails), valve caps and ports, stubs, braces, finger hook, hairpin and outlet tube, compartment floor.",
      "Scharniere, acht Eckkappen (als vier Endleisten gezeichnet), Ventildeckel und Stutzen, Zugscheiden, Stützen, Fingerhaken, Haarnadel und Auslaufrohr, Fachboden."],
     ["Tray and lid each one U shell with two end plates; one coil ring of 25 mm; slides as solid tongues, levers and drums widened to 18 and 41 mm; latches 50 mm, sticker and scuffed edge 20 mm proud; bottle one prism.",
      "Wanne und Deckel je eine U-Schale mit zwei Stirnplatten; ein Rohrring von 25 mm; Züge als volle Zungen, Hebel und Trommeln auf 18 und 41 mm verbreitert; Schlösser 50 mm, Kleber und Scheuerkante 20 mm vorstehend; Flasche ein Prisma.",
      "Inner coil ring, rotors and lever shaft, skid rails, partition, cloth, torn tolex, lid scuff, bottle cap.",
      "Innerer Rohrring, Wechsel und Hebelachse, Kufenleisten, Trennwand, Tuch, Tolexriss, Deckelschramme, Flaschendeckel."],
     ["Tray and lid as U shells of 50 mm; the horn as coil ring of 40 mm, valve block, lever plate and a stepped slide deck; tail as one hook of 40 mm; scuffed edge as a plinth band of 30 mm; bell in stem, magenta band of 30 mm and cyan flare.",
      "Wanne und Deckel als U-Schalen von 50 mm; das Horn als Rohrring von 40 mm, Ventilblock, Hebelplatte und gestuftes Zugdeck; Stimmbogen als ein Haken von 40 mm; Scheuerkante als Sockelband von 30 mm; Schallstück aus Schaft, Magentaband von 30 mm und zyanblauem Trichter.",
      "Latches, sticker, bare leadpipe band, oil bottle, lid end plates, single valves, levers and slides.",
      "Schlösser, Kleber, blankes Mundrohrband, Ölflasche, Deckelstirnplatten, einzelne Ventile, Hebel und Züge."],
     ["Case as one trunk over the scuffed edge widened to a 75 mm holo band, lid one block, handle a 125 mm lug; the horn as an octagonal disc with the valve mass as hub; bell stem widened to 75 mm, the flare a cyan band of 78 mm.",
      "Koffer als ein Rumpf über der zum 75-mm-Holoband verbreiterten Scheuerkante, Deckel ein Block, Griff eine Nase von 125 mm; das Horn als Achteckscheibe mit der Ventilmasse als Nabe; Trichterschaft auf 75 mm verbreitert, der Trichter ein Zyanband von 78 mm.",
      "Leadpipe, mouthpiece, bed, lid hollow, the coil opening, bare bell band.",
      "Mundrohr, Mundstück, Bett, Deckelhöhlung, die Ringöffnung, blankes Trichterband."]])
fine_lines(s, {100: 0.12, 200: 0.08, 500: 0.04}, {500: 0.08})
paint_order(s)
