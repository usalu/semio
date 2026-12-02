"""🪑 Three separate cushions float between a sofa’s deep end blocks."""
from plant_studio import Plant
s=Plant("three-seat-sofa","birch-plywood","upholstery-fabric","🛋️furniture")
s.cut("""
crystal frame plinth D|.093 1.907 0 .204 -.371 .395 .046 .15|.095 1.905 0 .211 -.375 .395 .053 .17|.098 1.902 0 .222 -.380 .395 .062 .20|.103 1.897 0 .238 -.385 .395 .076 .23
crystal frame deck H|.10 1.90 .137 .238 -.438 .447 .040 .12|.10 1.90 .13 .238 -.438 .447 .048 .14|.10 1.90 .121 .238 -.438 .447 .061 .17|.10 1.90 .108 .238 -.438 .447 .077 .21
crystal frame spine C|.10 1.90 .215 .85 .367 .45 .031 .15|.10 1.90 .207 .85 .361 .45 .038 .17|.10 1.90 .198 .85 .35 .45 .049 .20|.10 1.90 .184 .85 .336 .45 .062 .24
crystal arm-left left-arm H|0 .2 .101 .62 -.45 .45 .055 .14|0 .2 .098 .62 -.45 .45 .065 .17|0 .2 .092 .62 -.45 .45 .078 .20|0 .2 .086 .62 -.45 .45 .090 .23
crystal arm-right right-arm H|1.8 2 .101 .62 -.45 .45 .055 .14|1.8 2 .098 .62 -.45 .45 .065 .17|1.8 2 .092 .62 -.45 .45 .078 .20|1.8 2 .086 .62 -.45 .45 .090 .23
crystal seat-1/frame seat-pad-1 L|0.201 0.725 .234 .44 -.43 .139 .054 .13|0.201 0.725 .230 .44 -.43 .139 .061 .16|0.201 0.725 .223 .44 -.43 .139 .073 .19|0.201 0.725 .211 .44 -.43 .139 .089 .23
crystal back-1/frame back-pad-1 O|0.201 0.725 .31 .796 .145 .37 .065 .14|0.201 0.725 .305 .798 .143 .37 .074 .16|0.201 0.725 .297 .8 .139 .37 .087 .19|0.201 0.725 .283 .803 .132 .37 .102 .23
crystal seat-2/frame seat-pad-2 L|0.741 1.259 .234 .44 -.43 .139 .054 .13|0.741 1.259 .230 .44 -.43 .139 .061 .16|0.741 1.259 .223 .44 -.43 .139 .073 .19|0.741 1.259 .211 .44 -.43 .139 .089 .23
crystal back-2/frame back-pad-2 O|0.741 1.259 .31 .796 .145 .37 .065 .14|0.741 1.259 .305 .798 .143 .37 .074 .16|0.741 1.259 .297 .8 .139 .37 .087 .19|0.741 1.259 .283 .803 .132 .37 .102 .23
crystal seat-3/frame seat-pad-3 L|1.275 1.799 .234 .44 -.43 .139 .054 .13|1.275 1.799 .230 .44 -.43 .139 .061 .16|1.275 1.799 .223 .44 -.43 .139 .073 .19|1.275 1.799 .211 .44 -.43 .139 .089 .23
crystal back-3/frame back-pad-3 O|1.275 1.799 .31 .796 .145 .37 .065 .14|1.275 1.799 .305 .798 .143 .37 .074 .16|1.275 1.799 .297 .8 .139 .37 .087 .19|1.275 1.799 .283 .803 .132 .37 .102 .23
""")
s.finish(["Three separate cushions float between a sofa’s deep end blocks.","Drei einzelne Polster schweben zwischen tiefen Sofawangen.","The long shell holds three equal seat bays below a narrow luminous spine.","Die lange Schale trägt drei gleich breite Sitze unter einem schmalen Leuchtrücken."],[["Faceted seat and back pads","Facettierte Sitz- und Rückenpolster","Stitching","Nähte"],["Separated cushion bays","Getrennte Polsterfelder","Fabric weave","Stoffstruktur"],["Deep ends and cyan spine","Tiefe Wangen und cyanfarbener Rücken","Seams","Fugen"],["Three broad seat plates","Drei breite Sitzplatten","Piping","Keder"]])
