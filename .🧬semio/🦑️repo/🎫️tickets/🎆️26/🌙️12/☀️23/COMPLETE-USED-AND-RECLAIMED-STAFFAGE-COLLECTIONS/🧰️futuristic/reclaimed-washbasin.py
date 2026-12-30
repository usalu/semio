"""🚰 A pedestal washbasin waits dismantled on a half pallet: glowing horseshoe rim, stepped belly, hot tap in magenta.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("reclaimed-washbasin", "vitreous-china", "chrome-brass", "🧱️components")
s.cut("""
sail pallet skid-near H@softwood|-.30 -.20 0 .006 .006 0 .794 0 .8 .006 .8 .022 0 .022|-.30 -.20 0 .01 .01 0 .79 0 .8 .01 .8 .03 0 .03|-|-
sail pallet skid-mid H@softwood|-.05 .05 0 .006 .006 0 .794 0 .8 .006 .8 .022 0 .022|-.05 .05 0 .01 .01 0 .79 0 .8 .01 .8 .03 0 .03|-|-
sail pallet skid-far H@softwood|.20 .30 0 .006 .006 0 .794 0 .8 .006 .8 .022 0 .022|.20 .30 0 .01 .01 0 .79 0 .8 .01 .8 .03 0 .03|-|-
sail pallet block-a-near D@softwood|-.30 -.20 .01 .022 .09 .022 .1 .032 .1 .1 0 .1 0 .032|-|-|-
sail pallet block-a-mid D@softwood|-.05 .05 .01 .022 .09 .022 .1 .032 .1 .1 0 .1 0 .032|-|-|-
sail pallet block-a-far D@softwood|.20 .30 .01 .022 .09 .022 .1 .032 .1 .1 0 .1 0 .032|-|-|-
sail pallet block-b-near D@softwood|-.30 -.20 .36 .022 .44 .022 .45 .032 .45 .1 .35 .1 .35 .032|-|-|-
sail pallet block-b-mid D@softwood|-.05 .05 .36 .022 .44 .022 .45 .032 .45 .1 .35 .1 .35 .032|-|-|-
sail pallet block-b-far D@softwood|.20 .30 .36 .022 .44 .022 .45 .032 .45 .1 .35 .1 .35 .032|-|-|-
sail pallet block-c-near D@softwood|-.30 -.20 .71 .022 .79 .022 .8 .032 .8 .1 .7 .1 .7 .032|-|-|-
sail pallet block-c-mid D@softwood|-.05 .05 .71 .022 .79 .022 .8 .032 .8 .1 .7 .1 .7 .032|-|-|-
sail pallet block-c-far D@softwood|.20 .30 .71 .022 .79 .022 .8 .032 .8 .1 .7 .1 .7 .032|-|-|-
sail pallet bearer-a D@softwood|-|-.30 .30 0 .03 .1 .03 .1 .1 0 .1|-.30 .30 0 0 .1 0 .1 .094 0 .094|-
sail pallet bearer-b D@softwood|-|-.30 .30 .35 .03 .45 .03 .45 .1 .35 .1|-.30 .30 .35 0 .45 0 .45 .094 .35 .094|-
sail pallet bearer-c D@softwood|-|-.30 .30 .7 .03 .8 .03 .8 .1 .7 .1|-.30 .30 .7 0 .8 0 .8 .094 .7 .094|-
sail pallet board-1 L@softwood|-.30 -.20 0 .1 .8 .1 .8 .134 .79 .144 .01 .144 0 .134|-|-|-
sail pallet board-2 H@softwood|-.175 -.075 0 .1 .8 .1 .8 .134 .79 .144 .01 .144 0 .134|-|-|-
sail pallet board-3 L@softwood|-.05 .05 0 .1 .8 .1 .8 .134 .79 .144 .01 .144 0 .134|-|-|-
sail pallet board-4 H@softwood|.075 .175 0 .1 .8 .1 .8 .134 .79 .144 .01 .144 0 .134|-|-|-
sail pallet board-5 L@softwood|.20 .30 0 .1 .8 .1 .8 .134 .79 .144 .01 .144 0 .134|-|-|-
sail pallet deck-panel L@softwood|-|-.30 .30 0 .1 .8 .1 .8 .124 .78 .144 .02 .144 0 .124|-|-
sail pallet deck-module H@softwood|-|-|-.30 .30 0 .094 .8 .094 .8 .144 0 .144|-
sail pallet batten-rear D@softwood|-.28 .28 .46 .144 .52 .144 .52 .214 .51 .224 .47 .224 .46 .214|-.28 .28 .46 .144 .52 .144 .52 .224 .46 .224|-|-
sail pallet batten-front D@softwood|-.28 .28 .63 .144 .69 .144 .69 .214 .68 .224 .64 .224 .63 .214|-.28 .28 .63 .144 .69 .144 .69 .224 .63 .224|-|-
sail pallet spacer D@softwood|-|-|-.28 .28 .46 .144 .69 .144 .69 .204 .67 .224 .48 .224 .46 .204|-
sail pallet chock-rear O@softwood|-.14 .14 .002 .144 .042 .144 .042 .174 .032 .184 .002 .184|-.14 .14 .002 .144 .042 .144 .042 .184 .002 .184|-|-
sail pallet chock-front O@softwood|-.14 .14 .213 .144 .253 .144 .253 .184 .223 .184 .213 .174|-.14 .14 .213 .144 .253 .144 .253 .184 .213 .184|-|-
sail pallet load-bed D@softwood|-|-|-|-.30 .30 0 0 .8 0 .8 .104 .76 .144 .69 .144 .69 .224 .46 .224 .46 .144 .04 .144 0 .104
slab basin ledge L|-.05 .015 0 -.285 .015 -.3 .12 -.3 .12 .3 .015 .3 0 .285|-.05 .025 0 -.28 .02 -.3 .12 -.3 .12 .3 .02 .3 0 .28|-.05 0 0 -.3 .12 -.3 .12 .3 0 .3|-
slab basin rim-light C@vitreous-china|-.05 0 .12 .3 .34 .3 .48 .16 .48 -.16 .34 -.3 .12 -.3 .12 -.235 .34 -.235 .43 -.145 .43 .145 .34 .235 .12 .235|-.05 0 .12 .3 .34 .3 .48 .16 .48 -.16 .34 -.3 .12 -.3 .12 -.235 .34 -.235 .43 -.145 .43 .145 .34 .235 .12 .235|-.05 0 .12 .3 .33 .3 .48 .15 .48 -.15 .33 -.3 .12 -.3 .12 -.235 .33 -.235 .425 -.14 .425 .14 .33 .235 .12 .235|-.075 0 0 -.3 .31 -.3 .48 -.13 .48 .13 .31 .3 0 .3
slab basin well D|-.05 -.04 .13 -.225 .336 -.225 .42 -.141 .42 .141 .336 .225 .13 .225|-.05 -.03 .14 -.215 .332 -.215 .41 -.137 .41 .137 .332 .215 .14 .215|-|-
slab basin lime-streak O@vitreous-china|-.04 -.038 .14 -.11 .2041 -.11 .262 -.052 .248 -.038 .1959 -.09 .14 -.09|-|-|-
slab basin waste-flange C|-.04 -.034 .305 -.0124 .305 .0124 .2874 .03 .2626 .03 .245 .0124 .245 -.0124 .2626 -.03 .2874 -.03|-|-|-
slab basin belly-upper L|-.10 -.05 .095 -.205 .165 -.275 .385 -.275 .455 -.205 .455 .205 .385 .275 .165 .275 .095 .205|-.12 -.05 .095 -.205 .165 -.275 .385 -.275 .455 -.205 .455 .205 .385 .275 .165 .275 .095 .205|-|-
slab basin belly-middle H|-.15 -.10 .125 -.165 .185 -.225 .365 -.225 .425 -.165 .425 .165 .365 .225 .185 .225 .125 .165|-.187 -.12 .145 -.13 .205 -.19 .345 -.19 .405 -.13 .405 .13 .345 .19 .205 .19 .145 .13|-|-
slab basin belly-lower D|-.187 -.15 .185 -.095 .225 -.135 .325 -.135 .365 -.095 .365 .095 .325 .135 .225 .135 .185 .095|-|-|-
slab basin belly-module H|-|-|-.187 -.05 .105 -.17 .195 -.26 .355 -.26 .445 -.17 .445 .17 .355 .26 .195 .26 .105 .17|-.187 -.075 .105 -.16 .205 -.26 .345 -.26 .445 -.16 .445 .16 .345 .26 .205 .26 .105 .16
slab basin waste-tail O|-.26 -.187 .305 -.0124 .305 .0124 .2874 .03 .2626 .03 .245 .0124 .245 -.0124 .2626 -.03 .2874 -.03|-.26 -.187 .307 -.0133 .307 .0133 .2883 .032 .2617 .032 .243 .0133 .243 -.0133 .2617 -.032 .2883 -.032|-|-
slab basin hot-pillar O|.015 .10 .073 -.1075 .073 -.0925 .0625 -.082 .0475 -.082 .037 -.0925 .037 -.1075 .0475 -.118 .0625 -.118|-|-|-
slab basin cold-pillar O|.015 .10 .073 .0925 .073 .1075 .0625 .118 .0475 .118 .037 .1075 .037 .0925 .0475 .082 .0625 .082|-|-|-
slab basin hot-head M|.10 .115 .021 -.1075 .0475 -.1075 .0475 -.134 .0625 -.134 .0625 -.1075 .089 -.1075 .089 -.0925 .0625 -.0925 .0625 -.066 .0475 -.066 .0475 -.0925 .021 -.0925|.09 .115 .09 -.1145 .09 -.0855 .0695 -.065 .0405 -.065 .02 -.0855 .02 -.1145 .0405 -.135 .0695 -.135|-|-
slab basin cold-head C|.10 .115 .021 .0925 .0475 .0925 .0475 .066 .0625 .066 .0625 .0925 .089 .0925 .089 .1075 .0625 .1075 .0625 .134 .0475 .134 .0475 .1075 .021 .1075|.09 .115 .09 .0855 .09 .1145 .0695 .135 .0405 .135 .02 .1145 .02 .0855 .0405 .065 .0695 .065|-|-
facet basin hot-nose O|-.11 -.09 .073 .04 .073 .062 .14 .062 .165 .037 .165 .015 .148 .015 .148 .03 .138 .04|-|-|-
facet basin cold-nose O|.09 .11 .073 .04 .073 .062 .14 .062 .165 .037 .165 .015 .148 .015 .148 .03 .138 .04|-|-|-
facet basin hot-spout O|-|-.12 -.08 .035 .025 .075 .025 .075 .04 .14 .04 .165 .065 .075 .065 .075 .09 .035 .09|-|-
facet basin cold-spout O|-|.08 .12 .035 .025 .075 .025 .075 .04 .14 .04 .165 .065 .075 .065 .075 .09 .035 .09|.075 .125 .03 0 .08 0 .08 .025 .125 .025 .165 .065 .08 .065 .08 .115 .03 .115|-
facet basin hot-tap M|-|-|-.125 -.075 .03 0 .08 0 .08 .025 .125 .025 .165 .065 .08 .065 .08 .115 .03 .115|-
slab basin hot-post M|-|-|-|0 .115 .0175 -.1375 .0925 -.1375 .0925 -.0625 .0175 -.0625
slab basin cold-post O|-|-|-|0 .115 .0175 .0625 .0925 .0625 .0925 .1375 .0175 .1375
slab basin sealant O@vitreous-china|.015 .0275 0 -.27 .0125 -.27 .0125 .27 0 .27|-|-|-
slab pedestal foot D|0 .05 0 -.116 .095 -.116 .153 -.058 .153 .058 .095 .116 0 .116 0 .0825 .08 .0825 .1275 .035 .1275 -.035 .08 -.0825 0 -.0825|0 .06 0 -.116 .095 -.116 .153 -.058 .153 .058 .095 .116 0 .116 0 .07 .075 .07 .115 .03 .115 -.03 .075 -.07 0 -.07|-|-
slab pedestal shaft L|.05 .50 0 -.095 .085 -.095 .14 -.04 .14 .04 .085 .095 0 .095 0 .0825 .08 .0825 .1275 .035 .1275 -.035 .08 -.0825 0 -.0825|.06 .50 0 -.095 .085 -.095 .14 -.04 .14 .04 .085 .095 0 .095 0 .07 .075 .07 .115 .03 .115 -.03 .075 -.07 0 -.07|-|-
slab pedestal cradle-neck H|.50 .585 0 -.113 .101 -.113 .167 -.047 .167 .047 .101 .113 0 .113 0 .098 .095 .098 .152 .041 .152 -.041 .095 -.098 0 -.098|-|-|-
slab pedestal cradle-lip L|.585 .67 0 -.131 .117 -.131 .193 -.055 .193 .055 .117 .131 0 .131 0 .114 .11 .114 .176 .048 .176 -.048 .11 -.114 0 -.114|-|-|-
slab pedestal cradle H|-|.50 .67 0 -.131 .117 -.131 .193 -.055 .193 .055 .117 .131 0 .131 0 .10 .105 .10 .16 .045 .16 -.045 .105 -.10 0 -.10|.50 .67 0 -.131 .117 -.131 .193 -.055 .193 .055 .117 .131 0 .131|-
slab pedestal column D|-|-|0 .50 0 -.095 .085 -.095 .14 -.04 .14 .04 .085 .095 0 .095|-
slab pedestal pylon H|-|-|-|0 .67 0 -.115 .11 -.115 .17 -.055 .17 .055 .11 .115 0 .115
facet pedestal foot-chip L|-.118 -.108 .035 0 .065 .03 .08 .03 .092 .018 .092 0|-.12 -.10 .03 0 .07 .04 .09 .04 .105 .025 .105 0|-|-
slab trap bottle O|-.177 -.055 .036 -.0149 .036 .0149 .0149 .036 -.0149 .036 -.036 .0149 -.036 -.0149 -.0149 -.036 .0149 -.036|-.177 -.03 .036 -.0149 .036 .0149 .0149 .036 -.0149 .036 -.036 .0149 -.036 -.0149 -.0149 -.036 .0149 -.036|-.177 0 .036 -.0149 .036 .0149 .0149 .036 -.0149 .036 -.036 .0149 -.036 -.0149 -.0149 -.036 .0149 -.036|-.177 0 -.0625 -.0625 .0625 -.0625 .0625 .0625 -.0625 .0625
slab trap neck L@chrome-brass|-.055 -.025 .016 -.0066 .016 .0066 .0066 .016 -.0066 .016 -.016 .0066 -.016 -.0066 -.0066 -.016 .0066 -.016|-|-|-
slab trap union-nut C|-.025 0 .027 -.0112 .027 .0112 .0112 .027 -.0112 .027 -.027 .0112 -.027 -.0112 -.0112 -.027 .0112 -.027|-.03 0 .03 -.0124 .03 .0124 .0124 .03 -.0124 .03 -.03 .0124 -.03 -.0124 -.0124 -.03 .0124 -.03|-|-
cross trap outlet O|-.26 -.036 -.089 -.0066 -.089 .0066 -.0984 .016 -.1116 .016 -.121 .0066 -.121 -.0066 -.1116 -.016 -.0984 -.016|-.275 -.036 -.089 -.0066 -.089 .0066 -.0984 .016 -.1116 .016 -.121 .0066 -.121 -.0066 -.1116 -.016 -.0984 -.016|-.275 -.036 -.08 -.0104 -.08 .0104 -.0946 .025 -.1154 .025 -.13 .0104 -.13 -.0104 -.1154 -.025 -.0946 -.025|-
cross trap wall-flange C|-.275 -.26 -.07 -.0145 -.07 .0145 -.0905 .035 -.1195 .035 -.14 .0145 -.14 -.0145 -.1195 -.035 -.0905 -.035|-|-|-
""")
s.finish(
    ["A dismantled pedestal washbasin waits on a half pallet, its china rim reading as one cyan horseshoe of light around a dark well.",
     "Ein abgebautes Säulenwaschbecken wartet auf einer Halbpalette; der Keramikrand liest sich als zyanblaues Lichthufeisen um die dunkle Mulde.",
     "The faceted D of the rim over a belly stepped in octagonal tiers, two pillar taps on the ledge and the waisted pedestal standing taller beside it; hot is magenta.",
     "Das facettierte D des Randes über einem in Achtecken gestuften Bauch, zwei Standhähne auf der Ablage und daneben die höher stehende taillierte Säule; heiss ist magenta."],
    [["Bowl stepped in three octagonal tiers, rim curve cut to 45° facets, pedestal as U shell in four tiers; lime streak as holo plate, chipped foot as pale facet, old sealant as holo strip on the wall edge.",
      "Mulde in drei Achteckstufen, Randbogen als 45°-Facetten, Säule als U-Schale in vier Stufen; Kalkspur als Holo-Platte, abgeplatzter Fuss als helle Facette, alter Dichtstoff als Holo-Streifen an der Wandkante.",
      "Craze lines, plug and chain, tap shanks, overflow, pallet stringers and nails.",
      "Haarrisse, Stopfen mit Kette, Hahnschäfte, Überlauf, Palettenquerbretter und Nägel."],
     ["Pallet as three skids, three bearers and one deck; bowl in two tiers; each tap one bent spout under an octagonal head; pedestal wall and trap nut widened to 25 and 60 mm.",
      "Palette als drei Kufen, drei Klötze und ein Deck; Mulde in zwei Stufen; jeder Hahn ein geknickter Auslauf unter achteckigem Griff; Säulenwand und Überwurfmutter auf 25 und 60 mm verbreitert.",
      "Lime streak, sealant, waste flange, trap neck and wall flange, tap cross heads.",
      "Kalkspur, Dichtstoff, Ventilteller, Siphonhals und Wandrosette, Kreuzgriffe."],
     ["Pallet as deck on three bearers, battens merged into one spacer; rim, ledge and one belly module; taps as bent posts 50 mm wide, the hot one magenta; solid pedestal in column and cradle; trap tube widened to 50 mm.",
      "Palette als Deck auf drei Klötzen, Kanthölzer zu einem Abstandsblock; Rand, Ablage und ein Bauchmodul; Hähne als geknickte Pfosten von 50 mm, der heisse magenta; massive Säule aus Schaft und Schale; Siphonrohr auf 50 mm verbreitert.",
      "Well plate, waste, chocks, chipped foot, pallet skids.",
      "Muldenplatte, Ablauf, Keile, Abplatzung am Fuss, Palettenkufen."],
     ["Pallet and spacer as one stepped bed; rim widened to 75 mm as the full cyan band between tap posts and belly; tap posts 75 mm, trap bottle 125 mm, pedestal one prism.",
      "Palette und Abstandsblock als ein gestuftes Bett; Rand auf 75 mm verbreitert als volles Zyanband zwischen Hahnpfosten und Bauch; Hahnpfosten 75 mm, Siphonflasche 125 mm, Säule ein Prisma.",
      "Well, ledge, chocks, trap tube, pedestal flare, every trace but the unscrewed trap.",
      "Mulde, Ablage, Keile, Siphonrohr, Säulenausladung, alle Spuren ausser dem abgeschraubten Siphon."]])
fine_lines(s, {100: 0.12, 200: 0.08, 500: 0.04}, {500: 0.08})
paint_order(s)
