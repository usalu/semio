"""🏢 A unitised curtain-wall element leans in a triangular steel stillage: visor glass over a holo spandrel, the transom between them as the cyan light band, the loose gasket cord in magenta.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("reclaimed-facade-element", "stillage-steel", "anodised-aluminium", "🧱️components")
s.cut("""
cross stillage runner-left D|-.01 .07 0 -.23 .02 -.25 .08 -.25 .08 .95 .02 .95 0 .93|-|-|-
cross stillage runner-right D|1.28 1.36 0 -.23 .02 -.25 .08 -.25 .08 .95 .02 .95 0 .93|-|-|-
cross stillage post-left H|0 .06 .08 .0794 .08 .1396 2.6 .3158 2.6 .2557|-|-|-
cross stillage post-right H|1.29 1.35 .08 .0794 .08 .1396 2.6 .3158 2.6 .2557|-|-|-
cross stillage stand-left H|-|-.01 .07 0 -.25 0 .95 .08 .95 .08 .1396 2.6 .3158 2.6 .2557 .08 .0794 .08 -.25|-.01 .07 0 -.25 0 .95 .08 .95 .08 .1396 2.6 .3158 2.6 .2456 .08 .0694 .08 -.25|-
cross stillage stand-right H|-|1.28 1.36 0 -.25 0 .95 .08 .95 .08 .1396 2.6 .3158 2.6 .2557 .08 .0794 .08 -.25|1.28 1.36 0 -.25 0 .95 .08 .95 .08 .1396 2.6 .3158 2.6 .2456 .08 .0694 .08 -.25|-
cross stillage rubber-left D@rubber-strip|.005 .055 .45 .0928 .45 .1053 2.55 .2522 2.55 .2397|-|-|-
cross stillage rubber-right D@rubber-strip|1.295 1.345 .45 .0928 .45 .1053 2.55 .2522 2.55 .2397|-|-|-
cross stillage brace-left L|0 .06 1.85 .2634 .08 .86 .08 .93 1.95 .2703|-.01 .07 1.85 .2634 .08 .86 .08 .93 1.95 .2703|-.01 .07 1.85 .2634 .08 .86 .08 .93 1.95 .2703|-
cross stillage brace-right L|1.29 1.35 1.85 .2634 .08 .86 .08 .93 1.95 .2703|1.28 1.36 1.85 .2634 .08 .86 .08 .93 1.95 .2703|1.28 1.36 1.85 .2634 .08 .86 .08 .93 1.95 .2703|-
cross stillage fin-left D|-|-|-|-.01 .115 0 -.25 0 .95 .16 .95 1.95 .2703 2.6 .3158 2.6 .2456 .16 .075 .16 -.25
cross stillage fin-right D|-|-|-|1.235 1.36 0 -.25 0 .95 .16 .95 1.95 .2703 2.6 .3158 2.6 .2456 .16 .075 .16 -.25
sail stillage beam-front H|-.075 .005 .07 0 1.28 0 1.28 .08 .07 .08|-.075 .005 .07 0 1.28 0 1.28 .08 .07 .08|-|-
sail stillage beam-rear H|.87 .95 .07 0 1.28 0 1.28 .08 .07 .08|.87 .95 .07 0 1.28 0 1.28 .08 .07 .08|.87 .95 .07 0 1.28 0 1.28 .08 .07 .08|-
sail stillage top-rail L|.2557 .3157 0 2.6 1.35 2.6 1.35 2.66 0 2.66|.2557 .3157 0 2.6 1.35 2.6 1.35 2.66 0 2.66|.2557 .3157 0 2.6 1.35 2.6 1.35 2.66 0 2.66|-
sail stillage top-beam H|-|-|-|.2206 .3456 0 2.535 1.35 2.535 1.35 2.66 0 2.66
sail pad-a pad-a L@pad-softwood|-.172 .078 -.01 .08 .07 .08 .07 .16 -.01 .16|-.172 .078 -.01 .08 .07 .08 .07 .16 -.01 .16|-.172 .078 -.01 .08 .07 .08 .07 .16 -.01 .16|-
sail pad-b pad-b L@pad-softwood|-.172 .078 1.28 .08 1.36 .08 1.36 .16 1.28 .16|-.172 .078 1.28 .08 1.36 .08 1.36 .16 1.28 .16|-.172 .078 1.28 .08 1.36 .08 1.36 .16 1.28 .16|-
facet element cap-left H@anodised-aluminium|-.049 -.035 0 -1.75 .04 -1.75 .04 1.75 0 1.75|-|-|-
facet element cap-right H@anodised-aluminium|-.049 -.035 1.31 -1.75 1.35 -1.75 1.35 1.75 1.31 1.75|-|-|-
facet element cap-sill L@anodised-aluminium|-.049 -.035 .04 -1.75 1.31 -1.75 1.31 -1.71 .04 -1.71|-|-|-
facet element cap-head L@anodised-aluminium|-.049 -.035 .04 1.71 1.31 1.71 1.31 1.75 .04 1.75|-|-|-
facet element cap-middle C@anodised-aluminium|-.051 -.035 .04 -.69 1.31 -.69 1.31 -.63 .04 -.63|-.059 -.035 .04 -.69 1.31 -.69 1.31 -.63 .04 -.63|-.07 .1008 .05 -.69 1.3 -.69 1.3 -.63 .05 -.63|-.049 .1008 0 -.7 1.35 -.7 1.35 -.6 0 -.6
facet element mullion-left D@inner-aluminium|-.035 .1008 0 -1.75 .04 -1.75 .04 1.75 0 1.75|-|-|-
facet element mullion-right D@inner-aluminium|-.035 .1008 1.31 -1.75 1.35 -1.75 1.35 1.75 1.31 1.75|-|-|-
facet element transom-sill H@inner-aluminium|-.035 .1008 .04 -1.75 1.31 -1.75 1.31 -1.71 .04 -1.71|-|-|-
facet element transom-middle H@inner-aluminium|-.035 .1008 .04 -.69 1.31 -.69 1.31 -.63 .04 -.63|-.035 .1008 .04 -.69 1.31 -.69 1.31 -.63 .04 -.63|-|-
facet element transom-head H@inner-aluminium|-.035 .1008 .04 1.71 1.31 1.71 1.31 1.75 .04 1.75|-|-|-
facet element frame-left H@anodised-aluminium|-|-.049 .1008 0 -1.75 .04 -1.75 .04 1.75 0 1.75|-.049 .1008 0 -1.75 .05 -1.75 .05 1.7 1.3 1.7 1.3 1.75 0 1.75|-
facet element frame-right H@anodised-aluminium|-|-.049 .1008 1.31 -1.75 1.35 -1.75 1.35 1.75 1.31 1.75|-.049 .1008 .05 -1.75 1.35 -1.75 1.35 1.75 1.3 1.75 1.3 -1.7 .05 -1.7|-
facet element frame-sill H@anodised-aluminium|-|-.049 .1008 .04 -1.75 1.31 -1.75 1.31 -1.71 .04 -1.71|-|-
facet element frame-head H@anodised-aluminium|-|-.049 .1008 .04 1.71 1.31 1.71 1.31 1.75 .04 1.75|-|-
facet element glass V@float-glass|-.035 -.007 .04 -.63 1.31 -.63 1.31 1.71 .04 1.71|-.035 -.007 .04 -.63 1.31 -.63 1.31 1.71 .04 1.71|-.035 0 .05 -.63 1.3 -.63 1.3 1.7 .05 1.7|-.049 .1008 0 -.6 1.35 -.6 1.35 1.65 1.25 1.75 .1 1.75 0 1.65
facet element spandrel-sheet O@coated-aluminium-sheet|-.035 -.02 .04 -1.71 1.31 -1.71 1.31 -.69 .04 -.69|-.035 .069 .04 -1.71 1.31 -1.71 1.31 -.69 .04 -.69|-.035 .069 .05 -1.7 1.3 -1.7 1.3 -.69 .05 -.69|-
facet element spandrel-tray L@galvanised-steel|-.02 .069 .04 -1.71 1.31 -1.71 1.31 -.69 .04 -.69|-|-|-
facet element spandrel-block H@coated-aluminium-sheet|-|-|-|-.049 .1008 0 -1.65 .1 -1.75 1.25 -1.75 1.35 -1.65 1.35 -.7 0 -.7
cross element hook-left C@bracket-aluminium|.012 .028 1.45 .1008 1.45 .1408 1.57 .1408 1.57 .2008 1.52 .2008 1.52 .2208 1.63 .2208 1.63 .1008|0 .03 1.45 .1008 1.45 .1408 1.57 .1408 1.57 .2008 1.52 .2008 1.52 .2208 1.63 .2208 1.63 .1008|0 .05 1.45 .1008 1.45 .1608 1.57 .1608 1.57 .2208 1.63 .2208 1.63 .1008|0 .075 1.45 .1008 1.45 .2208 1.63 .2208 1.63 .1008
cross element hook-right C@bracket-aluminium|1.322 1.338 1.45 .1008 1.45 .1408 1.57 .1408 1.57 .2008 1.52 .2008 1.52 .2208 1.63 .2208 1.63 .1008|1.32 1.35 1.45 .1008 1.45 .1408 1.57 .1408 1.57 .2008 1.52 .2008 1.52 .2208 1.63 .2208 1.63 .1008|1.3 1.35 1.45 .1008 1.45 .1608 1.57 .1608 1.57 .2208 1.63 .2208 1.63 .1008|1.275 1.35 1.45 .1008 1.45 .2208 1.63 .2208 1.63 .1008
cross element gasket-head D@epdm|.2 .95 1.75 .03 1.762 .03 1.762 .042 1.75 .042|-|-|-
facet element gasket-loose M@epdm|-.059 -.049 .028 1.67 .04 1.67 .096 1.32 .084 1.32|-.069 -.049 .02 1.67 .04 1.67 .1 1.32 .08 1.32|-|-
facet element streak-left V@coated-aluminium-sheet|-.037 -.035 .3 -.69 .36 -.69 .36 -1 .33 -1.03 .3 -1|-.04 -.035 .3 -.69 .38 -.69 .38 -1 .34 -1.04 .3 -1|-|-
facet element streak-right V@coated-aluminium-sheet|-.037 -.035 .95 -.69 .99 -.69 .99 -.9 .97 -.92 .95 -.9|-|-|-
facet element dent D@coated-aluminium-sheet|-.037 -.035 .8 -1.2 .86 -1.26 .8 -1.32 .74 -1.26|-|-|-
facet element sealant-left O@edge-seal|-.037 -.035 .04 .2 .05 .2 .05 1.5 .04 1.5|-|-|-
facet element sealant-right O@edge-seal|-.037 -.035 1.3 -.3 1.31 -.3 1.31 .9 1.3 .9|-|-|-
facet element fixing-hole-left D@anodised-aluminium|-.053 -.051 .4 -.67 .42 -.67 .42 -.65 .4 -.65|-|-|-
facet element fixing-hole-right D@anodised-aluminium|-.053 -.051 .93 -.67 .95 -.67 .95 -.65 .93 -.65|-|-|-
""")
s.finish(
    ["A reclaimed curtain-wall element leans in a triangular steel stillage: visor glass over a holo spandrel in a thin navy frame, the transom between them as the cyan light band.",
     "Ein gebrauchtes Fassadenelement lehnt in einem dreieckigen Stahlgestell: Visierglas über einer Holo-Brüstung im dünnen marineblauen Rahmen, der Riegel dazwischen als zyanblaues Lichtband.",
     "The tall 1 : 2.6 slab with its one transom at a third of the height, two cyan hook brackets at the head on the room side, the loose gasket cord in magenta across the top left corner; the top rail of the stillage shows through the glass.",
     "Die hohe Scheibe im Verhältnis 1 : 2,6 mit dem einen Riegel auf einem Drittel der Höhe, zwei zyanblaue Hakenkonsolen am Kopf auf der Raumseite, die lose Dichtungsschnur in Magenta über der linken oberen Ecke; die obere Schiene des Gestells scheint durch das Glas."],
    [["Frame as five caps over five inner profiles, the middle cap lit; insulating glass as one pane, spandrel as sheet and tray; run-off streaks as visor wedges, the dent as a dark facet, sealant residue as holo strips, the two blind fixing holes as dark nodes on the light band; stillage as runners, posts with rubber strips, braces and three rails.",
      "Rahmen als fünf Deckschalen über fünf Innenprofilen, die mittlere leuchtet; Isolierglas als eine Scheibe, Brüstung als Blech und Wanne; Ablaufspuren als Visierkeile, die Delle als dunkle Facette, Dichtstoffreste als Holo-Streifen, die zwei blinden Befestigungslöcher als dunkle Knoten auf dem Lichtband; Gestell als Kufen, Pfosten mit Gummistreifen, Streben und drei Riegel.",
      "Thermal break, glazing gaskets, interlock leg, jacking bolts, scratches, hollow chambers.",
      "Dämmsteg, Glasdichtungen, Koppelschenkel, Justierschrauben, Kratzer, Hohlkammern."],
     ["Caps and inner profiles merged into four frame members of full depth; the light band 10 mm proud of the frame; spandrel as one panel with one streak; each stillage side as a stand of runner and post plus a brace; hooks 30 mm, gasket cord 20 mm.",
      "Deckschalen und Innenprofile zu vier Rahmenteilen in voller Tiefe verschmolzen; das Lichtband 10 mm vor dem Rahmen; Brüstung als ein Paneel mit einer Ablaufspur; jede Gestellseite als Ständer aus Kufe und Pfosten mit einer Strebe; Haken 30 mm, Dichtungsschnur 20 mm.",
      "Rubber strips, gasket on the head, dent, sealant, fixing holes, second streak.",
      "Gummistreifen, Dichtung auf dem Kopf, Delle, Dichtstoff, Befestigungslöcher, zweite Ablaufspur."],
     ["Frame as two interlocking L plates of 50 mm; the transom as one cyan bar through the whole depth; each stillage side as a stand of runner and post 70 mm strong with the brace meeting it; hooks as lugs 50 mm strong.",
      "Rahmen als zwei verschränkte L-Platten von 50 mm; der Riegel als ein Zyanbalken durch die ganze Tiefe; jede Gestellseite als Ständer aus Kufe und Pfosten von 70 mm, an den die Strebe anschliesst; Haken als Laschen von 50 mm.",
      "Front cross beam, gasket cord, streak.",
      "Vorderer Querträger, Dichtungsschnur, Ablaufspur."],
     ["Glass and spandrel as two chamfered plates of full depth with the transom as the full-width cyan band of 100 mm between them; hooks 75 mm; each stillage side as one filled fin 125 mm wide, top rail 125 mm.",
      "Glas und Brüstung als zwei gefaste Platten in voller Tiefe, dazwischen der Riegel als vollbreites Zyanband von 100 mm; Haken 75 mm; jede Gestellseite als eine gefüllte Finne von 125 mm, obere Schiene 125 mm.",
      "Frame, pads, cross beams, opening of the stillage triangle.",
      "Rahmen, Unterlagen, Querträger, Öffnung des Gestelldreiecks."]])
fine_lines(s, {200: 0.1, 500: 0.05})
paint_order(s)
