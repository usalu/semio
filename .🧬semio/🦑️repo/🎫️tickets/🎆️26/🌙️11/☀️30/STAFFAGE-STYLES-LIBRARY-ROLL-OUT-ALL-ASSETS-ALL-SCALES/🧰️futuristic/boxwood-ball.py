"""🌿 A clipped boxwood becomes a low faceted orb split by a cyan equatorial ring."""
from plant_studio import Plant
s=Plant("boxwood-ball","box-bark","box-leaf")
s.cut("""
turn stem pedestal D |1 0 .065 .025 .083 .055 .063 .20 .035|1 -.005 .069 .034 .084 .20 .038|1 0 .074 .043 .085 .20 .042|-
turn crown verdigris-base V |1 -.049 .19 .005 .26 .110 .345 .227 .392|1 -.048 .195 .015 .273 .118 .348 .230 .391|1 -.052 .205 .022 .281 .143 .36 .235 .397|1 -.119 .050 -.057 .198 .110 .348 .239 .4
turn crown clipped-dome O |1 .229 .393 .324 .4 .432 .38 .54 .32 .622 .225 .675 .091|1 .231 .392 .330 .395 .474 .36 .586 .27 .674 .095|1 .236 .398 .341 .40 .503 .35 .603 .255 .680 .101|1 .24 .40 .36 .40 .530 .341 .622 .221 .680 .106
turn crown equatorial-ring C |1 .212 .389 .220 .399 .240 .399 .246 .394|1 .207 .385 .218 .396 .244 .396 .254 .390|1 .202 .385 .217 .401 .250 .401 .262 .391|1 .192 .384 .214 .402 .262 .402 .282 .391
sail crown glint M |-.311 -.303 -.15 .55 -.12 .59 -.065 .60 -.095 .558|-.316 -.305 -.156 .545 -.119 .598 -.055 .604 -.093 .553|-|-
slab root-plate bed D |0 .022 0 -.19 .11 -.30 .49 -.30 .60 -.19 .60 .19 .49 .30 .11 .30 0 .19|0 .026 0 -.17 .13 -.30 .47 -.30 .60 -.17 .60 .17 .47 .30 .13 .30 0 .17|0 .030 0 -.15 .15 -.30 .45 -.30 .60 -.15 .60 .15 .45 .30 .15 .30 0 .15|-
""")
s.finish(["A clipped boxwood becomes a low faceted orb split by a cyan equatorial ring.","Ein geschnittener Buchsbaum wird zu einer niedrigen Facettenkugel mit cyanfarbenem Äquatorring.","The dome bulges at mid-height and closes over a short pedestal.","Die Kuppel wölbt sich auf halber Höhe und schließt über einem kurzen Sockel."],[["Separate pedestal and small magenta facet.","Getrennter Sockel und kleine magentafarbene Facette.","Individual leaves.","Einzelblätter."],["The equatorial ring follows the clipped profile.","Der Äquatorring folgt dem Schnittprofil.","Leaf stems.","Blattstiele."],["Broad facets enclose the clipped ball.","Breite Facetten umschließen die Schnittkugel.","Small facet glint.","Kleiner Facettenglanz."],["The base docks into the ball below the light ring.","Die Basis geht unter dem Leuchtring in die Kugel über.","Separate pedestal and soil bed.","Separater Sockel und Bodenbett."]])
