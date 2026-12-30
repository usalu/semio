"""🎼 A concert zither lies in its open case on a plain table: faceted Salzburg outline, the strings as cyan light bars, the ring plectrum a magenta node.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-zither", "maple-lacquered", "string-steel", "🪑️objects")
s.cut("""
slab table table-top L@spruce-table|-.022 0 0 -.23 .02 -.25 .78 -.25 .8 -.23 .8 .23 .78 .25 .02 .25 0 .23|-.022 0 0 -.23 .02 -.25 .78 -.25 .8 -.23 .8 .23 .78 .25 .02 .25 0 .23|-.05 0 0 -.21 .04 -.25 .76 -.25 .8 -.21 .8 .21 .76 .25 .04 .25 0 .21|-.075 0 0 -.22 .03 -.25 .77 -.25 .8 -.22 .8 .22 .77 .25 .03 .25 0 .22
facet table leg-1 D@beech-frame|-.22 -.18 .03 -.68 .055 -.68 .08 -.102 .08 -.022 .03 -.022|-.22 -.18 .03 -.68 .06 -.68 .085 -.11 .085 -.022 .03 -.022|-|-
facet table leg-2 D@beech-frame|-.22 -.18 .77 -.68 .77 -.022 .72 -.022 .72 -.102 .745 -.68|-.22 -.18 .77 -.68 .77 -.022 .715 -.022 .715 -.11 .74 -.68|-|-
facet table leg-3 D@beech-frame|.18 .22 .03 -.68 .055 -.68 .08 -.102 .08 -.022 .03 -.022|.18 .22 .03 -.68 .06 -.68 .085 -.11 .085 -.022 .03 -.022|-|-
facet table leg-4 D@beech-frame|.18 .22 .77 -.68 .77 -.022 .72 -.022 .72 -.102 .745 -.68|.18 .22 .77 -.68 .77 -.022 .715 -.022 .715 -.11 .74 -.68|-|-
slab table apron-shell H@beech-frame|-.102 -.022 .04 -.19 .06 -.21 .74 -.21 .76 -.19 .76 .18 .74 .18 .74 -.182 .732 -.19 .068 -.19 .06 -.182 .06 .18 .04 .18|-|-|-
slab table apron-back H@beech-frame|-.102 -.022 .07 .19 .73 .19 .72 .21 .08 .21|-.102 -.022 .085 .19 .715 .19 .715 .215 .085 .215|-|-
slab table apron-front H@beech-frame|-|-.102 -.022 .085 -.215 .715 -.215 .715 -.19 .085 -.19|-|-
facet table frame-front D@beech-frame|-|-|-.22 -.17 .03 -.68 .08 -.68 .08 -.11 .72 -.11 .72 -.68 .77 -.68 .77 -.05 .03 -.05|-.23 -.155 .02 -.68 .095 -.68 .095 -.15 .705 -.15 .705 -.68 .78 -.68 .78 -.075 .02 -.075
facet table frame-back D@beech-frame|-|-|.17 .22 .03 -.68 .08 -.68 .08 -.11 .72 -.11 .72 -.68 .77 -.68 .77 -.05 .03 -.05|.155 .23 .02 -.68 .095 -.68 .095 -.15 .705 -.15 .705 -.68 .78 -.68 .78 -.075 .02 -.075
slab table table-wear O@spruce-bare-worn|0 .002 .1 -.245 .7 -.245 .7 -.222 .1 -.222|0 .01 .1 -.25 .7 -.25 .7 -.222 .1 -.222|-|-
cross case shell H@covered-plywood|.01 .65 -.07 -.18 -.07 .18 0 .18 0 .172 -.063 .172 -.063 -.172 0 -.172 0 -.18|.0125 .6475 -.07 -.1825 -.07 .1825 0 .1825 0 .17 -.057 .17 -.057 -.17 0 -.17 0 -.1825|.02 .64 -.07 -.19 -.07 .19 0 .19 0 .17 -.057 .17 -.057 -.17 0 -.17 0 -.19|0 .66 -.07 -.2 -.07 .2 0 .2 0 .17 -.057 .17 -.057 -.17 0 -.17 0 -.2
cross case end-left D@covered-plywood|0 .01 -.07 -.18 -.07 .18 0 .18 0 -.18|0 .0125 -.07 -.1825 -.07 .1825 0 .1825 0 -.1825|0 .02 -.07 -.19 -.07 .19 0 .19 0 -.19|-
cross case end-right D@covered-plywood|.65 .66 -.07 -.18 -.07 .18 0 .18 0 -.18|.6475 .66 -.07 -.1825 -.07 .1825 0 .1825 0 -.1825|.64 .66 -.07 -.19 -.07 .19 0 .19 0 -.19|-
slab case lining-bed V@velvet-lining|-.063 -.057 .01 -.172 .65 -.172 .65 .172 .01 .172|-|-|-
slab case divider O@velvet-lining|-.057 -.01 .598 -.172 .61 -.172 .61 .172 .598 .172|-|-|-
slab case handle D@covered-plywood|-.045 -.025 .27 -.2 .282 -.212 .378 -.212 .39 -.2 .39 -.18 .375 -.18 .375 -.197 .285 -.197 .285 -.18 .27 -.18|-.05 -.025 .265 -.195 .2775 -.2075 .3825 -.2075 .395 -.195 .395 -.1825 .265 -.1825|-|-
facet case latch-1 C@nickel-steel|-.19 -.18 .125 -.03 .155 -.03 .155 -.008 .147 0 .133 0 .125 -.008|-.195 -.1825 .12 -.035 .16 -.035 .16 -.01 .15 0 .13 0 .12 -.01|-|-
facet case latch-2 C@nickel-steel|-.19 -.18 .505 -.03 .535 -.03 .535 -.008 .527 0 .513 0 .505 -.008|-.195 -.1825 .50 -.035 .54 -.035 .54 -.01 .53 0 .51 0 .50 -.01|-|-
slab case hardware-front C@nickel-steel|-|-|-.03 0 .125 -.21 .535 -.21 .535 -.19 .125 -.19|-
facet case hinge-1 O@nickel-steel|.18 .19 .1 -.02 .14 -.02 .14 -.006 .134 0 .106 0 .1 -.006|-|-|-
facet case hinge-2 O@nickel-steel|.18 .19 .52 -.02 .56 -.02 .56 -.006 .554 0 .526 0 .52 -.006|-|-|-
cross case scuff-1 O@leathercloth-scuffed|-.002 0 -.07 -.18 -.02 -.18 -.07 -.13|-|-|-
cross case scuff-2 O@leathercloth-scuffed|.66 .662 -.07 -.18 -.02 -.18 -.07 -.13|-|-|-
cross case scuff-3 O@leathercloth-scuffed|-.002 0 -.07 .18 -.07 .13 -.02 .18|-|-|-
cross case scuff-4 O@leathercloth-scuffed|.66 .662 -.07 .18 -.07 .13 -.02 .18|-|-|-
facet lid lid-top D@covered-plywood|.03 .04 0 0 .66 0 .66 .345 .645 .36 .015 .36 0 .345|.03 .04 0 0 .66 0 .66 .34 .64 .36 .02 .36 0 .34|.02 .045 0 0 .66 0 .66 .32 .62 .36 .04 .36 0 .32|-.01 .065 0 0 .66 0 .66 .26 .56 .36 .1 .36 0 .26
facet lid lid-frame H@covered-plywood|0 .03 0 0 .01 0 .01 .35 .65 .35 .65 0 .66 0 .66 .345 .645 .36 .015 .36 0 .345|0 .03 0 0 .02 0 .02 .34 .64 .34 .64 0 .66 0 .66 .34 .64 .36 .02 .36 0 .34|-|-
facet lid lid-sill H@covered-plywood|0 .03 .01 0 .65 0 .65 .01 .01 .01|0 .03 .02 0 .64 0 .64 .02 .02 .02|-|-
facet lid lid-lining V@velvet-lining|.022 .03 .01 .01 .65 .01 .65 .35 .01 .35|.02 .03 .02 .02 .64 .02 .64 .34 .02 .34|0 .02 .03 .03 .63 .03 .63 .33 .03 .33|-
facet lid price-label O@sticker-paper|.02 .022 .50 .24 .58 .24 .58 .28 .57 .29 .50 .29|.008 .02 .50 .23 .58 .23 .58 .29 .50 .29|-|-
facet lid catch-1 C@nickel-steel|0 .022 .12 .36 .16 .36 .152 .368 .128 .368|-|-|-
facet lid catch-2 C@nickel-steel|0 .022 .50 .36 .54 .36 .532 .368 .508 .368|-|-|-
slab zither zither-body H|0 .035 0 -.118 .012 -.13 .548 -.13 .56 -.118 .56 -.05 .505 .118 .49 .13 .40 .13 .33 .17 .17 .17 .10 .13 .012 .13 0 .118|-.012 .035 0 -.11 .02 -.13 .56 -.13 .56 -.05 .50 .13 .40 .13 .34 .17 .16 .17 .10 .13 .02 .13 0 .11|-.012 .043 0 -.13 .56 -.13 .56 -.04 .50 .13 .38 .13 .34 .17 .18 .17 .14 .13 0 .13|-.012 .03 0 -.13 .56 -.13 .50 .13 .36 .13 .32 .17 .20 .17 .16 .13 0 .13
slab zither zither-top L@spruce-top-aged|.035 .043 0 -.118 .012 -.13 .548 -.13 .56 -.118 .56 -.05 .505 .118 .49 .13 .40 .13 .33 .17 .17 .17 .10 .13 .012 .13 0 .118|.035 .043 0 -.11 .02 -.13 .56 -.13 .56 -.05 .50 .13 .40 .13 .34 .17 .16 .17 .10 .13 .02 .13 0 .11|-|-
slab zither foot-1 O@nickel-steel|-.012 0 .037 -.108 .053 -.108 .053 -.092 .037 -.092|-|-|-
slab zither foot-2 O@nickel-steel|-.012 0 .037 .092 .053 .092 .053 .108 .037 .108|-|-|-
slab zither foot-3 O@nickel-steel|-.012 0 .507 -.093 .523 -.093 .523 -.077 .507 -.077|-|-|-
slab zither fretboard D@rosewood-fretted|.043 .052 .03 -.125 .437 -.125 .445 -.117 .445 -.083 .437 -.075 .03 -.075|.043 .053 0 -.125 .465 -.125 .465 -.075 0 -.075|.043 .058 0 -.13 .47 -.13 .47 -.07 0 -.07|.03 .05 0 -.13 .56 -.13 .54 -.055 0 -.055
slab zither fret-wear O@rosewood-fretted|.051 .053 .06 -.122 .2 -.122 .2 -.096 .06 -.096|-|-|-
slab zither tuner-plate O@nickel-steel|.043 .05 0 -.118 .008 -.126 .028 -.126 .028 -.074 .008 -.074 0 -.082|-|-|-
slab zither tuner-heads C@nickel-steel|.026 .04 -.016 -.124 0 -.124 0 -.076 -.016 -.076|.026 .041 -.0175 -.124 0 -.124 0 -.076 -.0175 -.076|-|-
slab zither hitch-rail D@rosewood-fretted|.043 .052 .04 -.068 .055 -.068 .055 .123 .04 .123|.043 .052 .035 -.068 .06 -.068 .06 .125 .035 .125|-|-
slab zither pin-block O@nickel-steel|.043 .059 .49 -.128 .548 -.128 .556 -.12 .556 -.05 .492 .121 .46 .121 .522 -.062 .49 -.07|.043 .058 .47 -.13 .56 -.13 .56 -.05 .50 .13 .455 .13 .515 -.066 .47 -.072|.043 .058 .47 -.13 .56 -.13 .56 -.04 .50 .13 .455 .13 .505 -.06 .47 -.07|-
slab zither melody-strings C|.054 .057 .012 -.11 .49 -.11 .49 -.09 .012 -.09|.054 .058 0 -.115 .47 -.115 .47 -.085 0 -.085|-|-
slab zither free-strings-1 C|.052 .055 .055 -.06 .512 -.06 .512 -.04 .055 -.04|.052 .056 .06 -.05 .499 -.05 .499 -.02 .06 -.02|-|-
slab zither free-strings-2 C|.052 .055 .055 -.014 .497 -.014 .497 .006 .055 .006|-|-|-
slab zither free-strings-3 C|.052 .055 .055 .032 .481 .032 .481 .052 .055 .052|-|-|-
slab zither free-strings-4 C|.052 .055 .055 .078 .466 .078 .466 .098 .055 .098|.052 .056 .06 .06 .465 .06 .465 .09 .06 .09|-|-
slab zither string-field C|-|-|.043 .058 .04 -.06 .505 -.06 .458 .12 .04 .12|.03 .05 0 -.055 .54 -.055 .50 .13 .36 .13 .32 .17 .20 .17 .16 .13 0 .13
slab zither sound-hole D@spruce-top-aged|.043 .045 .305 .0205 .305 .0495 .2845 .07 .2555 .07 .235 .0495 .235 .0205 .2555 0 .2845 0|.043 .047 .305 .0205 .305 .0495 .2845 .07 .2555 .07 .235 .0495 .235 .0205 .2555 0 .2845 0|-|-
slab zither worn-top O@spruce-bare-worn|.043 .045 .39 -.05 .41 -.07 .47 -.07 .47 -.03 .45 -.01 .39 -.01|.043 .047 .38 -.07 .47 -.07 .47 -.005 .38 -.005|.058 .068 .38 -.055 .47 -.055 .47 0 .38 0|-
facet zither worn-edge O@spruce-bare-worn|-.132 -.13 .3 .012 .54 .012 .54 .043 .3 .043|-|-|-
cross ring ring-plectrum M@nickel-steel|-.004 .004 -.028 0 -.034 .012 -.046 .012 -.062 0 -.046 -.012 -.034 -.012|-.0125 .0125 -.022 0 -.03 .015 -.048 .015 -.062 0 -.048 -.015 -.03 -.015|-|-
""")
s.finish(
    ["A concert zither lies in its open case on a plain four-legged table; its strings are cyan light bars over the worn soundboard, the ring plectrum a magenta node in the side compartment.",
     "Eine Konzertzither liegt im offenen Koffer auf einem schlichten vierbeinigen Tisch; ihre Saiten sind zyanblaue Lichtstäbe über der abgegriffenen Decke, der Zitherring ein Magentaknoten im Seitenfach.",
     "The Salzburg outline in straight facets: straight front, a trapezoid bulge on the far side, the oblique pin end; the dark fretboard along the front edge; the lid standing 8 degrees back behind a case of 660 by 360 mm on a table 0.68 m high.",
     "Die Salzburger Form in geraden Facetten: gerade Vorderkante, trapezförmige Ausbuchtung hinten, schräges Stimmstockende; das dunkle Griffbrett an der Vorderkante; der Deckel steht 8 Grad zurückgelehnt hinter einem Koffer von 660 mal 360 mm auf einem 0,68 m hohen Tisch."],
    [["34 strings drawn as one melody and four free light bars of 20 mm with the soundboard showing between them; case as a trough of 8 mm walls with two end plates, lid as frame, sill and top; table legs as blades tapering from 50 to 25 mm, front and side aprons one shell with cut corners, latches, hinges and catches as chamfered blocks; bare wrist patch, worn front edge, grooved frets and foot marks on the table as holo plates, four scuffed corners as holo triangles, price label with a peeled corner.",
      "34 Saiten als ein Melodie- und vier Freisaiten-Lichtstäbe von 20 mm, dazwischen bleibt die Decke sichtbar; Koffer als Trog mit 8-mm-Wänden und zwei Stirnplatten, Deckel als Rahmen, Schwelle und Deckplatte; Tischbeine als Klingen, von 50 auf 25 mm verjüngt, vordere und seitliche Zargen eine Schale mit gekappten Ecken, Schlösser, Scharniere und Schliessen als gefaste Blöcke; blanke Stelle unter dem Handgelenk, abgegriffene Vorderkante, eingekerbte Bünde und Fussabdrücke auf dem Tisch als Holo-Platten, vier abgestossene Ecken als Holo-Dreiecke, Preisetikett mit abgelöster Ecke.",
      "Single strings, frets, tuning pins, bridges on the fretboard and under the pin block, the hole of the ring.",
      "Einzelne Saiten, Bundstäbchen, Stimmwirbel, Stege am Griffbrett und unter dem Stimmstock, die Öffnung des Rings."],
     ["Strings as one melody and two free bars of 30 mm; body with its feet as one block, fretboard and tuner plate one strip; case walls 12.5 mm, handle a chamfered bar of 25 mm, latches 40 mm; table with front and back apron only; ring widened to 30 by 40 mm.",
      "Saiten als ein Melodie- und zwei Freisaitenstäbe von 30 mm; Korpus mit Füssen als ein Block, Griffbrett und Mechanikplatte ein Streifen; Kofferwände 12,5 mm, Griff ein gefaster Stab von 25 mm, Schlösser 40 mm; Tisch nur mit vorderer und hinterer Zarge; Ring auf 30 mal 40 mm verbreitert.",
      "Lining and divider, hinges, lid catches, scuffed corners, fret wear, worn front edge, side aprons; legs stay blades that widen to 55 mm under the top.",
      "Futter und Trennsteg, Scharniere, Deckelschliessen, abgestossene Ecken, Bundabnutzung, abgegriffene Vorderkante, seitliche Zargen; die Beine bleiben Klingen, die sich unter der Platte auf 55 mm verbreitern."],
     ["Table as a top of 50 mm on two leg frames; case trough with 20 mm walls and one cyan hardware strip; lid as shell with a lining panel; zither as body, fretboard, pin block and one cyan string field with the bare patch on it.",
      "Tisch als Platte von 50 mm auf zwei Beinrahmen; Koffertrog mit 20-mm-Wänden und einem zyanblauen Beschlagstreifen; Deckel als Schale mit Futterfeld; Zither als Korpus, Griffbrett, Stimmstock und ein zyanblaues Saitenfeld mit der blanken Stelle darauf.",
      "Ring plectrum, sound hole, tuner heads, hitch rail, price label, handle, foot marks.",
      "Zitherring, Schallloch, Mechanikköpfe, Saitenhalter, Preisetikett, Griff, Fussabdrücke."],
     ["Table top of 75 mm on two frames with legs of 75 mm; case as one trough, lid as one slab of 75 mm with cut corners; the zither is a base plate under the dark fretboard band and the string field as its cyan band.",
      "Tischplatte von 75 mm auf zwei Rahmen mit 75-mm-Beinen; Koffer als ein Trog, Deckel als eine Platte von 75 mm mit gekappten Ecken; die Zither ist eine Grundplatte unter dem dunklen Griffbrettband und dem Saitenfeld als zyanblauem Band.",
      "Pin block, bare patch, hardware, lining, end walls of the case.",
      "Stimmstock, blanke Stelle, Beschläge, Futter, Stirnwände des Koffers."]])
fine_lines(s, {100: 0.12, 200: 0.08, 500: 0.04}, {500: 0.08})
paint_order(s)
