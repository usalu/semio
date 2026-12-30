"""🚲 A 16-inch children's bicycle on stabilisers: octagonal tyres round cyan light rings, a holo chain case with its corner broken out, a tall riser bar with one new cyan grip.

See ../styles-brief.md and ../style-notes-futuristic.md.
"""
import sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️futuristic"))
from plant_studio import Plant
from fine_lines import fine_lines
from paint_order import paint_order

s = Plant("used-kids-bicycle", "painted-steel", "chromed-steel", "🪑️objects")
s.cut("""
sail frame head-tube D|-.017 .017 .2911 .4189 .3229 .4311 .2824 .5368 .2506 .5246|-|-|-
sail frame top-tube L|-.014 .014 .2703 .5204 .2807 .4944 -.0501 .3627 -.0605 .3887|-|-|-
sail frame down-tube H|-.016 .016 .289 .4593 .3086 .4341 .0098 .2024 -.0098 .2276|-|-|-
sail frame front-v H|-|-.016 .016 .2506 .5246 .2824 .5368 .3229 .4311 .2911 .4189 .0098 .2024 -.0098 .2276 .279 .4515 .2645 .4877 -.0501 .3627 -.0605 .3887 .2546 .5142|-.02 .02 .2431 .5217 .2899 .5397 .3304 .434 .30 .416 .0153 .1952 -.0153 .2348 .262 .45 .262 .475 -.046 .3525 -.0646 .3989|-
sail frame seat-tube H|-.014 .014 .0132 .2196 -.0649 .4465 -.0913 .4373 -.0132 .2104|-.016 .016 -.02 .195 .02 .195 .02 .228 -.0649 .4465 -.0913 .4373 -.02 .222|-.02 .02 -.025 .19 .025 .19 .025 .225 -.0592 .4484 -.097 .4354 -.025 .235|-
facet frame bb-shell D|-.034 .034 .02 .2067 .02 .2233 .0083 .235 -.0083 .235 -.02 .2233 -.02 .2067 -.0083 .195 .0083 .195|-|-|-
sail frame rear-fork-l D|.03 .044 -.012 .207 -.312 .194 -.309 .21 -.0663 .4001 -.0575 .3893 -.278 .2115 -.012 .223|.03 .045 -.012 .2025 -.315 .19 -.315 .215 -.07 .404 -.054 .385 -.268 .2165 -.012 .2275|.025 .049 -.012 .195 -.32 .182 -.32 .212 -.0745 .4103 -.0493 .3791 -.24 .225 -.012 .235|-
sail frame rear-fork-r D|-.044 -.03 -.012 .207 -.312 .194 -.309 .21 -.0663 .4001 -.0575 .3893 -.278 .2115 -.012 .223|-.045 -.03 -.012 .2025 -.315 .19 -.315 .215 -.07 .404 -.054 .385 -.268 .2165 -.012 .2275|-.049 -.025 -.012 .195 -.32 .182 -.32 .212 -.0745 .4103 -.0493 .3791 -.24 .225 -.012 .235|-
sail frame chain-case O@polypropylene|-.057 -.045 .0365 .127 .088 .1785 .088 .2515 .0365 .303 -.29 .267 -.331 .226 -.331 .204 -.318 .195 -.296 .184 -.288 .169 -.264 .161|-.058 -.045 .0365 .127 .088 .1785 .088 .2515 .0365 .303 -.29 .267 -.331 .226 -.331 .21 -.30 .19 -.29 .165 -.26 .158|-.064 -.049 .037 .127 .088 .178 .088 .252 .037 .303 -.29 .267 -.331 .226 -.331 .215 -.274 .158|-.075 -.0375 .03 .127 .09 .187 .09 .243 .03 .303 -.29 .267 -.331 .226 -.331 .21 -.28 .16
sail frame case-break M@polypropylene|-.059 -.057 -.331 .204 -.318 .195 -.296 .184 -.288 .169 -.264 .161 -.256 .168 -.28 .176 -.288 .191 -.312 .202 -.325 .211|-.078 -.058 -.331 .21 -.30 .19 -.29 .165 -.26 .158 -.25 .17 -.276 .176 -.284 .198 -.32 .222|-.079 -.064 -.331 .215 -.274 .158 -.253 .179 -.31 .236|-
sail frame paint-chip-down C@bare-steel|-.018 -.016 .109 .3065 .118 .30 .127 .3065 .118 .313|-|-|-
sail frame paint-chip-top C@bare-steel|-.016 -.014 .113 .4485 .12 .4435 .127 .4485 .12 .4535|-|-|-
sail frame stab-wheel-r L@soft-pvc|-.218 -.19 -.24 .0351 -.24 .0849 -.2751 .12 -.3249 .12 -.36 .0849 -.36 .0351 -.3249 0 -.2751 0|-.218 -.19 -.24 .0351 -.24 .0849 -.2751 .12 -.3249 .12 -.36 .0849 -.36 .0351 -.3249 0 -.2751 0|-.218 -.188 -.24 .0351 -.24 .0849 -.2751 .12 -.3249 .12 -.36 .0849 -.36 .0351 -.3249 0 -.2751 0|-.22 -.145 -.24 .0351 -.24 .0849 -.2751 .12 -.3249 .12 -.36 .0849 -.36 .0351 -.3249 0 -.2751 0
sail frame stab-wheel-l L@soft-pvc|.19 .218 -.24 .0351 -.24 .0849 -.2751 .12 -.3249 .12 -.36 .0849 -.36 .0351 -.3249 0 -.2751 0|.19 .218 -.24 .0351 -.24 .0849 -.2751 .12 -.3249 .12 -.36 .0849 -.36 .0351 -.3249 0 -.2751 0|.188 .218 -.24 .0351 -.24 .0849 -.2751 .12 -.3249 .12 -.36 .0849 -.36 .0351 -.3249 0 -.2751 0|.145 .22 -.24 .0351 -.24 .0849 -.2751 .12 -.3249 .12 -.36 .0849 -.36 .0351 -.3249 0 -.2751 0
sail frame frame-wedge H|-|-|-|-.0375 .0375 .232 .526 .277 .526 .315 .43 .04 .165 -.30 .165 -.34 .2025 -.30 .24 -.13 .46 -.05 .46 -.02 .375 .20 .47
turn stab-r strut-r O|1 0 .009 .2005 .009|1 0 .0125 .2005 .0125|1 0 .02 .2005 .02|1 0 .0375 .144 .0375
turn stab-l strut-l O|1 0 .009 .2005 .009|1 0 .0125 .2005 .0125|1 0 .02 .2005 .02|1 0 .0375 .144 .0375
facet steer steerer O|-.011 .011 0 -.011 0 .011 .241 .011 .241 -.051 .219 -.051 .219 -.011|-.0125 .0125 0 -.0125 0 .0125 .243 .0125 .243 -.051 .218 -.051 .218 -.0125|-.02 .02 0 -.02 0 .02 .245 .02 .245 -.055 .21 -.055 .21 -.02|-
cross steer fork-crown D@painted-steel|-.013 .013 -.013 -.06 .013 -.06 .013 .06 -.013 .06|-.0125 .0125 -.0125 -.0625 .0125 -.0625 .0125 .0625 -.0125 .0625|-|-
facet steer fork-blade-r L@painted-steel|-.06 -.04 .0014 -.0099 -.0014 .0099 -.2414 -.0251 -.2386 -.0449|-.0625 -.0375 .0018 -.0124 -.0018 .0124 -.2418 -.0226 -.2382 -.0474|-.065 -.02 .003 -.02 -.003 .02 -.243 -.015 -.237 -.055|-
facet steer fork-blade-l L@painted-steel|.04 .06 .0014 -.0099 -.0014 .0099 -.2414 -.0251 -.2386 -.0449|.0375 .0625 .0018 -.0124 -.0018 .0124 -.2418 -.0226 -.2382 -.0474|.02 .065 .003 -.02 -.003 .02 -.243 -.015 -.237 -.055|-
facet steer fork-plate D@painted-steel|-|-|-|-.0375 .0375 -.235 .0025 -.235 -.0725 0 -.0375 .30 -.0775 .37 -.0775 .37 -.0025 .30 -.0025 0 .0375
slab steer riser-bar O|-.051 -.029 .339 -.25 .339 -.136 .219 -.056 .219 .056 .339 .136 .339 .25 .361 .25 .361 .124 .241 .044 .241 -.044 .361 -.124 .361 -.25|-.0525 -.0275 .3375 -.25 .3375 -.137 .2175 -.057 .2175 .057 .3375 .137 .3375 .165 .3625 .165 .3625 .122 .2425 .042 .2425 -.042 .3625 -.122 .3625 -.25|-.06 -.02 .33 -.25 .33 -.14 .21 -.06 .21 .06 .33 .14 .33 .25 .37 .25 .37 .118 .25 .038 .25 -.038 .37 -.118 .37 -.25|-
cross steer handlebar H@chromed-steel|-|-|-|.295 .37 -.0775 -.25 -.0025 -.25 -.0025 .25 -.0775 .25
facet steer grip-r D@soft-pvc|-.25 -.155 .366 -.0466 .366 -.0334 .3566 -.024 .3434 -.024 .334 -.0334 .334 -.0466 .3434 -.056 .3566 -.056|-|-|-
facet steer grip-l C@soft-pvc|.165 .25 .369 -.0479 .369 -.0321 .3579 -.021 .3421 -.021 .331 -.0321 .331 -.0479 .3421 -.059 .3579 -.059|.165 .25 .371 -.0487 .371 -.0313 .3587 -.019 .3413 -.019 .329 -.0313 .329 -.0487 .3413 -.061 .3587 -.061|-|-
cross steer bell C|.361 .384 -.014 .1112 -.014 .1328 -.0292 .148 -.0508 .148 -.066 .1328 -.066 .1112 -.0508 .096 -.0292 .096|.3625 .385 -.014 .1112 -.014 .1328 -.0292 .148 -.0508 .148 -.066 .1328 -.066 .1112 -.0508 .096 -.0292 .096|.36 .385 -.01 .1096 -.01 .1344 -.0276 .152 -.0524 .152 -.07 .1344 -.07 .1096 -.0524 .092 -.0276 .092|-
facet steer brake-lever O|-.236 -.148 .33 -.09 .342 -.09 .348 -.062 .336 -.062|-|-|-
facet steer caliper L@chromed-steel|-.034 .034 -.078 -.014 -.078 -.028 .014 -.03 .014 -.01 -.006 -.01 -.006 -.014|-|-|-
facet wheel-f tyre-f-upper D@rubber|-.0235 .0235 .2025 0 .1432 .1432 0 .2025 -.1432 .1432 -.2025 0 -.178 0 -.1259 .1259 0 .178 .1259 .1259 .178 0|-.0235 .0235 .2025 0 .1432 .1432 0 .2025 -.1432 .1432 -.2025 0 -.178 0 -.1259 .1259 0 .178 .1259 .1259 .178 0|-|-
facet wheel-f tyre-f-lower D@rubber|-.0235 .0235 .2025 0 .1432 -.1432 0 -.2025 -.1432 -.1432 -.2025 0 -.178 0 -.1259 -.1259 0 -.178 .1259 -.1259 .178 0|-.0235 .0235 .2025 0 .1432 -.1432 0 -.2025 -.1432 -.1432 -.2025 0 -.178 0 -.1259 -.1259 0 -.178 .1259 -.1259 .178 0|-|-
facet wheel-f hub-f L@chromed-steel|-.045 .045 .02 -.0083 .02 .0083 .0083 .02 -.0083 .02 -.02 .0083 -.02 -.0083 -.0083 -.02 .0083 -.02|-.045 .045 .022 -.0091 .022 .0091 .0091 .022 -.0091 .022 -.022 .0091 -.022 -.0091 -.0091 -.022 .0091 -.022|-|-
facet wheel-f rotor-f O@spoke-wire|-.006 .006 -.146 -.03 0 -.008 .146 -.03 .146 .03 0 .008 -.146 .03|-|-|-
facet wheel-r tyre-r-upper D@rubber|-.0235 .0235 .2025 0 .1432 .1432 0 .2025 -.1432 .1432 -.2025 0 -.178 0 -.1259 .1259 0 .178 .1259 .1259 .178 0|-.0235 .0235 .2025 0 .1432 .1432 0 .2025 -.1432 .1432 -.2025 0 -.178 0 -.1259 .1259 0 .178 .1259 .1259 .178 0|-|-
facet wheel-r tyre-r-lower D@rubber|-.0235 .0235 .2025 0 .1432 -.1432 0 -.2025 -.1432 -.1432 -.2025 0 -.178 0 -.1259 -.1259 0 -.178 .1259 -.1259 .178 0|-.0235 .0235 .2025 0 .1432 -.1432 0 -.2025 -.1432 -.1432 -.2025 0 -.178 0 -.1259 -.1259 0 -.178 .1259 -.1259 .178 0|-|-
facet wheel-r hub-r L@chromed-steel|-.064 .064 .027 -.0112 .027 .0112 .0112 .027 -.0112 .027 -.027 .0112 -.027 -.0112 -.0112 -.027 .0112 -.027|-.064 .064 .027 -.0112 .027 .0112 .0112 .027 -.0112 .027 -.027 .0112 -.027 -.0112 -.0112 -.027 .0112 -.027|-|-
facet wheel-r rotor-r O@spoke-wire|-.006 .006 -.146 -.03 0 -.008 .146 -.03 .146 .03 0 .008 -.146 .03|-|-|-
facet crank crank-arm-r O|-.07 -.058 -.012 -.011 .106 -.009 .112 -.003 .112 .003 .106 .009 -.012 .011|-.073 -.058 -.0125 -.0125 .105 -.0125 .112 -.005 .112 .005 .105 .0125 -.0125 .0125|-.094 -.064 -.02 -.02 .115 -.02 .115 .02 -.02 .02|-
facet crank crank-arm-l O|.04 .052 .012 -.011 -.106 -.009 -.112 -.003 -.112 .003 -.106 .009 .012 .011|.04 .055 .0125 -.0125 -.105 -.0125 -.112 -.005 -.112 .005 -.105 .0125 .0125 .0125|.035 .065 .02 -.02 -.115 -.02 -.115 .02 .02 .02|-
facet crank pedal-bar D@chromed-steel|-|-|-|-.145 .127 .0375 -.0155 .0375 .0155 .0155 .0375 -.0155 .0375 -.0375 .0155 -.0375 -.0155 -.0155 -.0375 .0155 -.0375
facet pedal-r pedal-r L@polypropylene|-.04 .035 -.042 -.005 -.036 -.011 .036 -.011 .042 -.005 .042 .005 .036 .011 -.036 .011 -.042 .005|-.04 .032 -.042 -.0125 .042 -.0125 .042 .0125 -.042 .0125|-.04 .011 -.045 -.02 .045 -.02 .045 .02 -.045 .02|-
facet pedal-l pedal-l L@polypropylene|-.038 .037 -.042 -.005 -.036 -.011 .036 -.011 .042 -.005 .042 .005 .036 .011 -.036 .011 -.042 .005|-.035 .037 -.042 -.0125 .042 -.0125 .042 .0125 -.042 .0125|-.025 .037 -.045 -.02 .045 -.02 .045 .02 -.045 .02|-
turn seatpost seat-post O|1 -.04 .011 .045 .011|1 -.04 .0125 .057 .0125|1 -.04 .02 .057 .02|-
slab saddle saddle V@saddle-vinyl|0 .052 -.11 -.05 -.1 -.06 -.05 -.069 .04 -.036 .1 -.018 .11 -.008 .11 .008 .1 .018 .04 .036 -.05 .069 -.1 .06 -.11 .05|.008 .052 -.11 -.055 -.05 -.068 .11 -.015 .11 .015 -.05 .068 -.11 .055|.01 .05 -.11 -.055 -.05 -.064 .11 -.02 .11 .02 -.05 .064 -.11 .055|-
slab saddle saddle-tape O@cloth-tape|-.002 .054 -.088 -.066 -.06 -.0705 -.06 .0705 -.088 .066|.004 .056 -.09 -.066 -.06 -.071 -.06 .071 -.09 .066|-|-
facet saddle saddle-block V@saddle-vinyl|-|-|-|-.04 .04 -.095 -.027 .095 -.027 .095 .01 .06 .048 -.095 .048
""")
for sheet, outer, inner, half, material in zip(s.sheets, (.164, .164, .2025, .2025), (.146, .139, .1525, .1275), (.0125, .0125, .0235, .0375), ("chromed-steel", "chromed-steel", "rubber", "rubber")):
    sheet.ring("wheel-f", "light-ring-f", "cyan", (0, 0), outer, inner, -half, half, mat=material, role="body")
    sheet.ring("wheel-r", "light-ring-r", "cyan", (0, 0), outer, inner, -half, half, mat=material, role="body")
s.finish(
    ["A 16-inch children's bicycle stands on its stabilisers: octagonal tyres round two cyan light rings, the big holo chain case with its rear corner broken out.",
     "Ein 16-Zoll-Kinderfahrrad steht auf seinen Stützrädern: achteckige Reifen um zwei zyanblaue Lichtringe, der grosse Holo-Kettenkasten mit ausgebrochener hinterer Ecke.",
     "Small wheels under a tall M-shaped riser bar, a low sloping top tube, the closed chain case on the right and two stabiliser wheels splayed out from the rear axle.",
     "Kleine Räder unter einem hohen M-förmigen Lenker, ein tiefes, schräges Oberrohr, der geschlossene Kettenkasten rechts und zwei von der Hinterachse ausgestellte Stützräder."],
    [["Tubes as chamfer-free struts in three navy steps, each rear fork one V plate, tyres as two half octagons round a true light ring with hub and one rotor blade for the spokes, riser bar as one M plate; broken case corner as a jagged cut with a magenta edge, the replaced left grip thicker and cyan, saddle tape as holo band, two paint chips as cyan nodes.",
      "Rohre als fasenlose Streben in drei Marinestufen, jede Hinterbaugabel eine V-Platte, Reifen als zwei halbe Achtecke um einen echten Lichtring mit Nabe und einem Rotorblatt für die Speichen, Lenker als eine M-Platte; ausgebrochene Kastenecke als gezackter Schnitt mit Magentakante, der ersetzte linke Griff dicker und zyan, Sattelband als Holo-Band, zwei Lackabplatzer als Zyanknoten.",
      "Brake cable, saddle clamp, axles, crank spindle, two of four paint chips, scuff strokes and the crack on the chain case.",
      "Bremszug, Sattelkloben, Achsen, Tretlagerwelle, zwei von vier Lackabplatzern, Schürfstriche und der Riss am Kettenkasten."],
     ["Top tube, head tube and down tube as one V plate, seat tube with the bottom bracket as its foot; tubes, stays, struts, cranks and post widened to 25 mm; the right grip merged into the bar, the new left grip stays cyan; break edge 15 mm wide and 20 mm proud.",
      "Oberrohr, Steuerrohr und Unterrohr als eine V-Platte, Sitzrohr mit dem Tretlager als Fuss; Rohre, Streben, Stützen, Kurbeln und Sattelstütze auf 25 mm verbreitert; der rechte Griff im Lenker aufgegangen, der neue linke bleibt zyan; Bruchkante 15 mm breit und 20 mm vorstehend.",
      "Rotor blades, brake lever and caliper, paint chips, bottom bracket shell.",
      "Rotorblätter, Bremshebel und Bremszange, Lackabplatzer, Tretlagergehäuse."],
     ["Tyre and rim fused into one open cyan light ring of 50 mm; frame V, seat tube and steerer 40 to 50 mm, fork blades 45 mm deep without a crown, bar with both grips 40 mm; broken corner as one 45° facet with a magenta strip of 30 mm; bell as a 60 mm node.",
      "Reifen und Felge zu einem offenen zyanblauen Lichtring von 50 mm verschmolzen; Rahmen-V, Sitzrohr und Gabelschaft 40 bis 50 mm, Gabelscheiden 45 mm tief ohne Gabelkopf, Lenker mit beiden Griffen 40 mm; ausgebrochene Ecke als eine 45°-Facette mit Magentastreifen von 30 mm; Klingel als Knoten von 60 mm.",
      "Hubs, fork crown, saddle tape, the replaced grip as a part of its own.",
      "Naben, Gabelkopf, Sattelband, der ersetzte Griff als eigenes Teil."],
     ["Two cyan annuli of 75 mm for the wheels, one frame wedge, fork and steerer as one plate under a 75 mm bar, pedals and cranks as one octagonal bar, saddle block, struts of 75 mm; the chain case stays as a holo plate with the broken corner as a 50 mm facet.",
      "Zwei zyanblaue Ringe von 75 mm als Räder, ein Rahmenkeil, Gabel und Schaft als eine Platte unter einem 75-mm-Lenker, Pedale und Kurbeln als ein Achteckstab, Sattelblock, Streben von 75 mm; der Kettenkasten bleibt als Holo-Platte mit der ausgebrochenen Ecke als 50-mm-Facette.",
      "Seat post, bell, grips, single tubes and stays, magenta break edge.",
      "Sattelstütze, Klingel, Griffe, einzelne Rohre und Streben, magentafarbene Bruchkante."]])
fine_lines(s, {100: 0.12, 200: 0.09, 500: 0.04}, {500: 0.08})
paint_order(s)
