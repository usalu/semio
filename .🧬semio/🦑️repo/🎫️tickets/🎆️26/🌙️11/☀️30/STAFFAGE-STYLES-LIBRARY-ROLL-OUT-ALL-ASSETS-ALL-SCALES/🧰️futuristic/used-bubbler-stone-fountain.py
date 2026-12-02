"""🧊 A bright water bubble rises from a solitary granite boulder."""
from plant_studio import Plant
s=Plant("used-bubbler-stone-fountain","granite-boulder","water","🪑️objects")
s.cut("""
turn shaft shaft D@concrete|1 0 .70 .78 .71|1 0 .706 .78 .71|1 0 .713 .78 .71|1 0 .72 .78 .71
crystal slab support H@concrete|-.72 .72 -.20 -.018 -.72 .72 .042 .14|-.72 .72 -.20 -.015 -.72 .72 .052 .17|-.72 .72 -.20 -.011 -.72 .72 .066 .20|-.72 .72 -.20 -.004 -.72 .72 .082 .23
crystal basin basin D@granite-setts|-1 1 -.212 .00 -1 1 .224 .17|-1 1 -.217 .00 -1 1 .243 .19|-1 1 -.224 .00 -1 1 .268 .21|-1 1 -.235 .00 -1 1 .29 .24
turn stone rock H|.80 -.20 .194 .051 .337 .341 .451 .657 .35 .80 .080|.81 -.20 .194 .051 .337 .355 .451 .657 .35 .80 .080|.82 -.20 .194 .051 .337 .372 .451 .657 .35 .80 .080|.83 -.20 .194 .051 .337 .394 .451 .657 .35 .80 .080
turn bubble spout C|1 0 .042 .033 .033 .056 .012|1 0 .044 .034 .033 .056 .012|1 0 .048 .038 .033 .056 .012|1 0 .053 .048 .033 .075 .012
turn pump pump L@stainless|1 0 .072 .208 .077|1 0 .075 .208 .077|1 0 .08 .208 .077|1 0 .086 .208 .077
crystal lid hatch O@steel-galv|.214 .586 -.045 -.017 -.187 .187 .014 .14|.214 .586 -.048 -.017 -.187 .187 .019 .17|.214 .586 -.054 -.017 -.187 .187 .025 .20|.214 .586 -.065 -.017 -.187 .187 .033 .23
""")
s.finish(["A bright water bubble rises from a solitary granite boulder.","Eine helle Wasserblase steigt aus einem einzelnen Granitfindling.","The rock sits eccentrically over a broad basin and a buried pump chamber.","Der Stein sitzt außermittig über einem breiten Becken und einer versenkten Pumpenkammer."],[["Separate bubble and pump hatch","Wasserblase und Pumpendeckel","Gravel texture","Kiesstruktur"],["Faceted boulder over basin","Facettierter Stein über Becken","Limescale","Kalk"],["Bright source on stone","Helle Quelle auf Stein","Setts","Pflasterfugen"],["Low basin and raised rock","Flaches Becken und hoher Stein","Leaf litter","Laub"]])
