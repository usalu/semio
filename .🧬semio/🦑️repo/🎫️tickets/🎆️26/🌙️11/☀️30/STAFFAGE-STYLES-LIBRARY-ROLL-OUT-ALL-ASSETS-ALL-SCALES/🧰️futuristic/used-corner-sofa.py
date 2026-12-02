"""🪑 A detached chaise and a two-seat body wait on separate moving blankets."""
from plant_studio import Plant
s=Plant("used-corner-sofa","fabric-worn","fabric-faded","🛋️furniture")
s.cut("""
crystal blanket-main mat-a V@moving-blanket|-.125 1.675 0 .008 -1.5 .50 .022 .14|-.125 1.675 0 .011 -1.5 .50 .028 .17|-.125 1.675 0 .016 -1.5 .50 .035 .20|-.125 1.675 0 .022 -1.5 .50 .045 .23
crystal blanket-chaise mat-b V@moving-blanket|1.825 2.725 0 .016 -1.475 .525 .018 .14|1.825 2.725 0 .019 -1.475 .525 .024 .17|1.825 2.725 0 .024 -1.475 .525 .031 .20|1.825 2.725 0 .030 -1.475 .525 .039 .23
crystal main main-base D|0 1.65 .008 .209 -.475 .475 .062 .13|0 1.65 .008 .213 -.475 .475 .073 .16|0 1.65 .008 .220 -.475 .475 .087 .19|0 1.65 .008 .23 -.475 .475 .106 .23
crystal chaise long-base D|1.8 2.75 .016 .217 -1.425 .475 .064 .13|1.8 2.75 .016 .221 -1.425 .475 .075 .16|1.8 2.75 .016 .228 -1.425 .475 .089 .19|1.8 2.75 .016 .238 -1.425 .475 .108 .23
crystal main left-arm H|0 .180 .133 .628 -.475 .475 .04 .14|0 .185 .129 .628 -.475 .475 .047 .17|0 .192 .12 .628 -.475 .475 .055 .20|0 .203 .109 .628 -.475 .475 .068 .23
crystal chaise right-arm H|2.57 2.75 .139 .636 -.48 .475 .04 .14|2.565 2.75 .135 .636 -.48 .475 .047 .17|2.558 2.75 .126 .636 -.48 .475 .055 .20|2.547 2.75 .115 .636 -.48 .475 .068 .23
crystal seat-1 pad-a L|.18 .911 .207 .348 -.475 .093 .047 .14|.18 .911 .202 .348 -.475 .093 .055 .17|.18 .911 .195 .348 -.475 .093 .066 .20|.18 .911 .185 .348 -.475 .093 .080 .23
crystal seat-2 pad-b L|.919 1.65 .207 .348 -.475 .093 .047 .14|.919 1.65 .202 .348 -.475 .093 .055 .17|.919 1.65 .195 .348 -.475 .093 .066 .20|.919 1.65 .185 .348 -.475 .093 .080 .23
crystal chaise-seat chaise-pad O|1.80 2.57 .216 .356 -1.425 .093 .054 .14|1.80 2.57 .211 .356 -1.425 .093 .064 .17|1.80 2.57 .204 .356 -1.425 .093 .077 .20|1.80 2.57 .194 .356 -1.425 .093 .093 .23
crystal back-1 crest-a H|.18 .911 .21 .759 .095 .355 .059 .14|.18 .911 .206 .757 .095 .355 .068 .17|.18 .911 .198 .753 .095 .355 .082 .20|.18 .911 .187 .759 .095 .355 .098 .23
crystal back-2 crest-b H|.919 1.65 .21 .759 .095 .355 .059 .14|.919 1.65 .206 .757 .095 .355 .068 .17|.919 1.65 .198 .753 .095 .355 .082 .20|.919 1.65 .187 .759 .095 .355 .098 .23
crystal chaise-back crest-c C|1.80 2.57 .216 .767 .095 .355 .059 .14|1.80 2.57 .211 .765 .095 .355 .068 .17|1.80 2.57 .203 .761 .095 .355 .082 .20|1.80 2.57 .192 .767 .095 .355 .098 .23
crystal tote foot-bag M@pp-woven|.67 .93 .008 .168 -1.07 -.93 .025 .15|.67 .93 .008 .168 -1.07 -.93 .031 .17|.67 .93 .008 .168 -1.07 -.93 .039 .20|.67 .93 .008 .168 -1.07 -.93 .047 .23
""")
s.finish(["A detached chaise and a two-seat body wait on separate moving blankets.","Eine abgenommene Récamiere und ein Zweisitzer stehen auf getrennten Umzugsdecken.","The chaise cushion reaches forward beyond the short cushions and the bag of feet.","Das lange Liegepolster ragt vor den kurzen Sitzen und dem Beutel mit Füßen hervor."],[["Separate chaise and feet tote","Getrennte Liege und Fußbeutel","Fabric wear","Stoffabrieb"],["Luminous chaise back","Leuchtende Liegelehne","Cushion piping","Polsterkeder"],["Main body with two cushions","Hauptkorpus mit zwei Polstern","Bag contents","Beutelinhalt"],["L-shaped group on two mats","L-Gruppe auf zwei Matten","Seam detail","Nahtdetails"]])
