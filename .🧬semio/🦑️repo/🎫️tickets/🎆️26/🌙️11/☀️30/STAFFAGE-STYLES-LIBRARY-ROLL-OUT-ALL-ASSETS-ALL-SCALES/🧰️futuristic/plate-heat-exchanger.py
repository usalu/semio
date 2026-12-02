"""🧊 Plate pack with diagonally opposed ports"""
from plant_studio import Plant
s=Plant("plate-heat-exchanger","galvanised-steel","aluminium-plate","🏗️machinery")
s.cut("""
crystal frame foot D|-.25 .25 0 .064 -.25 .25 .021 .13|-.25 .25 0 .064 -.25 .25 .021 .13|-.25 .25 0 .064 -.25 .25 .021 .13|-.25 .25 0 .064 -.25 .25 .021 .13
crystal frame cap L|-.25 .25 .56 .607 -.25 .25 .019 .13|-.25 .25 .56 .607 -.25 .25 .019 .13|-.25 .25 .56 .607 -.25 .25 .019 .13|-.25 .25 .56 .607 -.25 .25 .019 .13
crystal plates bank H|-.24 .24 .075 .555 -.233 .233 .037 .11|-.24 .24 .075 .555 -.233 .233 .044 .11|-.24 .24 .075 .555 -.233 .233 .05 .11|-.24 .24 .075 .555 -.233 .233 .06 .11
crystal ports feed C|-.31 -.226 .045 .132 -.113 -.018 .016 .14|-.31 -.226 .045 .132 -.113 -.018 .016 .14|-.31 -.226 .045 .132 -.113 -.018 .016 .14|-.31 -.226 .045 .132 -.113 -.018 .016 .14
crystal ports return O|.213 .31 .492 .585 .016 .115 .016 .14|.213 .31 .492 .585 .016 .115 .016 .14|.213 .31 .492 .585 .016 .115 .016 .14|.213 .31 .492 .585 .016 .115 .016 .14
crystal damper bypass L|-.21 .20 .60 .62 -.21 .21 .009 .14|-.21 .20 .60 .62 -.21 .21 .009 .14|-.21 .20 .60 .62 -.21 .21 .009 .14|-.21 .20 .60 .62 -.21 .21 .009 .14
crystal plates divider-0 L|-0.168 -0.154 .083 .548 -.242 .243 .007 .13|-0.168 -0.154 .083 .548 -.242 .243 .007 .13|-0.168 -0.154 .083 .548 -.242 .243 .007 .13|-0.168 -0.154 .083 .548 -.242 .243 .007 .13
crystal plates divider-1 L|-0.11 -0.096 .083 .548 -.242 .243 .007 .13|-0.11 -0.096 .083 .548 -.242 .243 .007 .13|-0.11 -0.096 .083 .548 -.242 .243 .007 .13|-0.11 -0.096 .083 .548 -.242 .243 .007 .13
crystal plates divider-2 L|-0.052 -0.038 .083 .548 -.242 .243 .007 .13|-0.052 -0.038 .083 .548 -.242 .243 .007 .13|-0.052 -0.038 .083 .548 -.242 .243 .007 .13|-0.052 -0.038 .083 .548 -.242 .243 .007 .13
crystal plates divider-3 L|0.006 0.020 .083 .548 -.242 .243 .007 .13|0.006 0.020 .083 .548 -.242 .243 .007 .13|0.006 0.020 .083 .548 -.242 .243 .007 .13|0.006 0.020 .083 .548 -.242 .243 .007 .13
crystal plates divider-4 L|0.064 0.078 .083 .548 -.242 .243 .007 .13|0.064 0.078 .083 .548 -.242 .243 .007 .13|0.064 0.078 .083 .548 -.242 .243 .007 .13|0.064 0.078 .083 .548 -.242 .243 .007 .13
crystal plates divider-5 L|0.122 0.136 .083 .548 -.242 .243 .007 .13|0.122 0.136 .083 .548 -.242 .243 .007 .13|0.122 0.136 .083 .548 -.242 .243 .007 .13|0.122 0.136 .083 .548 -.242 .243 .007 .13
crystal plates divider-6 L|0.18 0.194 .083 .548 -.242 .243 .007 .13|0.18 0.194 .083 .548 -.242 .243 .007 .13|0.18 0.194 .083 .548 -.242 .243 .007 .13|0.18 0.194 .083 .548 -.242 .243 .007 .13
""")
s.finish(["Plate pack with diagonally opposed ports","Plattenpaket mit diagonal versetzten Anschlüssen","A compact exchanger cassette sits between broad end shoes","Eine kompakte Tauscherkassette liegt zwischen breiten Endschuhen"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
