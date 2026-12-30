"""🪨 Ten travertine slabs lean in a timber A-rack: navy stone leaves between holo laths, the clean ghost of a removed sign glowing cyan on the offered slab.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("reclaimed-stone-cladding-slabs", "travertine-weathered", "travertine-sawn", "🧱️components")
s.cut("""
cross rack sleeper-a D@rack-softwood|.05 .15 0 -.48 0 .48 .07 .48 .08 .47 .08 -.47 .07 -.48|.05 .15 0 -.48 0 .48 .06 .48 .08 .46 .08 -.46 .06 -.48|.05 .15 0 -.48 0 .48 .08 .48 .08 -.48|-
cross rack sleeper-b D@rack-softwood|.75 .85 0 -.48 0 .48 .07 .48 .08 .47 .08 -.47 .07 -.48|.75 .85 0 -.48 0 .48 .06 .48 .08 .46 .08 -.46 .06 -.48|.75 .85 0 -.48 0 .48 .08 .48 .08 -.48|-
cross rack wedge-a-near L@rack-softwood|.05 .15 .08 -.424 .08 -.159 .10 -.156 .138 -.424|-|-|-
cross rack wedge-a-far L@rack-softwood|.05 .15 .08 .159 .08 .424 .138 .424 .10 .156|-|-|-
cross rack wedge-b-near L@rack-softwood|.75 .85 .08 -.424 .08 -.159 .10 -.156 .138 -.424|-|-|-
cross rack wedge-b-far L@rack-softwood|.75 .85 .08 .159 .08 .424 .138 .424 .10 .156|-|-|-
cross rack post-a-near H@rack-softwood|.06 .14 .08 -.159 .08 -.098 .78 0 .78 -.061|-|-|-
cross rack post-a-far H@rack-softwood|.06 .14 .08 .098 .08 .159 .78 .061 .78 0|-|-|-
cross rack post-b-near H@rack-softwood|.76 .84 .08 -.159 .08 -.098 .78 0 .78 -.061|-|-|-
cross rack post-b-far H@rack-softwood|.76 .84 .08 .098 .08 .159 .78 .061 .78 0|-|-|-
cross rack leg-a-near H@rack-softwood|-|.05 .15 .08 -.424 .08 -.098 .78 0 .78 -.061 .10 -.156 .138 -.424|-|-
cross rack leg-a-far H@rack-softwood|-|.05 .15 .08 .098 .08 .424 .138 .424 .10 .156 .78 .061 .78 0|-|-
cross rack leg-b-near H@rack-softwood|-|.75 .85 .08 -.424 .08 -.098 .78 0 .78 -.061 .10 -.156 .138 -.424|-|-
cross rack leg-b-far H@rack-softwood|-|.75 .85 .08 .098 .08 .424 .138 .424 .10 .156 .78 .061 .78 0|-|-
cross rack trestle-a H@rack-softwood|-|-|.05 .15 .08 -.44 .08 .44 .14 .42 .10 .16 .78 .06 .78 -.06 .10 -.16 .14 -.42|.05 .175 0 -.48 0 .48 .08 .48 .14 .42 .10 .16 .84 .07 .84 -.07 .10 -.16 .14 -.42 .08 -.48
cross rack trestle-b H@rack-softwood|-|-|.75 .85 .08 -.44 .08 .44 .14 .42 .10 .16 .78 .06 .78 -.06 .10 -.16 .14 -.42|.725 .85 0 -.48 0 .48 .08 .48 .14 .42 .10 .16 .84 .07 .84 -.07 .10 -.16 .14 -.42 .08 -.48
cross rack ridge L@rack-softwood|.05 .85 .78 -.07 .78 .07 .83 .07 .84 .06 .84 -.06 .83 -.07|.05 .85 .78 -.07 .78 .07 .82 .07 .84 .05 .84 -.05 .82 -.07|-|-
cross rack ridge-bar D@rack-softwood|-|-|.05 .85 .78 -.07 .78 .07 .84 .07 .84 -.07|.175 .725 .715 -.07 .715 .07 .84 .07 .84 -.07
cross rack rail-near H@rack-softwood|.15 .75 0 -.42 0 -.36 .08 -.36 .08 -.42|.15 .75 0 -.42 0 -.36 .08 -.36 .08 -.42|.15 .75 0 -.42 0 -.36 .08 -.36 .08 -.42|-
cross rack rail-far H@rack-softwood|.15 .75 0 .36 0 .42 .08 .42 .08 .36|.15 .75 0 .36 0 .42 .08 .42 .08 .36|.15 .75 0 .36 0 .42 .08 .42 .08 .36|-
facet stack-a stock-a-1 H|.048 .078 0 0 .9 0 .9 .6 .76 .6 .76 .57 .68 .57 .68 .6 .22 .6 .22 .57 .14 .57 .14 .6 0 .6|.0505 .0755 0 0 .9 0 .9 .6 0 .6|-|-
facet stack-a stock-a-2 D|.006 .036 0 0 .9 0 .9 .6 .76 .6 .76 .57 .68 .57 .68 .6 .22 .6 .22 .57 .14 .57 .14 .6 0 .6|.0085 .0335 0 0 .9 0 .9 .6 0 .6|-|-
facet stack-a stock-a-3 H|-.036 -.006 0 0 .9 0 .9 .6 .76 .6 .76 .57 .68 .57 .68 .6 .22 .6 .22 .57 .14 .57 .14 .6 0 .6|-.0335 -.0085 0 0 .9 0 .9 .6 0 .6|-|-
facet stack-a stock-a-4 D|-.078 -.048 0 0 .9 0 .9 .6 .76 .6 .76 .57 .68 .57 .68 .6 .22 .6 .22 .57 .14 .57 .14 .6 0 .6|-.0755 -.0505 0 0 .9 0 .9 .6 0 .6|-|-
facet stack-a pack-a D|-|-|-.078 .078 0 0 .9 0 .9 .6 0 .6|-.078 .078 0 0 .9 0 .9 .6 0 .6
facet stack-a lath-a-1-left O@rack-softwood|.036 .048 .197 0 .227 0 .227 .6 .197 .6|-|-|-
facet stack-a lath-a-1-right O@rack-softwood|.036 .048 .697 0 .727 0 .727 .6 .697 .6|-|-|-
facet stack-a lath-a-2-left O@rack-softwood|-.006 .006 .197 0 .227 0 .227 .6 .197 .6|-|-|-
facet stack-a lath-a-2-right O@rack-softwood|-.006 .006 .697 0 .727 0 .727 .6 .697 .6|-|-|-
facet stack-a lath-a-3-left O@rack-softwood|-.048 -.036 .197 0 .227 0 .227 .6 .197 .6|-|-|-
facet stack-a lath-a-3-right O@rack-softwood|-.048 -.036 .697 0 .727 0 .727 .6 .697 .6|-|-|-
facet stack-a lath-a-4-left O@rack-softwood|-.090 -.078 .197 0 .227 0 .227 .6 .197 .6|-.090 -.0755 .19 0 .23 0 .23 .6 .19 .6|-|-
facet stack-a lath-a-4-right O@rack-softwood|-.090 -.078 .697 0 .727 0 .727 .6 .697 .6|-.090 -.0755 .69 0 .73 0 .73 .6 .69 .6|-|-
facet stack-b stock-b-1 D|-.099 -.069 0 0 .9 0 .9 .6 .76 .6 .76 .57 .68 .57 .68 .6 .22 .6 .22 .57 .14 .57 .14 .6 0 .6|-.0965 -.0715 0 0 .9 0 .9 .6 0 .6|-|-
facet stack-b stock-b-2 H|-.057 -.027 0 0 .9 0 .9 .6 .76 .6 .76 .57 .68 .57 .68 .6 .22 .6 .22 .57 .14 .57 .14 .6 0 .6|-.0545 -.0295 0 0 .9 0 .9 .6 0 .6|-|-
facet stack-b stock-b-3 D|-.015 .015 0 0 .9 0 .9 .6 .76 .6 .76 .57 .68 .57 .68 .6 .22 .6 .22 .57 .14 .57 .14 .6 0 .6|-.0125 .0125 0 0 .9 0 .9 .6 0 .6|-|-
facet stack-b stock-b-4 H|.027 .057 0 0 .9 0 .9 .6 .76 .6 .76 .57 .68 .57 .68 .6 .22 .6 .22 .57 .14 .57 .14 .6 0 .6|.0295 .0545 0 0 .9 0 .9 .6 0 .6|-|-
facet stack-b stock-b-5 D|.069 .099 0 0 .9 0 .9 .6 .76 .6 .76 .57 .68 .57 .68 .6 .22 .6 .22 .57 .14 .57 .14 .6 0 .6|.0715 .0965 0 0 .9 0 .9 .6 0 .6|-|-
facet stack-b pack-b D|-|-|-.099 .099 0 0 .9 0 .9 .6 0 .6|-.099 .099 0 0 .9 0 .9 .6 0 .6
facet stack-b lath-b-1-left O@rack-softwood|-.069 -.057 .197 0 .227 0 .227 .6 .197 .6|-|-|-
facet stack-b lath-b-1-right O@rack-softwood|-.069 -.057 .697 0 .727 0 .727 .6 .697 .6|-|-|-
facet stack-b lath-b-2-left O@rack-softwood|-.027 -.015 .197 0 .227 0 .227 .6 .197 .6|-|-|-
facet stack-b lath-b-2-right O@rack-softwood|-.027 -.015 .697 0 .727 0 .727 .6 .697 .6|-|-|-
facet stack-b lath-b-3-left O@rack-softwood|.015 .027 .197 0 .227 0 .227 .6 .197 .6|-|-|-
facet stack-b lath-b-3-right O@rack-softwood|.015 .027 .697 0 .727 0 .727 .6 .697 .6|-|-|-
facet stack-b lath-b-4-left O@rack-softwood|.057 .069 .197 0 .227 0 .227 .6 .197 .6|-|-|-
facet stack-b lath-b-4-right O@rack-softwood|.057 .069 .697 0 .727 0 .727 .6 .697 .6|-|-|-
facet slab offered-slab L|-.015 .015 0 -.3 .9 -.3 .9 .26 .86 .3 .76 .3 .76 .27 .68 .27 .68 .3 .22 .3 .22 .27 .14 .27 .14 .3 0 .3|-.015 .015 0 -.3 .9 -.3 .9 .24 .84 .3 0 .3|-.023 .027 0 -.3 .9 -.3 .9 .22 .82 .3 0 .3|-
facet slab slab-foot L|-|-|-|-.048 .027 0 -.3 .9 -.3 .9 -.1 0 -.1
facet slab slab-head L|-|-|-|-.048 .027 0 .1 .9 .1 .9 .3 0 .3
facet slab sign-ghost C|-.017 -.015 .30 -.10 .60 -.10 .60 .10 .30 .10|-.027 -.015 .30 -.10 .60 -.10 .60 .10 .30 .10|-.043 -.023 .28 -.12 .62 -.12 .62 .12 .28 .12|-.048 .027 0 -.1 .9 -.1 .9 .1 0 .1
facet slab drill-hole-1 D@travertine-sawn|-.019 -.017 .322 .0667 .322 .0733 .3267 .078 .3333 .078 .338 .0733 .338 .0667 .3333 .062 .3267 .062|-|-|-
facet slab drill-hole-2 D@travertine-sawn|-.019 -.017 .562 .0667 .562 .0733 .5667 .078 .5733 .078 .578 .0733 .578 .0667 .5733 .062 .5667 .062|-|-|-
facet slab drill-hole-3 D@travertine-sawn|-.019 -.017 .322 -.0733 .322 -.0667 .3267 -.062 .3333 -.062 .338 -.0667 .338 -.0733 .3333 -.078 .3267 -.078|-|-|-
facet slab drill-hole-4 D@travertine-sawn|-.019 -.017 .562 -.0733 .562 -.0667 .5667 -.062 .5733 -.062 .578 -.0667 .578 -.0733 .5733 -.078 .5667 -.078|-|-|-
facet slab streak-left O@travertine-weathered|-.017 -.015 .06 .3 .10 .3 .10 .02 .08 -.02 .06 .02|-.027 -.015 .05 .3 .10 .3 .10 .02 .075 -.03 .05 .02|-|-
facet slab streak-sign O@travertine-weathered|-.017 -.015 .43 .3 .47 .3 .47 .10 .43 .10|-.027 -.015 .42 .3 .47 .3 .47 .10 .42 .10|-.043 -.023 .42 .3 .48 .3 .48 .12 .42 .12|-
facet slab streak-right O@travertine-weathered|-.017 -.015 .645 .3 .68 .3 .68 -.17 .6625 -.21 .645 -.17|-.027 -.015 .64 .3 .69 .3 .69 -.16 .665 -.21 .64 -.16|-|-
""")
s.finish(
    ["Ten travertine facade slabs stand on edge in a timber A-rack; the offered slab shows the clean ghost of a removed sign as one cyan field on its soiled face.",
     "Zehn Travertin-Fassadenplatten stehen hochkant in einem Holz-A-Bock; die angebotene Platte zeigt den sauberen Abdruck eines entfernten Schilds als zyanblaues Feld auf der verschmutzten Sichtfläche.",
     "The narrow A of two leaning posts on wide sleepers, two packs of thin navy leaves leaning inwards 8 degrees and the one pale slab in front of them, 0.9 m long and 0.6 m high.",
     "Das schmale A zweier geneigter Pfosten auf breiten Schwellen, zwei Pakete dünner dunkelblauer Blätter, 8 Grad nach innen gelehnt, und davor die eine helle Platte, 0,9 m lang und 0,6 m hoch."],
    [["Every slab one plate in alternating navy with the anchor slots cut into its top edge, every spacer lath a holo strip widened to 30 mm; chipped corner as a 40 mm facet, sign ghost as a cyan plate with four dark hole nodes, soiling as three holo streaks from the top edge.",
      "Jede Platte ein Blatt in wechselndem Dunkelblau mit den Ankerschlitzen als Kerben der Oberkante, jede Abstandsleiste ein auf 30 mm verbreiterter Holo-Streifen; abgeplatzte Ecke als 40-mm-Facette, Schildabdruck als Zyanplatte mit vier dunklen Lochknoten, Verschmutzung als drei Holo-Fahnen von der Oberkante.",
      "Bedding of the travertine, slots in the bottom edges, end grain of the sleepers, two of the five soiling streaks.",
      "Lagerung des Travertins, Schlitze der Unterkanten, Hirnholz der Schwellen, zwei der fünf Schmutzfahnen."],
     ["Post and seat wedge of each side as one leg; stock slabs as nine leaves of 25 mm with seams of 17 mm; only the two laths behind the offered slab remain, 40 mm wide; chip as a 60 mm facet; ghost and streaks stand 12 mm proud.",
      "Pfosten und Sitzkeil jeder Seite als ein Bein; Lagerplatten als neun Blätter von 25 mm mit Fugen von 17 mm; nur die zwei Leisten hinter der angebotenen Platte bleiben, 40 mm breit; Abplatzung als 60-mm-Facette; Abdruck und Fahnen stehen 12 mm vor.",
      "Anchor slots, drill holes, the fourteen inner laths.",
      "Ankerschlitze, Bohrlöcher, die vierzehn inneren Leisten."],
     ["Each trestle one solid A plate on its sleeper, each pack one block, the offered slab widened to 50 mm with an 80 mm chip facet; ghost widened to 340 by 240 mm and 20 mm proud, one streak of 60 mm above it.",
      "Jeder Bock eine volle A-Scheibe auf ihrer Schwelle, jedes Paket ein Block, die angebotene Platte auf 50 mm verbreitert mit 80-mm-Facette; Abdruck auf 340 mal 240 mm verbreitert und 20 mm vorstehend, darüber eine Fahne von 60 mm.",
      "Slab joints, laths, the void between the posts, chamfers of the timbers, two streaks.",
      "Plattenfugen, Leisten, der Zwischenraum der Pfosten, Fasen der Hölzer, zwei Fahnen."],
     ["Trestle and sleeper one plate 125 mm wide that reaches up to the ridge, ridge bar 125 mm high between them, two pack blocks; the offered slab is 75 mm thick and the sign ghost its full-width cyan band of 200 mm between foot and head plate.",
      "Bock und Schwelle eine 125 mm breite Scheibe bis auf Firsthöhe, dazwischen der 125 mm hohe Firstbalken, zwei Paketblöcke; die angebotene Platte ist 75 mm dick und der Schildabdruck ihr durchgehendes Zyanband von 200 mm zwischen Fuss- und Kopfplatte.",
      "Base rails, chipped corner, streaks, every joint.",
      "Fussriegel, abgeplatzte Ecke, Fahnen, alle Fugen."]])
fine_lines(s, {100: 0.12, 200: 0.08, 500: 0.04}, {500: 0.08})
paint_order(s)
