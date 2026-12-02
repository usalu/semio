"""🧊 Tall equipment rack with split rear doors"""
from plant_studio import Plant
s=Plant("server-rack","rack-steel","mesh-steel","🔌️appliances")
s.cut("""
crystal frame top-cap H|-.3 .3 1.94 2 -.475 .475 .019 .16|-.3 .3 1.94 2 -.475 .475 .024 .16|-.3 .3 1.94 2 -.475 .475 .031 .16|-.3 .3 1.94 2 -.475 .475 .038 .16
crystal frame frame-left D|-.3 -.254 .07 1.95 -.475 .475 .013 .18|-.3 -.254 .07 1.95 -.475 .475 .013 .18|-.3 -.254 .07 1.95 -.475 .475 .013 .18|-.3 -.254 .07 1.95 -.475 .475 .013 .18
crystal frame frame-right D|.254 .3 .07 1.95 -.475 .475 .013 .18|.254 .3 .07 1.95 -.475 .475 .013 .18|.254 .3 .07 1.95 -.475 .475 .013 .18|.254 .3 .07 1.95 -.475 .475 .013 .18
crystal frame floor H|-.3 .3 .07 .13 -.475 .475 .016 .15|-.3 .3 .07 .13 -.475 .475 .016 .15|-.3 .3 .07 .13 -.475 .475 .016 .15|-.3 .3 .07 .13 -.475 .475 .016 .15
crystal feet feet D|-.277 .277 0 .071 -.45 .45 .019 .18|-.277 .277 0 .071 -.45 .45 .019 .18|-.277 .277 0 .071 -.45 .45 .019 .18|-.277 .277 0 .071 -.45 .45 .019 .18
crystal door front V|-.27 .27 .1 1.967 -.515 -.475 .023 .13|-.27 .27 .1 1.967 -.515 -.475 .029 .13|-.27 .27 .1 1.967 -.515 -.475 .033 .13|-.27 .27 .1 1.967 -.5 -.475 .04 .13
crystal rear-door-a back-l L|-.281 -.001 .1 1.967 .475 .503 .018 .12|-.281 -.001 .1 1.967 .475 .501 .018 .12|-.281 -.001 .1 1.967 .475 .508 .018 .12|-.281 -.001 .1 1.967 .475 .50 .018 .12
crystal rear-door-b back-r H|.001 .282 .1 1.967 .475 .503 .018 .12|.001 .282 .1 1.967 .475 .501 .018 .12|.001 .282 .1 1.967 .475 .508 .018 .12|.001 .282 .1 1.967 .475 .50 .018 .12
crystal equipment rack L@chassis|-.246 .247 .13 1.89 -.413 .36 .039 .15|-.246 .247 .13 1.89 -.413 .36 .039 .15|-.246 .247 .13 1.89 -.413 .36 .039 .15|-.246 .247 .13 1.89 -.413 .36 .039 .15
crystal equipment indicator C|-.196 .201 1.43 1.465 -.416 -.408 .008 .13|-.196 .201 1.43 1.465 -.416 -.408 .008 .13|-.196 .201 1.43 1.465 -.416 -.408 .008 .13|-.196 .201 1.43 1.465 -.416 -.408 .008 .13
crystal equipment lower-indicator O|-.196 .161 .77 .806 -.416 -.408 .008 .13|-.196 .161 .77 .806 -.416 -.408 .008 .13|-.196 .161 .77 .806 -.416 -.408 .008 .13|-
""")
s.finish(["Tall equipment rack with split rear doors","Hoher Serverschrank mit geteilter Rücktür","Mesh front between two full-height steel uprights","Gitterfront zwischen durchgehenden Stahlholmen"],[["Two status strips","Zwei Statusstreifen","Patch labels","Patchbeschriftungen"],["Split rear leaves","Geteilte Heckflügel","Vent perforations","Lüftungslöcher"],["Deeper panel facets","Tiefere Türfacetten","Unit numbering","Höheneinheiten"],["Single status strip","Einzelner Statusstreifen","Lower strip","Unterer Streifen"]])
