"""🌿 A potted fiddle-leaf fig stacks broad, folded glass leaves around a slender articulated stem."""
from plant_studio import Plant
s=Plant("fiddle-leaf-fig","ficus-wood","ficus-leaf")
s.cut("""
turn pot ceramic D@terracotta |1 0 .120 .042 .128 .24 .172 .29 .177|1 0 .124 .050 .132 .23 .174 .29 .18|1 0 .129 .064 .139 .22 .177 .29 .182|1 0 .136 .082 .145 .29 .185
turn pot rim C@terracotta |1 .252 .178 .276 .181|1 .244 .180 .275 .182|1 .235 .183 .276 .185|-
turn trunk-1 stem H |1 .22 .019 .73 .014|1 .21 .021 .74 .016|1 .20 .024 .75 .018|1 .18 .028 .77 .021
turn trunk-2 spine H |1 -.01 .015 .51 .011|1 -.02 .017 .52 .013|1 -.03 .019 .53 .015|1 -.045 .023 .55 .018
turn trunk-3 tip L |1 -.01 .012 .43 .008|1 -.02 .014 .44 .009|1 -.03 .016 .45 .011|1 -.04 .019 .47 .013
blade blade-01 low-east O |-.045 .013 .240 .118 .394 .020 .008|-.050 .015 .236 .121 .394 .024 .009|-.055 .018 .230 .125 .395 .029 .011|-.065 .022 .224 .130 .396 .035 .014
blade blade-02 low-west V |-.043 .013 .238 .119 .405 .020 .008|-.049 .016 .233 .122 .405 .024 .009|-.055 .019 .227 .126 .406 .028 .011|-.063 .023 .220 .132 .407 .035 .014
blade blade-04 low-forward O |-.042 .012 .209 .111 .382 .018 .008|-.048 .015 .204 .114 .382 .023 .009|-.054 .018 .199 .119 .383 .028 .011|-.062 .022 .193 .124 .383 .034 .014
blade blade-05 low-back V |-.041 .013 .220 .117 .375 .018 .008|-.047 .016 .214 .120 .376 .022 .009|-.054 .019 .208 .124 .377 .027 .011|-.062 .023 .200 .130 .378 .033 .014
blade blade-06 wide-right O |-.043 .014 .236 .122 .358 .018 .008|-.049 .017 .231 .125 .358 .023 .009|-.056 .020 .224 .129 .359 .028 .011|-.064 .024 .217 .135 .360 .034 .014
blade blade-08 rear-lip V |-.042 .012 .217 .111 .352 .018 .008|-.048 .015 .211 .114 .352 .023 .009|-.055 .018 .205 .118 .353 .028 .011|-
blade blade-09 forward-lip O |-.037 .012 .204 .105 .344 .017 .008|-.043 .015 .199 .109 .345 .022 .010|-.050 .018 .193 .114 .346 .027 .012|-
blade blade-11 right-mid O |-.039 .013 .203 .101 .325 .017 .007|-.046 .016 .197 .106 .326 .021 .009|-.053 .019 .191 .111 .327 .026 .011|-.061 .024 .183 .117 .328 .032 .014
blade blade-12 left-mid V |-.037 .012 .191 .099 .317 .017 .007|-.044 .015 .185 .104 .318 .021 .009|-.051 .019 .178 .110 .320 .026 .011|-.060 .023 .171 .116 .321 .032 .014
blade blade-14 front-mid O |-.033 .011 .176 .093 .301 .017 .007|-.039 .014 .170 .097 .302 .021 .009|-.046 .017 .164 .103 .303 .026 .011|-
blade blade-16 upper-east V |-.034 .010 .164 .088 .269 .015 .007|-.040 .013 .160 .092 .271 .019 .009|-.048 .017 .153 .098 .272 .024 .011|-
blade blade-17 upper-west O |-.030 .011 .160 .087 .265 .015 .007|-.037 .014 .154 .091 .266 .019 .009|-.045 .017 .148 .097 .268 .024 .011|-.054 .021 .140 .104 .269 .030 .014
blade blade-19 upper-front V |-.031 .010 .149 .081 .248 .014 .007|-.038 .013 .143 .085 .249 .018 .009|-.046 .016 .137 .090 .250 .023 .011|-.055 .020 .130 .096 .251 .029 .014
blade blade-21 top-east O |-.029 .010 .134 .074 .221 .013 .006|-.035 .013 .129 .078 .222 .017 .008|-.042 .016 .123 .083 .224 .022 .010|-
blade blade-22 top-west O |-.027 .010 .126 .068 .197 .013 .006|-.033 .013 .122 .073 .198 .017 .008|-.040 .016 .116 .078 .200 .022 .010|-.049 .020 .109 .085 .202 .028 .013
""")
s.finish(["A potted fiddle-leaf fig stacks broad, folded glass leaves around a slender articulated stem.","Eine Geigenfeige im Topf trägt breite gefaltete Glasblätter an einem schlanken gegliederten Stamm.","The darkest planter sits below an open lower stem; the largest lateral leaves sit halfway up the figure.","Das dunkle Pflanzgefäß sitzt unter einem freien unteren Stammabschnitt, die breitesten Seitenblätter stehen auf halber Höhe."],[["Separate blades and a narrow ceramic rim.","Einzelne Blattplatten und schmaler Keramikrand.","Minor leaf veins.","Feine Blattadern."],["The broad lower leaves overlap smaller upper paddles.","Breite untere Blätter überlagern kleinere obere Platten.","Petiole tips.","Blattstielspitzen."],["Larger facets articulate the three stem segments.","Größere Facetten gliedern die drei Stammabschnitte.","Fine blade ribs.","Feine Blattrippen."],["The pot and ten principal blades remain as an independent volume.","Topf und zehn Hauptblätter bleiben als eigenständiges Volumen erhalten.","Planter rim and interior paddles.","Topfrand und innere Blattplatten."]])
