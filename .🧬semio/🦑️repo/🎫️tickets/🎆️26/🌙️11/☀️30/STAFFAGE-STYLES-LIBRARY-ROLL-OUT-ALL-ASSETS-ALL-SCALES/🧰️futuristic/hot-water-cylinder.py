"""🧊 Four-zone hot water cylinder"""
from plant_studio import Plant
s=Plant("hot-water-cylinder","foam-jacket","cap-plastic","🔌️appliances")
s.cut("""
crystal base plinth D|-.25 .25 0 .065 -.245 .245 .019 .23|-.25 .25 0 .065 -.245 .245 .019 .23|-.25 .25 0 .065 -.245 .245 .019 .23|-.25 .25 0 .065 -.245 .245 .019 .23
crystal zone-4 cold-zone H|-.30 .30 .06 .39 -.30 .30 .075 .25|-.30 .30 .06 .39 -.3 .3 .084 .25|-.30 .30 .06 .39 -.292 .292 .092 .25|-.30 .30 .06 .39 -.3 .3 .103 .25
crystal zone-3 middle-low D|-.30 .30 .39 .72 -.30 .30 .075 .25|-.30 .30 .39 .72 -.3 .3 .084 .25|-.30 .30 .39 .72 -.292 .292 .092 .25|-.30 .30 .39 .72 -.3 .3 .103 .25
crystal zone-2 middle-high H|-.30 .30 .72 1.05 -.30 .30 .075 .25|-.30 .30 .72 1.05 -.3 .3 .084 .25|-.30 .30 .72 1.05 -.292 .292 .092 .25|-.30 .30 .72 1.05 -.3 .3 .103 .25
crystal zone-1 upper-zone L|-.30 .30 1.05 1.38 -.30 .30 .075 .25|-.30 .30 1.05 1.38 -.3 .3 .084 .25|-.30 .30 1.05 1.38 -.292 .292 .092 .25|-.30 .30 1.05 1.38 -.3 .3 .103 .25
crystal cap cap D|-.30 .30 1.38 1.48 -.30 .30 .045 .23|-.30 .30 1.38 1.48 -.3 .3 .045 .23|-.30 .30 1.38 1.48 -.292 .292 .045 .23|-.30 .30 1.38 1.48 -.3 .3 .045 .23
crystal zone-2 indicator O@window-glass|-.041 .041 .803 .972 -.31 -.284 .015 .17|-.041 .041 .803 .972 -.31 -.284 .015 .17|-.041 .041 .803 .972 -.292 -.284 .015 .17|-.041 .041 .803 .972 -.3 -.284 .015 .17
crystal connections top-connection C@brass|.277 .33 1.251 1.308 -.023 .029 .012 .17|.277 .33 1.251 1.308 -.023 .029 .012 .17|.277 .33 1.251 1.308 -.023 .029 .012 .17|.277 .33 1.251 1.308 -.023 .029 .012 .17
crystal connections lower-connection C@brass|-.33 -.274 .157 .221 -.024 .031 .012 .17|-.33 -.274 .157 .221 -.024 .031 .012 .17|-.33 -.274 .157 .221 -.024 .031 .012 .17|-.33 -.274 .157 .221 -.024 .031 .012 .17
""")
s.finish(["Four-zone hot water cylinder","Warmwasserspeicher mit vier Zonen","Four stacked jacket courses rise from a recessed plinth","Vier übereinanderliegende Mantelringe über einem eingezogenen Sockel"],[["Inset charge indicator","Eingesetzte Ladeanzeige","Connection threads","Anschlussgewinde"],["Segmented tank jacket","Segmentierter Speichermantel","Label plate","Typenschild"],["Narrower body depth","Schmalere Manteltiefe","Thermometer marks","Thermometermarken"],["Deep octagonal jacket","Tiefer achteckiger Mantel","Fine seams","Feine Nähte"]])
