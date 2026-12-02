"""🧊 Two-level cantilever stock rack"""
from plant_studio import Plant
s=Plant("used-steel-pipe-rack","rack-steel","black-steel","🧱️components")
s.cut("""
crystal rack foot-l D|-.12 1.10 0 .09 -2.16 -1.96 .032 .13|-.12 1.10 0 .09 -2.16 -1.96 .032 .13|-.12 1.10 0 .09 -2.16 -1.96 .032 .13|-.12 1.10 0 .09 -2.16 -1.96 .032 .13
crystal rack foot-r D|-.12 1.10 0 .09 1.96 2.16 .032 .13|-.12 1.10 0 .09 1.96 2.16 .032 .13|-.12 1.10 0 .09 1.96 2.16 .032 .13|-.12 1.10 0 .09 1.96 2.16 .032 .13
crystal rack post-l H|-.075 .063 .08 1.61 -2.13 -2.01 .032 .13|-.075 .063 .08 1.61 -2.13 -2.01 .035 .13|-.075 .063 .08 1.61 -2.13 -2.01 .04 .13|-.075 .063 .08 1.61 -2.13 -2.01 .05 .13
crystal rack post-r H|-.075 .063 .08 1.61 2.01 2.13 .032 .13|-.075 .063 .08 1.61 2.01 2.13 .035 .13|-.075 .063 .08 1.61 2.01 2.13 .04 .13|-.075 .063 .08 1.61 2.01 2.13 .05 .13
crystal rack arm-la L|0 .93 .46 .54 -2.12 -2.01 .026 .13|0 .93 .46 .54 -2.12 -2.01 .026 .13|0 .93 .46 .54 -2.12 -2.01 .026 .13|0 .93 .46 .54 -2.12 -2.01 .026 .13
crystal rack arm-ra L|0 .93 .46 .54 2.01 2.12 .026 .13|0 .93 .46 .54 2.01 2.12 .026 .13|0 .93 .46 .54 2.01 2.12 .026 .13|0 .93 .46 .54 2.01 2.12 .026 .13
crystal rack arm-lb L|0 .91 1.16 1.245 -2.12 -2.01 .026 .13|0 .91 1.16 1.245 -2.12 -2.01 .026 .13|0 .91 1.16 1.245 -2.12 -2.01 .026 .13|0 .91 1.16 1.245 -2.12 -2.01 .026 .13
crystal rack arm-rb L|0 .91 1.16 1.245 2.01 2.12 .026 .13|0 .91 1.16 1.245 2.01 2.12 .026 .13|0 .91 1.16 1.245 2.01 2.12 .026 .13|0 .91 1.16 1.245 2.01 2.12 .026 .13
crystal bundle low-one O|.199 .306 .54 .645 -3 3.025 .026 .16|.199 .306 .54 .645 -3 3.025 .026 .16|.199 .306 .54 .645 -3 3.025 .026 .16|.199 .306 .54 .645 -3 3.025 .026 .16
crystal bundle low-two H@black-steel|.315 .443 .545 .67 -3 3.02 .026 .16|.315 .443 .545 .67 -3 3.02 .026 .16|.315 .443 .545 .67 -3 3.02 .026 .16|.315 .443 .545 .67 -3 3.02 .026 .16
crystal stock upper-one H@black-steel|.193 .29 1.245 1.337 -3 3.038 .026 .15|.193 .29 1.245 1.337 -3 3.038 .026 .15|.193 .29 1.245 1.337 -3 3.038 .026 .15|.193 .29 1.245 1.337 -3 3.038 .026 .15
crystal stock upper-two C|.335 .441 1.245 1.335 -3 3.025 .025 .15|.335 .441 1.245 1.335 -3 3.025 .025 .15|.335 .441 1.245 1.335 -3 3.025 .025 .15|.335 .441 1.245 1.335 -3 3.025 .025 .15
crystal stock upper-three D@black-steel|.505 .607 1.245 1.337 -3 3.01 .025 .15|.505 .607 1.245 1.337 -3 3.01 .025 .15|.505 .607 1.245 1.337 -3 3.01 .025 .15|.505 .607 1.245 1.337 -3 3.01 .025 .15
""")
s.finish(["Two-level cantilever stock rack","Zweistufiges Kragarmregal","Long pipes extend beyond the two widely spaced feet","Lange Rohre ragen beidseits über die weit gestellten Füße hinaus"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
