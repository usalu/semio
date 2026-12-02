"""🧊 Two A-frames carry a flat swing and a high-backed cradle swing."""
from plant_studio import Plant
s=Plant("used-double-swing","pine-weathered","steel-galvanised-weathered","🪑️objects")
s.cut("""
crystal surfacing field D@gravel-round-2-8|-1.05 1.05 -.150 .018 -1.67 1.67 .065 .15|-1.05 1.05 -.150 .018 -1.67 1.67 .08 .15|-1.05 1.05 -.150 .018 -1.67 1.67 .10 .15|-1.05 1.05 -.150 .018 -1.67 1.67 .13 .15
crystal beam lintel H|-.087 .087 2.306 2.50 -1.65 1.65 .021 .16|-.087 .087 2.306 2.486 -1.65 1.65 .026 .16|-.087 .087 2.306 2.486 -1.65 1.65 .031 .16|-.087 .087 2.306 2.486 -1.65 1.65 .043 .16
crystal seat-flat seat C@epdm-seat-black|-.085 .085 .40 .478 .355 .805 .014 .20|-.085 .085 .40 .478 .355 .805 .018 .20|-.085 .085 .40 .478 .355 .805 .024 .20|-.085 .085 .40 .478 .355 .805 .030 .20
crystal seat-cradle bucket O@epdm-cradle-faded|-.15 .15 .42 .505 -.802 -.357 .017 .18|-.15 .15 .42 .505 -.802 -.357 .022 .18|-.15 .15 .42 .505 -.802 -.357 .03 .18|-.15 .15 .42 .505 -.802 -.357 .038 .18
crystal seat-cradle bucket-back H@epdm-cradle-faded|-.143 -.103 .491 .939 -.796 -.363 .009 .18|-.143 -.103 .491 .939 -.796 -.363 .012 .18|-.143 -.103 .491 .939 -.796 -.363 .016 .18|-.143 -.103 .491 .939 -.796 -.363 .02 .18
crystal seat-cradle rail C@aluminium-core|.102 .144 .761 .817 -.796 -.36 .009 .18|.102 .144 .761 .817 -.796 -.36 .012 .18|.102 .144 .761 .817 -.796 -.36 .015 .18|.102 .144 .761 .817 -.796 -.36 .018 .18
sail leg-front fore-right H|-1.541 -1.459 .77 0 .875 0 .043 2.402 -.06 2.394|-1.541 -1.459 .77 0 .875 0 .043 2.402 -.06 2.394|-1.541 -1.459 .77 0 .875 0 .043 2.402 -.06 2.394|-1.541 -1.459 .77 0 .875 0 .043 2.402 -.06 2.394
sail leg-back rear-right L|-1.541 -1.459 -.882 0 -.781 0 .064 2.399 -.043 2.4|-1.541 -1.459 -.882 0 -.781 0 .064 2.399 -.043 2.4|-1.541 -1.459 -.882 0 -.781 0 .064 2.399 -.043 2.4|-1.541 -1.459 -.882 0 -.781 0 .064 2.399 -.043 2.4
crystal tie tie-right O|-.62 .62 .94 1.06 -1.555 -1.445 .014 .18|-.62 .62 .94 1.06 -1.555 -1.445 .018 .18|-.62 .62 .94 1.06 -1.555 -1.445 .023 .18|-.62 .62 .94 1.06 -1.555 -1.445 .030 .18
sail leg-front fore-left H|1.459 1.541 .77 0 .875 0 .043 2.402 -.06 2.394|1.459 1.541 .77 0 .875 0 .043 2.402 -.06 2.394|1.459 1.541 .77 0 .875 0 .043 2.402 -.06 2.394|1.459 1.541 .77 0 .875 0 .043 2.402 -.06 2.394
sail leg-back rear-left L|1.459 1.541 -.882 0 -.781 0 .064 2.399 -.043 2.4|1.459 1.541 -.882 0 -.781 0 .064 2.399 -.043 2.4|1.459 1.541 -.882 0 -.781 0 .064 2.399 -.043 2.4|1.459 1.541 -.882 0 -.781 0 .064 2.399 -.043 2.4
crystal tie tie-left O|-.62 .62 .94 1.06 1.445 1.555 .014 .18|-.62 .62 .94 1.06 1.445 1.555 .018 .18|-.62 .62 .94 1.06 1.445 1.555 .023 .18|-.62 .62 .94 1.06 1.445 1.555 .030 .18
beam chain-flat-l hanger-flat-l L@steel-chain-worn|.008 1.82 0.84 0.77 .012 .012 .010|.008 1.82 0.84 0.77 .015 .015 .012|.008 1.82 0.84 0.77 .018 .018 .017|.008 1.82 0.84 0.77 .022 .022 .021
beam chain-flat-r hanger-flat-r L@steel-chain-worn|.008 1.82 0.32 0.389 .012 .012 .010|.008 1.82 0.32 0.389 .015 .015 .012|.008 1.82 0.32 0.389 .018 .018 .017|.008 1.82 0.32 0.389 .022 .022 .021
beam chain-cradle-l hanger-cradle-l L@steel-chain-worn|.008 1.365 -0.32 -0.38 .012 .012 .010|.008 1.365 -0.32 -0.38 .015 .015 .012|.008 1.365 -0.32 -0.38 .018 .018 .017|.008 1.365 -0.32 -0.38 .022 .022 .021
beam chain-cradle-r hanger-cradle-r L@steel-chain-worn|.008 1.365 -0.84 -0.781 .012 .012 .010|.008 1.365 -0.84 -0.781 .015 .015 .012|.008 1.365 -0.84 -0.781 .018 .018 .017|.008 1.365 -0.84 -0.781 .022 .022 .021
""")
s.finish(["Two A-frames carry a flat swing and a high-backed cradle swing.","Zwei A-Böcke tragen ein flaches Schaukelbrett und einen Schaukelsitz mit hoher Lehne.","The paired chain drops distinguish the low plank from the toddler cradle.","Zwei Kettenpaare unterscheiden das niedrige Brett vom Kleinkindersitz."],[["Cradle rail and chains","Sitzbügel und Ketten","Chain links","Kettenglieder"],["Twin braces and seats","Doppelstreben und Sitze","Bolt heads","Bolzenköpfe"],["Four splayed legs","Vier gespreizte Beine","Timber checks","Holzrisse"],["Two suspended seats","Zwei Hängesitze","Gravel grains","Kieskörner"]])
