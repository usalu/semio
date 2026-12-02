"""🪑 A repaired park bench carries one bright replacement board above a slatted seat."""
from plant_studio import Plant
s=Plant("used-backrest-park-bench","cast-iron-painted","hardwood-greyed","🛋️furniture")
s.cut("""
crystal footing-r foot-r D@concrete-c20-25|0.01 0.23 -.4 .025 -.315 .363 .028 .15|0.01 0.23 -.4 .025 -.315 .363 .034 .17|0.01 0.23 -.4 .025 -.315 .363 .042 .20|0.01 0.23 -.4 .025 -.315 .363 .053 .23
beam end-r front-r H|.024 .441 -.337 -.174 .038 .045 .030|.024 .441 -.333 -.174 .039 .049 .034|.024 .441 -.327 -.174 .048 .056 .04|.024 .441 -.316 -.174 .059 .067 .049
beam end-r back-r H|.023 .838 .282 .241 .039 .032 .030|.023 .838 .278 .241 .043 .037 .034|.023 .838 .272 .241 .05 .042 .04|.023 .838 .260 .241 .061 .05 .049
crystal footing-l foot-l D@concrete-c20-25|1.57 1.79 -.4 .025 -.315 .363 .028 .15|1.57 1.79 -.4 .025 -.315 .363 .034 .17|1.57 1.79 -.4 .025 -.315 .363 .042 .20|1.57 1.79 -.4 .025 -.315 .363 .053 .23
beam end-l front-l H|.024 .441 -.337 -.174 .038 .045 .030|.024 .441 -.333 -.174 .039 .049 .034|.024 .441 -.327 -.174 .048 .056 .04|.024 .441 -.316 -.174 .059 .067 .049
beam end-l back-l H|.023 .838 .282 .241 .039 .032 .030|.023 .838 .278 .241 .043 .037 .034|.023 .838 .272 .241 .05 .042 .04|.023 .838 .260 .241 .061 .05 .049
crystal seat front O|0 1.8 .39 .463 -.295 -.156 .016 .13|0 1.8 .387 .463 -.295 -.156 .019 .16|0 1.8 .38 .463 -.295 -.156 .024 .19|0 1.8 .371 .463 -.295 -.156 .030 .22
crystal seat mid L@hardwood-greyed|0 1.8 .39 .459 -.148 -.015 .016 .13|0 1.8 .387 .459 -.148 -.015 .019 .16|0 1.8 .38 .459 -.148 -.015 .024 .19|0 1.8 .371 .459 -.148 -.015 .03 .22
crystal seat rear H@hardwood-greyed|0 1.8 .39 .462 -.007 .127 .016 .13|0 1.8 .387 .462 -.007 .127 .019 .16|0 1.8 .38 .462 -.007 .127 .024 .19|0 1.8 .371 .462 -.007 .127 .03 .22
crystal back-lower fresh C@robinia-fresh|0 1.8 .48 .617 .142 .213 .019 .15|0 1.8 .48 .617 .139 .213 .023 .17|0 1.8 .48 .617 .134 .213 .029 .20|0 1.8 .48 .617 .127 .213 .036 .23
crystal back-upper crest L@hardwood-greyed|0 1.8 .70 .837 .20 .272 .022 .15|0 1.8 .696 .837 .197 .272 .027 .17|0 1.8 .69 .836 .192 .272 .033 .20|0 1.8 .681 .835 .185 .272 .04 .23
""")
s.finish(["A repaired park bench carries one bright replacement board above a slatted seat.","Eine reparierte Parkbank trägt ein helles Ersatzbrett über einem Lattensitz.","Two iron standards rise from sunk concrete feet and carry the long back.","Zwei Eisenständer steigen aus versenkten Betonfüßen auf und tragen die lange Lehne."],[["Separate boards and exposed footing","Einzelbretter und sichtbares Fundament","Graffiti lettering","Graffitischrift"],["Fresh back board over older seat","Frisches Rückenbrett über altem Sitz","Screw heads","Schraubenköpfe"],["Two high standards and long boards","Zwei hohe Ständer und lange Bretter","Rust specks","Rostpunkte"],["Long luminous back over dark feet","Langer Leuchtrücken über dunklen Füßen","Wear marks","Abrieb"]])
