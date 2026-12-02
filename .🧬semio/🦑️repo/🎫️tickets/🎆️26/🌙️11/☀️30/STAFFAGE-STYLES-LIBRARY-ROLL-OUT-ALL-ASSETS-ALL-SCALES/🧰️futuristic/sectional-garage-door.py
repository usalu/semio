"""🧊 Four articulated door shields"""
from plant_studio import Plant
s=Plant("sectional-garage-door","sandwich-skin","steel","🧱️components")
s.cut("""
crystal panel-1 panel-low D|-.059 .023 0 .495 -1.24 1.24 .025 .09|-.059 .023 0 .495 -1.24 1.24 .031 .09|-.059 .023 0 .495 -1.24 1.24 .04 .09|-.059 .023 0 .495 -1.24 1.24 .05 .09
crystal panel-2 panel-mid H|-.059 .023 .502 .995 -1.24 1.24 .026 .09|-.059 .023 .502 .995 -1.24 1.24 .033 .09|-.059 .023 .502 .995 -1.24 1.24 .04 .09|-.059 .023 .502 .995 -1.24 1.24 .05 .09
crystal panel-3 panel-upper H|-.059 .023 1.002 1.495 -1.24 1.24 .026 .09|-.059 .023 1.002 1.495 -1.24 1.24 .033 .09|-.059 .023 1.002 1.495 -1.24 1.24 .04 .09|-.059 .023 1.002 1.495 -1.24 1.24 .05 .09
crystal panel-4 panel-head L|-.059 .023 1.502 2 -1.24 1.24 .026 .09|-.059 .023 1.502 2 -1.24 1.24 .033 .09|-.059 .023 1.502 2 -1.24 1.24 .04 .09|-.059 .023 1.502 2 -1.24 1.24 .05 .09
crystal panel-4 vision V|-.068 -.05 1.65 1.85 -.94 .94 .015 .17|-.068 -.05 1.65 1.85 -.94 .94 .015 .17|-.068 -.05 1.65 1.85 -.94 .94 .015 .17|-.068 -.05 1.65 1.85 -.94 .94 .015 .17
crystal track guide-left D|-.075 -.016 0 2.85 -1.25 -1.19 .024 .1|-.075 -.016 0 2.85 -1.25 -1.19 .024 .1|-.075 -.016 0 2.85 -1.25 -1.19 .024 .1|-.075 -.016 0 2.85 -1.25 -1.19 .024 .1
crystal track guide-right D|-.075 -.016 0 2.85 1.19 1.25 .024 .1|-.075 -.016 0 2.85 1.19 1.25 .024 .1|-.075 -.016 0 2.85 1.19 1.25 .024 .1|-.075 -.016 0 2.85 1.19 1.25 .024 .1
crystal track return-left L|-.044 2.60 2.76 2.85 -1.25 -1.19 .043 .13|-.044 2.60 2.76 2.85 -1.25 -1.19 .043 .13|-.044 2.60 2.76 2.85 -1.25 -1.19 .043 .13|-.044 2.60 2.76 2.85 -1.25 -1.19 .043 .13
crystal track return-right L|-.044 2.60 2.76 2.85 1.19 1.25 .043 .13|-.044 2.60 2.76 2.85 1.19 1.25 .043 .13|-.044 2.60 2.76 2.85 1.19 1.25 .043 .13|-.044 2.60 2.76 2.85 1.19 1.25 .043 .13
crystal spring-shaft drum C|.008 .148 2.68 2.82 -1.19 1.19 .037 .12|.008 .148 2.68 2.82 -1.19 1.19 .037 .12|.008 .148 2.68 2.82 -1.19 1.19 .037 .12|.008 .148 2.68 2.82 -1.19 1.19 .037 .12
""")
s.finish(["Four articulated door shields","Vier gelenkige Torpanzer","Overhead tracks frame the folding sandwich leaves","Deckenführungen fassen die faltbaren Sandwichfelder"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
