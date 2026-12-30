"""🪕 A trapezoid hammered dulcimer lies tilted on its scissor stand: the string courses are cyan tents over two pale oblique bridges, the webbing straps the magenta motif, two hammers across the strings.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-hammered-dulcimer", "maple-lacquered", "string-steel", "🪑️objects")
s.cut("""
cross frame-a leg-a-r D@beech-oiled|.259 .281 -.6651 -.02 -.06 -.028 .06 -.028 .318 -.02 .328 -.01 .328 .02 .06 .02 -.06 .02 -.6858 .02|-|-|-
cross frame-a leg-a-l D@beech-oiled|-.281 -.259 -.6651 -.02 -.06 -.028 .06 -.028 .318 -.02 .328 -.01 .328 .02 .06 .02 -.06 .02 -.6858 .02|-|-|-
facet frame-a rest-a L@beech-oiled|-.016 .016 -.259 .2775 .259 .2775 .259 .3095 -.259 .3095|-|-|-
facet frame-a stretcher-a H@beech-oiled|-.012 .012 -.259 -.4325 .259 -.4325 .259 -.4075 -.259 -.4075|-.0125 .0125 -.251 -.435 .251 -.435 .251 -.405 -.251 -.405|-|-
facet frame-a portal-a D@beech-oiled|-|-.02 .02 -.281 -.665 -.251 -.665 -.251 .27 .251 .27 .251 -.665 .281 -.665 .281 .318 .271 .328 -.271 .328 -.281 .318|-.03 .02 -.281 -.6599 -.231 -.6599 -.231 .21 .231 .21 .231 -.6599 .281 -.6599 .281 .308 .261 .328 -.261 .328 -.281 .308|-.055 .02 -.281 -.6469 -.171 -.6469 -.171 .2 .171 .2 .171 -.6469 .281 -.6469 .281 .288 .241 .328 -.241 .328 -.281 .288
cross frame-a pivot-bolt-r C@nickel-steel|.281 .287 -.012 -.005 -.005 -.012 .005 -.012 .012 -.005 .012 .005 .005 .012 -.005 .012 -.012 .005|-|-|-
cross frame-a pivot-bolt-l C@nickel-steel|-.287 -.281 -.012 -.005 -.005 -.012 .005 -.012 .012 -.005 .012 .005 .005 .012 -.005 .012 -.012 .005|-|-|-
cross frame-a foot-wear-a O@bare-worn|.281 .283 -.6651 -.02 -.61 -.02 -.6307 .02 -.6858 .02|-|-|-
cross frame-b leg-b-r H@beech-oiled|.237 .259 -.676 -.02 -.06 -.028 .06 -.028 .4036 -.02 .4136 -.01 .4136 .02 .06 .02 -.06 .02 -.6566 .02|-|-|-
cross frame-b leg-b-l H@beech-oiled|-.259 -.237 -.676 -.02 -.06 -.028 .06 -.028 .4036 -.02 .4136 -.01 .4136 .02 .06 .02 -.06 .02 -.6566 .02|-|-|-
facet frame-b rest-b L@beech-oiled|-.016 .016 -.237 .3626 .237 .3626 .237 .3946 -.237 .3946|-|-|-
facet frame-b stretcher-b D@beech-oiled|-.012 .012 -.237 -.4325 .237 -.4325 .237 -.4075 -.237 -.4075|-.0125 .0125 -.229 -.435 .229 -.435 .229 -.405 -.229 -.405|-|-
facet frame-b portal-b H@beech-oiled|-|-.02 .02 -.259 -.6566 -.229 -.6566 -.229 .355 .229 .355 .229 -.6566 .259 -.6566 .259 .4036 .249 .4136 -.249 .4136 -.259 .4036|-.03 .02 -.259 -.6568 -.209 -.6568 -.209 .295 .209 .295 .209 -.6568 .259 -.6568 .259 .3936 .239 .4136 -.239 .4136 -.259 .3936|-.055 .02 -.259 -.6576 -.149 -.6576 -.149 .28 .149 .28 .149 -.6576 .259 -.6576 .259 .3736 .219 .4136 -.219 .4136 -.259 .3736
cross frame-b foot-wear-b O@bare-worn|.259 .261 -.676 -.02 -.62 -.02 -.6006 .02 -.6566 .02|-|-|-
slab strap-a strap-a-r M@cotton-webbing|.0035 .018 .0975 0 .1425 0 .1425 .155 .0975 .155|-.007 .018 .09 0 .15 0 .15 .155 .09 .155|-.032 .018 .06 0 .18 0 .18 .155 .06 .155|-
slab strap-a strap-a-l M@cotton-webbing|.0035 .018 -.1425 0 -.0975 0 -.0975 .155 -.1425 .155|-.007 .018 -.15 0 -.09 0 -.09 .155 -.15 .155|-.032 .018 -.18 0 -.06 0 -.06 .155 -.18 .155|-
slab strap-b strap-b-r M@cotton-webbing|.0035 .018 .0975 -.155 .1425 -.155 .1425 0 .0975 0|-.007 .018 .09 -.155 .15 -.155 .15 0 .09 0|-.02 .018 .06 -.155 .18 -.155 .18 0 .06 0|-
slab strap-b strap-b-l M@cotton-webbing|.0035 .018 -.1425 -.155 -.0975 -.155 -.0975 0 -.1425 0|-.007 .018 -.15 -.155 -.09 -.155 -.09 0 -.15 0|-.02 .018 -.18 -.155 -.06 -.155 -.06 0 -.18 0|-
slab dulcimer back D@birch-plywood|0 .012 0 -.225 1.02 -.225 1.0376 -.205 .77 .225 .28 .225|0 .02 0 -.225 1.005 -.225 1.0344 -.2 .77 .225 .28 .225|0 .03 0 -.225 1.05 -.225 .77 .225 .28 .225|-
slab dulcimer long-rail L|.012 .08 0 -.225 1.02 -.225 1.0376 -.205 1.0363 -.203 .0137 -.203|.02 .08 0 -.225 1.005 -.225 1.0344 -.2 1.0313 -.195 .0187 -.195|-|-
slab dulcimer short-rail L|.012 .08 .2663 .203 .7837 .203 .77 .225 .28 .225|.02 .08 .2613 .195 .7887 .195 .77 .225 .28 .225|-|-
slab dulcimer pin-block-l D|.012 .08 .0137 -.203 .083 -.203 .336 .203 .2663 .203|.02 .08 .0187 -.195 .0887 -.195 .3313 .195 .2613 .195|-|-
slab dulcimer pin-block-r D|.012 .08 .966 -.203 1.0363 -.203 .7837 .203 .713 .203|.02 .08 .9613 -.195 1.0313 -.195 .7887 .195 .7187 .195|-|-
slab dulcimer shell-near L|-|-|.03 .08 0 -.225 1.05 -.225 1.0189 -.175 .1311 -.175 .3489 .175 .2489 .175|-
slab dulcimer shell-far L|-|-|.03 .08 .2489 .175 .7011 .175 .9189 -.175 1.0189 -.175 .77 .225 .28 .225|-
slab dulcimer plate H|-|-|-|0 .105 0 -.225 1.05 -.225 .802 .175 .74 .225 .31 .225 .248 .175
slab dulcimer soundboard-near H@birch-top-aged|.068 .08 .083 -.203 .966 -.203 .852 -.02 .635 -.02 .635 -.0345 .6145 -.055 .5855 -.055 .565 -.0345 .565 -.02 .37 -.02 .37 -.0345 .3495 -.055 .3205 -.055 .3 -.0345 .3 -.02 .197 -.02|.06 .08 .0887 -.195 .9613 -.195 .8524 -.02 .64 -.02 .64 -.037 .617 -.06 .583 -.06 .56 -.037 .56 -.02 .375 -.02 .375 -.037 .352 -.06 .318 -.06 .295 -.037 .295 -.02 .1976 -.02|.05 .08 .1311 -.175 .9189 -.175 .8225 -.02 .65 -.02 .65 -.05 .63 -.07 .57 -.07 .55 -.05 .55 -.02 .37 -.02 .37 -.05 .35 -.07 .29 -.07 .27 -.05 .27 -.02 .2275 -.02|-
slab dulcimer soundboard-far H@birch-top-aged|.068 .08 .197 -.02 .3 -.02 .3 -.0055 .3205 .015 .3495 .015 .37 -.0055 .37 -.02 .565 -.02 .565 -.0055 .5855 .015 .6145 .015 .635 -.0055 .635 -.02 .852 -.02 .713 .203 .336 .203|.06 .08 .1976 -.02 .295 -.02 .295 -.003 .318 .02 .352 .02 .375 -.003 .375 -.02 .56 -.02 .56 -.003 .583 .02 .617 .02 .64 -.003 .64 -.02 .8524 -.02 .7187 .195 .3313 .195|.05 .08 .2275 -.02 .27 -.02 .27 .01 .29 .03 .35 .03 .37 .01 .37 -.02 .55 -.02 .55 .01 .57 .03 .63 .03 .65 .01 .65 -.02 .8225 -.02 .7011 .175 .3489 .175|-
slab dulcimer side-bridge-l L|.08 .092 .067 -.203 .083 -.203 .336 .203 .32 .203|-|-|-
slab dulcimer side-bridge-r L|.08 .092 .966 -.203 .982 -.203 .729 .203 .713 .203|-|-|-
slab dulcimer tuning-pins C@nickel-steel|.08 .094 .99 -.203 1.022 -.203 .769 .203 .737 .203|.08 .095 .985 -.195 1.02 -.195 .7774 .195 .7424 .195|-|-
slab dulcimer hitch-pins O@nickel-steel|.08 .086 .028 -.203 .058 -.203 .311 .203 .281 .203|-|-|-
slab dulcimer treble-bridge L@maple-bridge|.08 .104 .43 -.184 .448 -.184 .494 .192 .476 .192|.08 .104 .426 -.184 .451 -.184 .497 .192 .472 .192|.08 .104 .41 -.17 .46 -.17 .5 .17 .45 .17|.105 .115 .385 -.17 .46 -.17 .505 .17 .43 .17
slab dulcimer bass-bridge L@maple-bridge|.08 .104 .776 -.192 .794 -.192 .655 .18 .637 .18|.08 .104 .772 -.192 .797 -.192 .658 .18 .633 .18|.08 .104 .755 -.17 .805 -.17 .68 .17 .63 .17|-
slab dulcimer worn-treble O@bare-worn|.08 .083 .388 -.17 .416 -.17 .474 .15 .446 .15|.08 .085 .38 -.17 .415 -.17 .473 .15 .438 .15|.08 .09 .37 -.17 .41 -.17 .45 .17 .41 .17|.105 .112 .31 -.17 .385 -.17 .43 .17 .355 .17
slab dulcimer worn-bass O@bare-worn|.08 .083 .73 -.18 .754 -.18 .681 .05 .657 .05|-|-|-
facet dulcimer rail-scuff O@bare-worn|-.227 -.225 .31 .014 .77 .014 .78 .024 .78 .07 .3 .07 .3 .024|-.233 -.225 .3 .02 .78 .02 .78 .075 .3 .075|-|-
slab dulcimer handle D@leather-worn|.03 .055 .455 -.225 .455 -.249 .463 -.257 .587 -.257 .595 -.249 .595 -.225 .582 -.225 .582 -.244 .468 -.244 .468 -.225|.025 .06 .445 -.225 .455 -.257 .595 -.257 .605 -.225|.01 .07 .44 -.225 .46 -.27 .59 -.27 .61 -.225|-
slab dulcimer cleat-1 H|-.018 0 .295 -.136 .355 -.136 .355 -.106 .295 -.106|-|-|-
slab dulcimer cleat-2 H|-.018 0 .695 -.136 .755 -.136 .755 -.106 .695 -.106|-|-|-
facet dulcimer hammer-rack L|-.201 -.187 .435 .08 .511 .08 .511 .127 .501 .127 .501 .104 .488 .104 .488 .127 .458 .127 .458 .104 .445 .104 .445 .127 .435 .127|-.2 -.175 .43 .08 .515 .08 .515 .127 .43 .127|-|-
facet dulcimer strings-1 C|-.187 -.163 .0924 .088 .44 .099 .9566 .088 .9566 .093 .44 .104 .0924 .093|-.175 -.145 .1005 .08 .442 .096 .9495 .08 .9495 .088 .442 .104 .1005 .088|-.155 -.095 .1553 .08 .447 .094 .8947 .08 .8947 .09 .447 .104 .1553 .09|-
facet dulcimer strings-2 C|-.137 -.113 .1236 .088 .76 .099 .9254 .088 .9254 .093 .76 .104 .1236 .093|-.115 -.085 .1378 .08 .751 .096 .9122 .08 .9122 .088 .751 .104 .1378 .088|-|-
facet dulcimer strings-3 C|-.087 -.063 .1548 .088 .452 .099 .8942 .088 .8942 .093 .452 .104 .1548 .093|-|-|-
facet dulcimer strings-4 C|.028 .052 .2264 .088 .698 .099 .8226 .088 .8226 .093 .698 .104 .2264 .093|-|-|-
facet dulcimer strings-5 C|.078 .102 .2576 .088 .4725 .099 .7914 .088 .7914 .093 .4725 .104 .2576 .093|.055 .085 .2436 .08 .47 .096 .8064 .08 .8064 .088 .47 .104 .2436 .088|-|-
facet dulcimer strings-6 C|.128 .152 .2888 .088 .661 .099 .7602 .088 .7602 .093 .661 .104 .2888 .093|.135 .165 .2934 .08 .657 .096 .7566 .08 .7566 .088 .657 .104 .2934 .088|.065 .125 .2922 .08 .676 .094 .7578 .08 .7578 .09 .676 .104 .2922 .09|-
facet dulcimer strings-7 C|.173 .197 .3168 .088 .484 .099 .7322 .088 .7322 .093 .484 .104 .3168 .093|-|-|-
slab dulcimer string-field C|-|-|-|.105 .11 .12 -.15 .93 -.15 .72 .15 .33 .15
cross hammer-l/dulcimer hammer-l L@maple-hammer|-.006 .006 0 .06 .0125 .06 .0125 .25 0 .25|-.0125 .0125 0 .06 .02 .06 .02 .24 .03 .25 .03 .28 0 .28|-.035 .005 0 .06 .03 .06 .03 .28 0 .28|.5 .56 .115 -.15 .125 -.15 .125 .06 .115 .06
cross hammer-l hammer-head-l D@leather-worn|-.008 .008 0 .25 .02 .25 .02 .276 .0125 .28 0 .28|-|-|-
cross hammer-r/dulcimer hammer-r L@maple-hammer|-.006 .006 0 .06 .0125 .06 .0125 .25 0 .25|-.0125 .0125 0 .06 .02 .06 .02 .24 .03 .25 .03 .28 0 .28|-.005 .035 0 .06 .03 .06 .03 .28 0 .28|.62 .68 .115 -.15 .125 -.15 .125 .06 .115 .06
cross hammer-r hammer-head-r D@leather-worn|-.008 .008 0 .25 .02 .25 .02 .276 .0125 .28 0 .28|-|-|-
""")
s.finish(
    ["A trapezoid hammered dulcimer lies tilted on the webbing of its scissor stand; the string courses are cyan tents that rise over two pale oblique bridges, the straps a magenta band under the dark back, two hammers lie across the strings.",
     "Ein trapezförmiges Hackbrett liegt geneigt auf den Gurten seines Scherenständers; die Saitenchöre sind zyanblaue Zelte, die über zwei helle schräge Stege steigen, die Gurte ein Magentaband unter dem dunklen Boden, zwei Schlägel liegen quer auf den Saiten.",
     "In plan the symmetric trapezoid of 1.05 by 0.45 m with dark slanted pin blocks and the treble bridge at two fifths, the bass bridge at four fifths; from the front the X of the stand with the box tilted 15 degrees on top, its long rail 0.86 m above the floor; the box stays hollow under a soundboard with two open octagonal sound holes.",
     "Im Grundriss das symmetrische Trapez von 1,05 mal 0,45 m mit dunklen schrägen Stimmstöcken, der Diskantsteg bei zwei Fünfteln, der Basssteg bei vier Fünfteln; von vorn das X des Ständers mit dem 15 Grad geneigten Kasten darauf, die lange Zarge 0,86 m über dem Boden; der Kasten bleibt hohl unter einer Decke mit zwei offenen achteckigen Schalllöchern."],
    [["62 strings drawn as seven light bars of 24 mm, each a tent over its own bridge, four treble and three bass in turn; the soundboard is two boards that meet in the axis of the two octagonal sound holes; legs are blades that swell from 40 to 56 mm at the pivot and are cut level at the foot, the pivot bolts cyan octagons; hammer rack as a comb with two open slots; the bare strips left of both bridges, the scuffed middle of the long rail and two scuffed feet are holo plates, the knocked-off near right corner is cut into rail and back.",
      "62 Saiten als sieben Lichtstäbe von 24 mm, jeder ein Zelt über seinem Steg, abwechselnd vier Diskant- und drei Basschöre; die Decke besteht aus zwei Brettern, die sich in der Achse der zwei achteckigen Schalllöcher treffen; die Beine sind Klingen, die am Drehpunkt von 40 auf 56 mm anschwellen und am Fuss waagrecht geschnitten sind, die Gelenkbolzen zyanblaue Achtecke; Schlägelhalter als Kamm mit zwei offenen Schlitzen; die blanken Streifen links beider Stege, die abgegriffene Mitte der langen Zarge und zwei abgestossene Füsse sind Holo-Platten, die abgeschlagene vordere rechte Ecke ist in Zarge und Boden geschnitten.",
      "Single strings and courses, tuning and hitch pins (one strip each), rosettes, inner bracing, the round section of rest bars and stretchers, the holes of the rack.",
      "Einzelne Saiten und Chöre, Stimm- und Anhängestifte (je ein Streifen), Rosetten, innere Verstrebung, der runde Querschnitt von Auflagestäben und Streben, die Löcher des Halters."],
     ["Each frame of the stand is one portal plate of two 30 mm legs under a rest band of 58 mm, with its stretcher; four light bars of 30 mm; sound holes widened to 80 mm, bridges to 25 mm, the tuning pins a cyan strip of 35 mm, straps 60 by 25 mm; handle a solid trapezoid block, hammers one piece with the head, rack a plain block; the knocked-off corner grown to 30 mm.",
      "Jeder Rahmen des Ständers ist eine Portalplatte aus zwei 30-mm-Beinen unter einem Auflageband von 58 mm, mit seiner Strebe; vier Lichtstäbe von 30 mm; Schalllöcher auf 80 mm, Stege auf 25 mm verbreitert, die Stimmwirbel ein zyanblauer Streifen von 35 mm, Gurte 60 mal 25 mm; Griff ein voller Trapezblock, Schlägel ein Stück mit dem Kopf, Halter ein schlichter Block; die abgeschlagene Ecke auf 30 mm vergrössert.",
      "Side bridges, hitch pins, the bare strip at the bass bridge, cleats, pivot bolts, scuffed feet, leather heads of the hammers.",
      "Seitenstege, Anhängestifte, der blanke Streifen am Basssteg, Leisten, Gelenkbolzen, abgestossene Füsse, Lederköpfe der Schlägel."],
     ["The box is a back of 30 mm, a ring of two angled shells 50 mm wide and two soundboard halves with sound holes of 100 mm; bridges 50 mm, one treble and one bass light bar of 60 mm, the bare strip 40 mm; portals with 50 mm legs and no stretcher, straps 120 by 50 mm, hammers two sticks of 40 mm side by side, handle a block standing 45 mm proud.",
      "Der Kasten ist ein Boden von 30 mm, ein Ring aus zwei gewinkelten Schalen von 50 mm Breite und zwei Deckenhälften mit Schalllöchern von 100 mm; Stege 50 mm, je ein Diskant- und ein Bass-Lichtstab von 60 mm, der blanke Streifen 40 mm; Portale mit 50-mm-Beinen ohne Strebe, Gurte 120 mal 50 mm, Schlägel zwei Stäbe von 40 mm nebeneinander, Griff ein 45 mm vorstehender Block.",
      "Tuning pins, hammer rack, stretchers, the scuff of the long rail, the knocked-off corner.",
      "Stimmwirbel, Schlägelhalter, Streben, die abgegriffene Stelle der langen Zarge, die abgeschlagene Ecke."],
     ["The box is one plate of 105 mm with its two far corners cut, under a cyan string field; the treble bridge and the bare strip beside it are two oblique bands of 75 mm, the hammers two sticks of 60 mm fixed on the plate; each frame is a portal with legs of 110 by 85 mm.",
      "Der Kasten ist eine Platte von 105 mm mit gekappten hinteren Ecken unter einem zyanblauen Saitenfeld; der Diskantsteg und der blanke Streifen daneben sind zwei schräge Bänder von 75 mm, die Schlägel zwei auf der Platte feste Stäbe von 60 mm; jeder Rahmen ist ein Portal mit Beinen von 110 mal 85 mm.",
      "The hollow of the box and its sound holes, bass bridge, straps, handle, back; the hammers do not move at this scale.",
      "Der Hohlraum des Kastens und seine Schalllöcher, Basssteg, Gurte, Griff, Boden; die Schlägel bewegen sich in diesem Massstab nicht."]])
fine_lines(s, {50: 0.1, 100: 0.08, 200: 0.05, 500: 0.03}, {50: 0.1, 100: 0.08, 200: 0.06, 500: 0.05})
paint_order(s)
