"""🔌 A scratched stainless charging pillar with four lockers stands on its foundation: the galvanised replacement door glows cyan, its padlock is magenta.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-ebike-charging-pillar", "stainless", "steel-galv", "🪑️objects")
s.cut("""
sail footing foundation D@concrete|-.3 .3 -.25 0 .25 0 .25 -.57 .22 -.6 -.22 -.6 -.25 -.57|-.3 .3 -.25 0 .25 0 .25 -.56 .21 -.6 -.21 -.6 -.25 -.56|-.3 .3 -.25 0 .25 0 .25 -.55 .20 -.6 -.20 -.6 -.25 -.55|-.3 .3 -.25 0 .25 0 .25 -.5 .15 -.6 -.15 -.6 -.25 -.5
cross pillar base-plate L|0 .0125 -.13 -.195 -.11 -.215 .11 -.215 .13 -.195 .13 .195 .11 .215 -.11 .215 -.13 .195|0 .025 -.13 -.185 -.10 -.215 .10 -.215 .13 -.185 .13 .185 .10 .215 -.10 .215 -.13 .185|-|-
cross pillar nut-1 O@stainless|.0125 .026 -.094 -.206 -.076 -.206 -.076 -.188 -.094 -.188|-|-|-
cross pillar nut-2 O@stainless|.0125 .026 .076 -.206 .094 -.206 .094 -.188 .076 -.188|-|-|-
cross pillar nut-3 O@stainless|.0125 .026 -.094 .188 -.076 .188 -.076 .206 -.094 .206|-|-|-
cross pillar nut-4 O@stainless|.0125 .026 .076 .188 .094 .188 .094 .206 .076 .206|-|-|-
cross pillar shell H|.0125 1.52 -.13 -.18 .11 -.18 .13 -.16 .13 .16 .11 .18 -.13 .18 -.13 .16 .11 .16 .11 -.16 -.13 -.16|.025 1.52 -.13 -.18 .10 -.18 .13 -.15 .13 .15 .10 .18 -.13 .18 -.13 .155 .105 .155 .105 -.155 -.13 -.155|-|-
cross pillar sill D|.0125 .04 -.13 -.16 .11 -.16 .11 .16 -.13 .16|-|-|-
cross pillar rail-1 D|.32 .36 -.13 -.16 .11 -.16 .11 .16 -.13 .16|.31 .37 -.13 -.155 .105 -.155 .105 .155 -.13 .155|-|-
cross pillar rail-2 D|.56 .60 -.13 -.16 .11 -.16 .11 .16 -.13 .16|.55 .61 -.13 -.155 .105 -.155 .105 .155 -.13 .155|-|-
cross pillar rail-3 D|.80 .84 -.13 -.16 .11 -.16 .11 .16 -.13 .16|.79 .85 -.13 -.155 .105 -.155 .105 .155 -.13 .155|-|-
cross pillar rail-4 D|1.04 1.08 -.13 -.16 .11 -.16 .11 .16 -.13 .16|1.03 1.09 -.13 -.155 .105 -.155 .105 .155 -.13 .155|-|-
cross pillar head-block D|1.28 1.52 -.13 -.16 .11 -.16 .11 .16 -.13 .16|1.27 1.52 -.13 -.155 .105 -.155 .105 .155 -.13 .155|-|-
cross pillar distribution-board L@polymer|.07 .29 .02 -.11 .11 -.11 .11 .11 .02 .11|.07 .29 .02 -.11 .105 -.11 .105 .11 .02 .11|-|-
cross pillar socket-1 O@polymer|.42 .50 .065 -.04 .11 -.04 .11 .04 .065 .04|-|-|-
cross pillar socket-2 O@polymer|.66 .74 .065 -.04 .11 -.04 .11 .04 .065 .04|-|-|-
cross pillar socket-3 O@polymer|.90 .98 .065 -.04 .11 -.04 .11 .04 .065 .04|-|-|-
cross pillar socket-4 O@polymer|1.14 1.22 .065 -.04 .11 -.04 .11 .04 .065 .04|-|-|-
sail pillar casing D|-|-|-.18 .18 -.13 0 .13 0 .13 1.52 -.13 1.52|-
sail pillar casing-lower H|-|-|-|-.18 .18 -.16 0 .13 0 .13 .825 -.16 .825
sail pillar door-band C|-|-|-|-.195 .195 -.175 .825 .145 .825 .145 1.055 -.175 1.055
sail pillar casing-upper H|-|-|-|-.18 .18 -.16 1.055 .13 1.055 .13 1.485 -.16 1.485
slab service-door service-door L|-.009 .009 0 -.006 0 -.323 .015 -.338 .295 -.338 .31 -.323 .31 -.006|-.009 .009 .005 -.006 .005 -.318 .025 -.338 .285 -.338 .305 -.318 .305 -.006|-.035 .015 -.025 -.006 -.025 -.338 .315 -.338 .315 -.006|-
slab locker-door-1 locker-door-1 L|-.009 .009 0 -.006 0 -.323 .015 -.338 .215 -.338 .23 -.323 .23 -.006|-.009 .009 .005 -.006 .005 -.318 .025 -.338 .205 -.338 .225 -.318 .225 -.006|-.035 .015 -.005 -.006 -.005 -.338 .235 -.338 .235 -.006|-
slab locker-door-2 locker-door-2 L|-.009 .009 0 -.006 0 -.323 .015 -.338 .215 -.338 .23 -.323 .23 -.006|-.009 .009 .005 -.006 .005 -.318 .025 -.338 .205 -.338 .225 -.318 .225 -.006|-|-
slab locker-door-2 locker-panel-2 H|-|-|-.035 .015 -.005 -.006 -.005 -.338 .235 -.338 .235 -.006|-
slab locker-door-3 locker-door-3 C|-.009 .009 0 -.006 0 -.323 .015 -.338 .215 -.338 .23 -.323 .23 -.006|-.009 .009 .005 -.006 .005 -.318 .025 -.338 .205 -.338 .225 -.318 .225 -.006|-.035 .015 -.005 -.006 -.005 -.338 .235 -.338 .235 -.006|-
slab locker-door-4 locker-door-4 L|-.009 .009 0 -.006 0 -.323 .015 -.338 .215 -.338 .23 -.323 .23 -.006|-.009 .009 .005 -.006 .005 -.318 .025 -.338 .205 -.338 .225 -.318 .225 -.006|-|-
slab locker-door-4 locker-panel-4 H|-|-|-.035 .015 -.005 -.006 -.005 -.338 .235 -.338 .235 -.006|-
slab service-door service-lock O@stainless|-.017 -.009 .142 -.323 .168 -.323 .168 -.297 .142 -.297|-|-|-
slab locker-door-1 lock-1 O@stainless|-.017 -.009 .102 -.323 .128 -.323 .128 -.297 .102 -.297|-|-|-
slab locker-door-2 lock-2 O@stainless|-.017 -.009 .102 -.323 .128 -.323 .128 -.297 .102 -.297|-|-|-
slab locker-door-4 lock-4 O@stainless|-.017 -.009 .102 -.323 .128 -.323 .128 -.297 .102 -.297|-|-|-
slab locker-door-3 padlock M|-.021 -.009 .09 -.325 .14 -.325 .14 -.29 .09 -.29|-.03 -.009 .085 -.335 .145 -.335 .145 -.285 .085 -.285|-.075 -.035 .085 -.338 .145 -.338 .145 -.278 .085 -.278|-
slab service-door marker-tag D|-.011 -.009 .10 -.27 .14 -.30 .22 -.12 .18 -.09|-|-|-
slab pillar display-bezel L|-.142 -.13 1.345 -.09 1.365 -.11 1.465 -.11 1.485 -.09 1.485 .09 1.465 .11 1.365 .11 1.345 .09|-|-|-
slab pillar display-pane O@polycarbonate|-.145 -.142 1.365 -.075 1.38 -.09 1.45 -.09 1.465 -.075 1.465 .035 1.45 .05 1.38 .05 1.365 .035|-.15 -.13 1.345 -.09 1.365 -.11 1.465 -.11 1.485 -.09 1.485 .09 1.465 .11 1.365 .11 1.345 .09|-.165 -.13 1.30 -.166 1.51 -.166 1.51 .166 1.30 .166|-
sail pillar cap L|-.195 .195 -.145 1.52 .165 1.52 .165 1.575 -.145 1.545|-.195 .195 -.145 1.52 .165 1.52 .165 1.575 -.145 1.545|-|-
sail pillar cap-slab H|-|-|-.195 .195 -.145 1.51 .165 1.51 .165 1.56 -.145 1.56|-
sail pillar head L|-|-|-|-.18 .18 -.16 1.485 .13 1.485 .13 1.56 -.11 1.56 -.16 1.51
facet pillar scuff-handlebar O@stainless|-.182 -.18 1.0 -.10 1.03 -.07 1.03 .05 1.0 .08 .97 .05 .97 -.07|-|-|-
facet pillar scuff-pedal O@stainless|-.182 -.18 .27 -.11 .29 -.09 .29 0 .27 .02 .25 0 .25 -.09|-|-|-
""")
s.finish(
    ["A used stainless e-bike charging pillar with a service door and four lockers; the galvanised replacement door is the cyan panel in a column of pale doors.",
     "Eine gebrauchte Edelstahl-Ladesäule für E-Bikes mit Servicetür und vier Fächern; die verzinkte Ersatztür ist das zyanblaue Feld in einer Säule heller Türen.",
     "A slender navy box 0.36 m wide and 0.26 m deep, 1.52 m high under a monopitch cap rising to the front, on a foundation sunk 0.6 m; the padlock is magenta.",
     "Ein schlanker marineblauer Kasten, 0,36 m breit und 0,26 m tief, 1,52 m hoch unter einem nach vorn steigenden Pultdach, auf einem 0,6 m tiefen Fundament; das Vorhängeschloss ist magenta."],
    [["Casing as a U shell of 20 mm with chamfered back corners, front frame as dark rails that are the locker floors; door leaves chamfered on the lock side; lock plates as holo squares, hasp and padlock one magenta block; hazed display as holo pane in a chamfered bezel; handlebar and pedal scuffs as holo plates on the side, the marker tag as a dark slanted plate.",
      "Gehäuse als U-Schale von 20 mm mit gefasten hinteren Ecken, Frontrahmen als dunkle Riegel, die zugleich Fachböden sind; Türblätter schlossseitig gefast; Schlossschilder als Holo-Quadrate, Überfalle und Vorhängeschloss ein Magenta-Block; trübe Anzeige als Holo-Scheibe in gefastem Rahmen; Lenker- und Pedalschrammen als Holo-Platten an der Seite, das Filzstift-Tag als dunkle schräge Platte.",
      "Anchor rods, hinge barrels, display rows, sticker residue, dirt runs, tyre scuff.",
      "Ankerstangen, Scharnierrollen, Anzeigezeilen, Kleberreste, Schmutzläufer, Reifenspur."],
     ["Shell 25 mm, rails 60 mm, door seams widened to 20 mm; display one holo panel 20 mm proud; padlock a magenta node of 60 mm; base plate 25 mm.",
      "Schale 25 mm, Riegel 60 mm, Türfugen auf 20 mm verbreitert; Anzeige ein Holo-Feld, 20 mm vorstehend; Vorhängeschloss ein Magenta-Knoten von 60 mm; Fussplatte 25 mm.",
      "Sockets, sill, nuts, lock plates, bezel, scuffs, marker tag.",
      "Steckdosen, Schwelle, Muttern, Schlossschilder, Rahmen, Schrammen, Tag."],
     ["Casing one closed dark prism; five door leaves of 50 mm butting in changing tone, the display head as a sixth holo panel; flat cap of 50 mm; padlock node 40 mm proud.",
      "Gehäuse ein geschlossenes dunkles Prisma; fünf Türblätter von 50 mm, stumpf gestossen im wechselnden Ton, der Anzeigekopf als sechstes Holo-Feld; flaches Dach von 50 mm; Schlossknoten 40 mm vorstehend.",
      "Interior, base plate, door seams, door chamfers.",
      "Innenleben, Fussplatte, Türfugen, Türfasen."],
     ["Casing widened to 0.29 m and cut in two by the replacement door, which runs round as a full cyan band 0.23 m high; head of 75 mm with one facet for the monopitch.",
      "Gehäuse auf 0,29 m verbreitert und von der Ersatztür zweigeteilt, die als volles Zyanband von 0,23 m Höhe umläuft; Kopf von 75 mm mit einer Facette für das Pultdach.",
      "Door leaves (an open door is not shown), display, padlock.",
      "Türblätter (eine offene Tür wird nicht gezeigt), Anzeige, Vorhängeschloss."]])
fine_lines(s, {200: 0.1, 500: 0.05})
paint_order(s)
