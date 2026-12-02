"""🧊 Electric kick scooter with a swept mast"""
from plant_studio import Plant
s=Plant("electric-kick-scooter","anodised","plastic","🚜️vehicles")
s.cut("""
sail deck battery-deck H|-.075 .075 -.455 .109 -.369 .086 .246 .086 .416 .291 .397 .354 .329 .333 .196 .146 -.437 .149|-.075 .075 -.455 .109 -.369 .086 .246 .086 .416 .291 .397 .354 .329 .333 .196 .146 -.437 .149|-.075 .075 -.455 .109 -.369 .086 .246 .086 .416 .291 .397 .354 .329 .333 .196 .146 -.437 .149|-.075 .075 -.455 .109 -.369 .086 .246 .086 .416 .291 .397 .354 .329 .333 .196 .146 -.437 .149
sail deck tail-brake L|-.045 .045 -.55 .178 -.505 .226 -.398 .239 -.343 .205 -.442 .212 -.513 .173|-.045 .045 -.549 .178 -.505 .226 -.398 .239 -.343 .205 -.442 .212 -.513 .173|-|-
sail stem stem-blade H|-.025 .025 .351 .376 .416 .381 .316 1.079 .267 1.069|-.025 .025 .351 .376 .416 .381 .316 1.079 .267 1.069|-.025 .025 .351 .376 .416 .381 .316 1.079 .267 1.069|-.025 .025 .351 .376 .416 .381 .316 1.079 .267 1.069
crystal stem dashboard V|.263 .343 1.051 1.113 -.067 .067 .015 .2|.263 .343 1.051 1.113 -.067 .067 .018 .2|.263 .343 1.051 1.113 -.067 .067 .021 .2|.263 .343 1.051 1.113 -.067 .067 .025 .2
crystal stem grips C|.26 .326 1.065 1.103 -.215 .215 .015 .16|.26 .326 1.065 1.103 -.215 .215 .015 .16|.26 .326 1.065 1.103 -.215 .215 .015 .16|.26 .326 1.065 1.103 -.215 .215 .015 .16
sail fork fork-crown L|-.05 .05 .331 .354 .395 .384 .486 .121 .442 .091|-.05 .05 .331 .354 .395 .384 .486 .121 .442 .091|-.05 .05 .331 .354 .395 .384 .486 .121 .442 .091|-.05 .05 .331 .354 .395 .384 .486 .121 .442 .091
rim wheel-r drive-ring D@rubber|-.045 .045 .108 .051 12|-.045 .045 .108 .048 12|-.045 .045 .108 .039 8|-.045 .045 .108 .036 8
rim wheel-f guide-ring D@rubber|-.043 .043 .108 .054 12|-.043 .043 .108 .051 12|-.043 .043 .108 .043 8|-.043 .043 .108 .038 8
facet wheel-r hub O@motor-alloy|-.052 .052 -.052 -.025 -.018 -.054 .046 -.037 .054 .02 .012 .053 -.046 .03|-.052 .052 -.052 -.025 -.018 -.054 .046 -.037 .054 .02 .012 .053 -.046 .03|-.052 .052 -.052 -.025 -.018 -.054 .046 -.037 .054 .02 .012 .053 -.046 .03|-.052 .052 -.052 -.025 -.018 -.054 .046 -.037 .054 .02 .012 .053 -.046 .03
""")
s.finish(["Electric kick scooter with a swept mast","Elektro-Tretroller mit geneigtem Mast","Low battery blade beneath a tall illuminated yoke","Niedrige Akkuklinge unter hohem Leuchtlenker"],[["Split brake and drive hub","Getrennte Bremse und Antriebsnabe","Cable ties","Kabelhalter"],["Raised dash inset","Abgesetzter Instrumenteneinsatz","Axle nuts","Achsmuttern"],["Octagonal tyres and joined tail","Achteckige Reifen und verbundenes Heck","Brake lip","Bremslippe"],["Compact motor hub and solid deck","Kompakte Motornabe und massives Trittbrett","Rear guard","Hinterradschutz"]])
