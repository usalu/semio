"""🧊 Frameless glass rail in a continuous shoe"""
from plant_studio import Plant
s=Plant("glass-balustrade","steel","glass","🧱️components")
s.cut("""
crystal shoe base-channel D|-.15 .15 0 .091 -1 1 .017 .14|-.15 .15 0 .091 -1 1 .022 .14|-.15 .15 0 .091 -1 1 .026 .14|-.15 .15 0 .091 -1 1 .031 .14
crystal shoe clamp L|-.054 .054 .067 .125 -.996 .996 .013 .18|-.054 .054 .067 .125 -.996 .996 .013 .18|-.054 .054 .067 .125 -.996 .996 .013 .18|-.054 .054 .067 .125 -.996 .996 .013 .18
crystal panel laminate V|-.017 .017 .025 1.10 -1 1 .011 .17|-.017 .017 .025 1.10 -1 1 .014 .17|-.017 .017 .025 1.10 -1 1 .018 .17|-.017 .017 .025 1.10 -1 1 .022 .17
crystal panel edge C|-.021 .021 1.073 1.10 -1 1 .006 .15|-.021 .021 1.073 1.10 -1 1 .006 .15|-.021 .021 1.073 1.10 -1 1 .006 .15|-.021 .021 1.073 1.10 -1 1 .006 .15
""")
s.finish(["Frameless glass rail in a continuous shoe","Rahmenloses Glasgeländer im durchgehenden Schuh","Thin laminated sheet seated in a wide anchor channel","Dünne Verbundscheibe in breitem Verankerungskanal"],[["Layered shoe","Geschichteter Schuh","Anchor nuts","Ankermuttern"],["Inset glass edge","Eingesetzte Glaskante","Seal lips","Dichtungslippen"],["Deeper glass facet","Tiefere Glasfase","Fastener heads","Schraubenköpfe"],["Heavy mounting base","Kräftiger Sockel","Joint marks","Fugenmarken"]])
