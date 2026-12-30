"""👔 A folded ironing board leans as one thin pack: faceted holo nose, magenta soleplate scorch, the iron rest as the cyan tongue at its square end.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-ironing-board", "steel-painted", "steel-galvanised", "🪑️objects")
s.cut("""
slab board tray H@steel-galvanised|0 .0125 0 .03 .05 .075 .26 .146 .62 .19 1.18 .19 1.2 .17 1.2 -.17 1.18 -.19 .62 -.19 .26 -.146 .05 -.075 0 -.03|-|-|-
slab board cover O@cotton-cover|.0125 .03 -.004 .032 .048 .079 .258 .15 .62 .194 1.182 .194 1.204 .172 1.204 -.172 1.182 -.194 .62 -.194 .258 -.15 .048 -.079 -.004 -.032|0 .03 -.004 .04 .07 .10 .30 .16 .64 .194 1.184 .194 1.204 .174 1.204 -.174 1.184 -.194 .64 -.194 .30 -.16 .07 -.10 -.004 -.04|0 .03 -.004 .05 .11 .11 .32 .165 .66 .194 1.164 .194 1.204 .154 1.204 -.154 1.164 -.194 .66 -.194 .32 -.165 .11 -.11 -.004 -.05|0 .035 -.004 .075 .30 .16 .60 .195 1.205 .195 1.205 -.195 .60 -.195 .30 -.16 -.004 -.075
slab board scorch M@cotton-scorched|.03 .032 .417 .013 .49 .08 .605 .106 .629 .03 .622 0 .50 -.018|.03 .04 .417 .013 .50 .09 .61 .105 .63 .01 .50 -.018|.03 .045 .41 .01 .52 .10 .63 .10 .63 -.02 .50 -.02|-
slab board rest C|0 .02 1.2 .1 1.45 .1 1.47 .08 1.47 -.08 1.45 -.1 1.2 -.1|0 .02 1.204 .1 1.44 .1 1.47 .07 1.47 -.07 1.44 -.1 1.204 -.1|0 .022 1.204 .1 1.43 .1 1.47 .06 1.47 -.06 1.43 -.1 1.204 -.1|0 .022 1.205 .1 1.47 .1 1.47 -.1 1.205 -.1
slab board rest-rod-l O|-.0125 0 1.15 .064 1.44 .064 1.44 .0765 1.15 .0765|-|-|-
slab board rest-rod-r O|-.0125 0 1.15 -.0765 1.44 -.0765 1.44 -.064 1.15 -.064|-|-|-
facet board rail D@steel-galvanised|-.008 .008 .82 0 1.19 0 1.19 -.024 1.17 -.024 1.17 -.01 1.14 -.01 1.14 -.024 1.05 -.024 1.05 -.01 1.02 -.01 1.02 -.024 .96 -.024 .96 -.01 .93 -.01 .93 -.024 .87 -.024 .87 -.01 .84 -.01 .84 -.024 .82 -.024|-.0125 .0125 .82 0 1.19 0 1.19 -.025 .82 -.025|-.025 .025 .82 0 1.19 0 1.19 -.029 .82 -.029|-
facet board clip-l O|.092 .108 .345 -.031 .375 -.031 .375 0 .345 0|-|-|-
facet board clip-r O|-.108 -.092 .345 -.031 .375 -.031 .375 0 .345 0|-|-|-
facet board bracket O|-|-.11 .11 .345 -.031 .375 -.031 .375 0 .345 0|-|-
slab board lever O|-.0125 0 .769 -.179 .781 -.179 .781 -.02 .769 -.02|-|-|-
slab board lever-grip D@rubber-black|-.016 0 .775 -.195 .845 -.195 .845 -.179 .775 -.179|-|-|-
facet leg-inner inner-tube-l L|.129 .151 0 -.011 1.14 -.011 1.14 .011 0 .011|.1275 .1525 0 -.0125 1.14 -.0125 1.14 .0125 0 .0125|-|-
facet leg-inner inner-tube-r L|-.151 -.129 0 -.011 1.14 -.011 1.14 .011 0 .011|-.1525 -.1275 0 -.0125 1.14 -.0125 1.14 .0125 0 .0125|-|-
facet leg-inner inner-top H|-.129 .129 .0105 -.0043 .0105 .0043 .0043 .0105 -.0043 .0105 -.0105 .0043 -.0105 -.0043 -.0043 -.0105 .0043 -.0105|-.1275 .1275 .0115 -.0048 .0115 .0048 .0048 .0115 -.0048 .0115 -.0115 .0048 -.0115 -.0048 -.0048 -.0115 .0048 -.0115|-|-
facet leg-inner inner-foot H|-.198 .196 1.1505 -.0043 1.1505 .0043 1.1443 .0105 1.1357 .0105 1.1295 .0043 1.1295 -.0043 1.1357 -.0105 1.1443 -.0105|-.23 .194 1.1515 -.0048 1.1515 .0048 1.1448 .0115 1.1352 .0115 1.1285 .0048 1.1285 -.0048 1.1352 -.0115 1.1448 -.0115|-|-
facet leg-inner inner-cap-r O@pp-white|-.23 -.198 1.152 -.005 1.152 .005 1.145 .012 1.135 .012 1.128 .005 1.128 -.005 1.135 -.012 1.145 -.012|-|-|-
facet leg-inner inner-cap-l D@rubber-black|.196 .236 1.152 -.005 1.152 .005 1.145 .012 1.135 .012 1.128 .005 1.128 -.005 1.135 -.012 1.145 -.012|.194 .236 1.152 -.005 1.152 .005 1.145 .012 1.135 .012 1.128 .005 1.128 -.005 1.135 -.012 1.145 -.012|-|-
facet leg-inner rivet-l C|.176 .184 .4075 -.0031 .4075 .0031 .4031 .0075 .3969 .0075 .3925 .0031 .3925 -.0031 .3969 -.0075 .4031 -.0075|-|-|-
facet leg-inner rivet-r C|-.184 -.176 .4075 -.0031 .4075 .0031 .4031 .0075 .3969 .0075 .3925 .0031 .3925 -.0031 .3969 -.0075 .4031 -.0075|-|-|-
slab leg-inner inner-fork L|-|-|-.011 .011 0 .11 0 .15 1.109 .15 1.109 .17 1.149 .17 1.149 -.23 1.109 -.23 1.109 -.15 0 -.15 0 -.11 1.109 -.11 1.109 .11|-.011 .011 0 .075 0 .15 1.074 .15 1.074 .23 1.149 .23 1.149 -.23 1.074 -.23 1.074 -.15 0 -.15 0 -.075 1.074 -.075 1.074 .075
slab leg-inner black-cap D@rubber-black|-|-|-.011 .011 1.109 .17 1.149 .17 1.149 .23 1.109 .23|-
facet leg-outer outer-tube-l H|.154 .176 -.4 -.011 .74 -.011 .74 .011 -.4 .011|.1525 .1775 -.4 -.0125 .74 -.0125 .74 .0125 -.4 .0125|-|-
facet leg-outer outer-tube-r H|-.176 -.154 -.4 -.011 .74 -.011 .74 .011 -.4 .011|-.1775 -.1525 -.4 -.0125 .74 -.0125 .74 .0125 -.4 .0125|-|-
facet leg-outer outer-top L|-.154 .154 -.3895 -.0043 -.3895 .0043 -.3957 .0105 -.4043 .0105 -.4105 .0043 -.4105 -.0043 -.4043 -.0105 -.3957 -.0105|-.1525 .1525 -.3885 -.0048 -.3885 .0048 -.3952 .0115 -.4048 .0115 -.4115 .0048 -.4115 -.0048 -.4048 -.0115 -.3952 -.0115|-|-
facet leg-outer outer-foot L|-.198 .198 .7505 -.0043 .7505 .0043 .7443 .0105 .7357 .0105 .7295 .0043 .7295 -.0043 .7357 -.0105 .7443 -.0105|-.23 .23 .7515 -.0048 .7515 .0048 .7448 .0115 .7352 .0115 .7285 .0048 .7285 -.0048 .7352 -.0115 .7448 -.0115|-|-
facet leg-outer outer-cap-r O@pp-white|-.23 -.198 .752 -.005 .752 .005 .745 .012 .735 .012 .728 .005 .728 -.005 .735 -.012 .745 -.012|-|-|-
facet leg-outer outer-cap-l O@pp-white|.198 .23 .752 -.005 .752 .005 .745 .012 .735 .012 .728 .005 .728 -.005 .735 -.012 .745 -.012|-|-|-
slab leg-outer outer-fork H|-|-|-.011 .011 -.4 .15 -.4 .19 .709 .19 .709 .23 .749 .23 .749 -.23 .709 -.23 .709 -.19 -.4 -.19 -.4 -.15 .709 -.15 .709 .15|-.011 .011 -.4 .15 -.4 .225 .674 .225 .674 .23 .749 .23 .749 -.23 .674 -.23 .674 -.225 -.4 -.225 -.4 -.15 .674 -.15 .674 .15
""")
s.finish(
    ["A folded steel ironing board leans as one thin pack: the washed-out cover a pale holo blade with the soleplate scorch in magenta, the iron rest a cyan tongue at the square end.",
     "Ein zusammengeklapptes Stahl-Bügelbrett lehnt als dünnes Paket: der ausgewaschene Bezug eine helle Holo-Klinge mit dem Sohlenbrand in Magenta, die Bügeleisenablage eine zyanblaue Zunge am geraden Ende.",
     "The long nose cut in three straight facets against the square end with its tongue, 1.47 m long and 0.39 m wide; two tube frames under it that open to the X of the scissor, their foot bars standing out left and right.",
     "Die lange Nase in drei geraden Facetten gegen das gerade Ende mit seiner Zunge, 1,47 m lang und 0,39 m breit; darunter zwei Rohrrahmen, die sich zum X der Schere öffnen, ihre Fussholme stehen links und rechts vor."],
    [["Nose as three facets a side, tubes as square bars of 22 mm with octagonal cross bars, ratchet rail with four notches of 30 mm, rest rods and lever widened to 12.5 mm; scorch as a six-sided magenta plate, three white caps holo and the one black rubber cap dark and longer, rivet heads as cyan nodes.",
      "Nase als drei Facetten je Seite, Rohre als Vierkantstäbe von 22 mm mit achteckigen Querholmen, Rastschiene mit vier Kerben von 30 mm, Ablagestäbe und Hebel auf 12,5 mm verbreitert; Brandfleck als sechseckige Magentaplatte, drei weisse Kappen holo und die eine schwarze Gummikappe dunkel und länger, Nietköpfe als Zyanknoten.",
      "Expanded mesh of the tray, cover drawstring and seams, the fifth ratchet notch.",
      "Streckmetall der Wanne, Kordelzug und Nähte des Bezugs, die fünfte Rastkerbe."],
     ["Tray and cover one blade of 30 mm, the two clips one bracket bar, rail a plain bar of 25 mm, tubes widened to 25 mm; white caps merged into the foot bars, the black cap stays; scorch five-sided and 10 mm proud.",
      "Wanne und Bezug eine Klinge von 30 mm, die zwei Klammern ein Halteholm, Schiene ein glatter Stab von 25 mm, Rohre auf 25 mm verbreitert; weisse Kappen in den Fussholmen aufgegangen, die schwarze Kappe bleibt; Brandfleck fünfeckig und 10 mm vorstehend.",
      "Rest rods, lever and grip, rivets, ratchet notches.",
      "Ablagestäbe, Hebel und Griff, Niete, Rastkerben."],
     ["Each tube frame one fork plate with tubes of 40 mm and a foot bar of 40 mm, the black cap a 60 mm block at the end of the rear foot; blade with 40 mm corner facets, rail a bar of 50 mm, scorch 15 mm proud.",
      "Jeder Rohrrahmen eine Gabelplatte mit Rohren von 40 mm und einem Fussholm von 40 mm, die schwarze Kappe ein 60-mm-Block am Ende des hinteren Fusses; Klinge mit 40-mm-Eckfacetten, Schiene ein Stab von 50 mm, Brandfleck 15 mm vorstehend.",
      "Bracket, top cross tubes, ratchet.",
      "Halteholm, obere Querrohre, Rastung."],
     ["Blade of 35 mm with a two-facet nose, rest as the square cyan tongue, each frame one fork with tubes and foot bar of 75 mm.",
      "Klinge von 35 mm mit Nase aus zwei Facetten, Ablage als gerade zyanblaue Zunge, jeder Rahmen eine Gabel mit Rohren und Fussholm von 75 mm.",
      "Scorch mark, black cap, corner facets.",
      "Brandfleck, schwarze Kappe, Eckfacetten."]])
fine_lines(s, {100: 0.12, 200: 0.08, 500: 0.04}, {500: 0.08})
paint_order(s)
