"""🧊 Three floating seat slats and two back rails link a pair of angular park-bench supports."""
from plant_studio import Plant
s=Plant("park-bench","steel-painted","oak-timber","🛋️furniture")
s.cut("""
beam end-left front-foot-left H |0 .413 -.268 -.175 .035 .041 .032|0 .416 -.264 -.173 .039 .045 .036|0 .421 -.255 -.170 .044 .050 .040|0 .429 -.247 -.166 .052 .057 .046
beam end-left rear-foot-left H |0 .427 .261 .158 .039 .045 .033|0 .431 .257 .155 .043 .048 .037|0 .438 .252 .151 .048 .053 .041|0 .447 .242 .146 .058 .060 .048
beam end-left upright-left L |.365 .838 .149 .261 .034 .026 .031|.360 .84 .146 .260 .038 .030 .035|.353 .842 .141 .257 .043 .035 .040|.345 .843 .135 .252 .049 .041 .046
beam end-right front-foot-right H |0 .413 -.268 -.175 .035 .041 .032|0 .416 -.264 -.173 .039 .045 .036|0 .421 -.255 -.170 .044 .050 .040|0 .429 -.247 -.166 .052 .057 .046
beam end-right rear-foot-right H |0 .427 .261 .158 .039 .045 .033|0 .431 .257 .155 .043 .048 .037|0 .438 .252 .151 .048 .053 .041|0 .447 .242 .146 .058 .060 .048
beam end-right upright-right L |.365 .838 .149 .261 .034 .026 .031|.360 .84 .146 .260 .038 .030 .035|.353 .842 .141 .257 .043 .035 .040|.345 .843 .135 .252 .049 .041 .046
crystal seat front-slat L@oak-timber |0 1.8 .39 .45 -.239 -.099 .018 .13|0 1.8 .386 .45 -.24 -.101 .021 .15|0 1.8 .380 .45 -.242 -.104 .026 .17|0 1.8 .37 .45 -.244 -.108 .031 .20
crystal seat middle-slat H@oak-timber |0 1.8 .39 .449 -.09 .049 .017 .13|0 1.8 .386 .449 -.091 .048 .02 .15|0 1.8 .38 .449 -.092 .046 .025 .17|0 1.8 .37 .449 -.093 .043 .03 .20
crystal seat rear-slat L@oak-timber |0 1.8 .39 .45 .059 .192 .018 .13|0 1.8 .386 .45 .060 .194 .021 .15|0 1.8 .38 .45 .061 .196 .026 .17|0 1.8 .37 .45 .062 .20 .031 .20
crystal backrest low-rail H@oak-timber |0 1.8 .503 .627 .177 .220 .016 .14|0 1.8 .499 .629 .174 .222 .019 .16|0 1.8 .494 .632 .17 .226 .023 .18|0 1.8 .487 .637 .164 .231 .028 .21
crystal backrest upper-rail O |0 1.8 .684 .847 .202 .265 .023 .15|0 1.8 .681 .848 .200 .267 .025 .17|0 1.8 .677 .848 .197 .269 .029 .19|0 1.8 .671 .847 .193 .273 .034 .22
""")
s.finish(["Three floating seat slats and two back rails link a pair of angular park-bench supports.","Drei schwebende Sitzlatten und zwei Rückenriegel verbinden zwei kantige Bankgestelle.","The long seat spans two open trestles with a high back along one edge.","Die lange Sitzfläche überspannt zwei offene Böcke mit hoher Lehne an einer Kante."],[["Separate slats and swept legs","Getrennte Latten und geschwungene Beine","Fixing screws","Befestigungsschrauben"],["Open end trestles and two rails","Offene Endböcke und zwei Riegel","Grain","Maserung"],["Long slats with bright back edge","Lange Latten mit heller Rückenkante","Welds","Schweißnähte"],["Open base under the long seat","Offenes Gestell unter langem Sitz","Slat hardware","Lattenbeschläge"]])
