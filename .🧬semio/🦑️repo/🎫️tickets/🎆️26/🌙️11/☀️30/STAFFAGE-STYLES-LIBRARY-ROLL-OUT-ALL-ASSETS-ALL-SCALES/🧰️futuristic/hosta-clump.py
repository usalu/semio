"""🌿 Broad articulated foil leaves radiate from a compact hosta crown around one bright unfolding spear."""
from plant_studio import Plant
s=Plant("hosta-clump","hosta-petiole","hosta-blade")
s.cut("""
turn shoot-1 rosette D |1 0 .032 .064 .022|1 0 .035 .069 .024|1 0 .038 .074 .026|1 0 .042 .080 .029
turn petiole-01 first-shaft H |1 0 .014 .27 .010|1 0 .015 .272 .011|1 0 .017 .275 .013|1 0 .020 .28 .015
blade blade-01 low-east O |-.035 .028 .097 .125 .292 .013 .009|-.038 .031 .095 .126 .293 .016 .010|-.042 .034 .091 .127 .294 .019 .012|-.047 .038 .087 .128 .296 .023 .015
turn petiole-02 next-shaft H |1 0 .013 .24 .009|1 0 .014 .243 .010|1 0 .016 .246 .012|-
blade blade-02 next-east V |-.033 .025 .100 .118 .282 .014 .009|-.036 .028 .097 .119 .283 .017 .010|-.040 .031 .094 .120 .285 .020 .012|-
turn petiole-03 back-shaft H |1 0 .014 .265 .010|1 0 .015 .269 .011|1 0 .017 .273 .013|1 0 .020 .279 .015
blade blade-03 rear-leaf O |-.036 .027 .103 .126 .296 .013 .009|-.039 .030 .100 .127 .297 .016 .010|-.043 .034 .096 .128 .298 .019 .012|-.048 .038 .092 .129 .300 .024 .014
turn petiole-04 left-shaft H |1 0 .013 .243 .009|1 0 .015 .246 .011|1 0 .017 .251 .013|1 0 .020 .256 .015
blade blade-04 left-leaf V |-.034 .026 .101 .120 .285 .013 .009|-.037 .029 .098 .121 .286 .016 .010|-.041 .032 .094 .122 .288 .019 .012|-.046 .036 .090 .124 .290 .024 .015
turn petiole-05 outer-shaft H |1 0 .013 .230 .009|1 0 .015 .233 .011|1 0 .017 .238 .013|-
blade blade-05 outer-leaf O |-.035 .026 .103 .122 .290 .014 .009|-.038 .029 .100 .123 .291 .017 .010|-.042 .032 .096 .124 .293 .020 .012|-
turn petiole-06 west-shaft H |1 0 .014 .277 .010|1 0 .015 .281 .011|1 0 .017 .285 .013|1 0 .020 .291 .015
blade blade-06 west-leaf V |-.034 .026 .100 .121 .287 .014 .009|-.037 .029 .097 .122 .288 .017 .010|-.041 .032 .093 .123 .290 .020 .012|-.046 .036 .089 .125 .292 .024 .015
turn petiole-07 front-left-shaft H |1 0 .013 .239 .009|1 0 .015 .242 .011|1 0 .017 .247 .013|-
blade blade-07 front-left-leaf O |-.034 .025 .102 .118 .282 .013 .008|-.037 .028 .099 .119 .284 .016 .010|-.041 .031 .095 .121 .286 .019 .012|-
turn petiole-08 front-shaft H |1 0 .014 .265 .010|1 0 .015 .269 .011|1 0 .017 .274 .013|1 0 .020 .280 .015
blade blade-08 front-leaf O |-.036 .027 .104 .125 .296 .014 .009|-.039 .030 .101 .126 .297 .017 .010|-.043 .034 .097 .127 .299 .020 .012|-.048 .038 .093 .129 .301 .024 .015
turn petiole-09 return-shaft H |1 0 .014 .241 .009|1 0 .015 .245 .011|1 0 .017 .249 .013|-
blade blade-09 return-leaf V |-.034 .026 .100 .120 .285 .013 .009|-.037 .029 .097 .121 .286 .016 .010|-.041 .032 .094 .122 .288 .020 .012|-
turn petiole-10 near-shaft H |1 0 .013 .228 .009|1 0 .015 .232 .011|1 0 .017 .237 .013|1 0 .020 .242 .015
blade blade-10 near-leaf V |-.035 .026 .102 .122 .290 .013 .009|-.038 .029 .099 .123 .291 .016 .010|-.042 .033 .096 .124 .293 .019 .012|-.047 .037 .092 .126 .295 .024 .015
turn petiole-13 central-back H |1 0 .014 .334 .010|1 0 .016 .338 .012|1 0 .018 .344 .014|-
blade blade-13 inner-back O |-.037 .028 .108 .13 .303 .014 .010|-.040 .032 .105 .131 .304 .017 .011|-.045 .035 .101 .133 .306 .020 .013|-
turn petiole-15 central-west H |1 0 .014 .323 .010|1 0 .016 .328 .012|1 0 .018 .333 .014|-
blade blade-15 inner-west V |-.036 .027 .106 .128 .299 .013 .010|-.039 .030 .103 .129 .300 .016 .011|-.043 .034 .099 .131 .302 .020 .013|-
turn petiole-19 central-east H |1 0 .014 .320 .010|1 0 .016 .325 .012|1 0 .018 .331 .014|-
blade blade-19 inner-east O |-.036 .027 .104 .127 .298 .013 .010|-.039 .030 .101 .128 .299 .016 .011|-.043 .034 .097 .130 .301 .020 .013|-
turn petiole-20 inner-shaft H |1 0 .015 .416 .011|1 0 .017 .421 .013|1 0 .019 .427 .015|1 0 .022 .434 .017
blade blade-20 inner-point V |-.035 .025 .101 .119 .278 .012 .009|-.038 .028 .098 .120 .279 .015 .010|-.042 .032 .094 .122 .281 .019 .012|-.047 .036 .089 .125 .284 .024 .015
turn petiole-22 folded-stem H |1 0 .014 .446 .010|1 0 .016 .451 .012|1 0 .018 .457 .014|-
blade blade-22 folded-leaf O |-.034 .024 .097 .114 .269 .012 .009|-.037 .027 .094 .115 .270 .015 .010|-.041 .031 .090 .117 .272 .019 .012|-
turn petiole-23 folded-return H |1 0 .014 .407 .010|1 0 .016 .412 .012|1 0 .018 .418 .014|1 0 .021 .425 .017
blade blade-23 folded-foil V |-.035 .025 .100 .120 .280 .012 .009|-.038 .028 .097 .121 .281 .015 .010|-.042 .032 .093 .123 .283 .019 .012|-.047 .036 .089 .126 .285 .024 .015
turn petiole-25 spear-shaft H |1 0 .015 .454 .011|1 0 .017 .459 .013|1 0 .019 .465 .015|1 0 .022 .472 .018
blade blade-25 rolled-spear C |-.033 .023 .093 .113 .267 .012 .009|-.036 .026 .090 .114 .268 .015 .010|-.040 .030 .087 .116 .270 .018 .012|-.045 .035 .082 .119 .273 .022 .015
""")
s.finish(["Broad articulated foil leaves radiate from a compact hosta crown around one bright unfolding spear.","Breite gegliederte Folienblätter strahlen von einer kompakten Funkienkrone um eine helle sich öffnende Spitze aus.","Low outward leaves surround a taller cluster of folded inner blades.","Tiefe äußere Blätter umgeben eine höhere Gruppe gefalteter Innenblätter."],[["Separate outer petioles and folded inner spears.","Getrennte äußere Blattstiele und gefaltete Innenspitzen.","Individual veins.","Einzelne Adern."],["Angular leaf shoulders surround an open central fold.","Eckige Blattschultern umgeben eine offene Mittelfalte.","Minor blade ripples.","Feine Blattwellen."],["Thickened leaf edges show the jointed rosette.","Verdickte Blattränder zeigen die gegliederte Rosette.","Fine petiole ribs.","Feine Blattstielrippen."],["A reduced rosette encircles one illuminated spear in volume.","Eine reduzierte Rosette umgibt eine leuchtende Spitze im Volumen.","Small inner leaves and peripheral blades.","Kleine Innenblätter und äußere Blattplatten."]])
