"""🧊 Through-wall heat recovery cartridge"""
from plant_studio import Plant
s=Plant("decentralised-hrv-fan","abs-plastic","ceramic-honeycomb","🔌️appliances")
s.cut("""
crystal plate wall-flange H|-.13 .13 -.13 .13 -.12 -.101 .018 .16|-.13 .13 -.13 .13 -.12 -.101 .022 .16|-.13 .13 -.13 .13 -.12 -.101 .03 .16|-.13 .13 -.13 .13 -.12 -.101 .038 .16
rim ring sleeve D|-.103 .12 .104 .083 16|-.103 .12 .104 .08 12|-.103 .12 .104 .077 8|-.103 .12 .104 .072 8
facet core recuperator L|-.037 .063 -.078 -.03 -.033 -.08 .035 -.08 .078 -.033 .078 .035 .033 .079 -.033 .079 -.078 .029|-.037 .063 -.078 -.03 -.033 -.08 .035 -.08 .078 -.033 .078 .035 .033 .079 -.033 .079 -.078 .029|-.037 .063 -.078 -.03 -.033 -.08 .035 -.08 .078 -.033 .078 .035 .033 .079 -.033 .079 -.078 .029|-.037 .063 -.078 -.03 -.033 -.08 .035 -.08 .078 -.033 .078 .035 .033 .079 -.033 .079 -.078 .029
facet rotor reversing-foil C|-.103 -.054 -.084 -.026 -.066 -.059 -.026 -.029 .066 .047 .067 .079 .021 .057|-.103 -.054 -.084 -.026 -.066 -.059 -.026 -.029 .066 .047 .067 .079 .021 .057|-.103 -.054 -.084 -.026 -.066 -.059 -.026 -.029 .066 .047 .067 .079 .021 .057|-.103 -.054 -.084 -.026 -.066 -.059 -.026 -.029 .066 .047 .067 .079 .021 .057
crystal rotor hub O|-.022 .022 -.021 .021 -.111 -.085 .006 .2|-.022 .022 -.021 .021 -.111 -.085 .007 .2|-.022 .022 -.021 .021 -.111 -.085 .008 .2|-.022 .022 -.021 .021 -.111 -.085 .009 .2
""")
s.finish(["Through-wall heat recovery cartridge","Wärmerückgewinnungspatrone für den Wandeinbau","Square indoor face and deep reverser sleeve","Quadratische Raumfront und tiefe Umkehrhülse"],[["Sixteen sleeve faces","Sechzehn Hülsenflächen","Core pores","Kernporen"],["Twelve sleeve faces","Zwölf Hülsenflächen","Indicator text","Anzeigetext"],["Eight broad sleeve faces","Acht breite Hülsenflächen","Clip hardware","Rastbeschläge"],["Thick rim around the rotor","Starker Rand um den Rotor","Fan markings","Rotorbeschriftung"]])
