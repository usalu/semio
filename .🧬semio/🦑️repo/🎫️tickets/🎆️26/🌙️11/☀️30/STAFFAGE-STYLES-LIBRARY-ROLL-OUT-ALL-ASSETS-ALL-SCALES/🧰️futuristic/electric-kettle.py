"""🧊 Angular electric kettle with a folded loop handle"""
from plant_studio import Plant
s=Plant("electric-kettle","stainless","pp-plastic","🔌️appliances")
s.cut("""
crystal base power-base D|-.09 .103 .0 .03 -.09 .09 .015 .21|-.09 .103 .0 .03 -.09 .09 .018 .21|-.09 .103 .0 .03 -.09 .09 .022 .21|-.09 .103 .0 .03 -.09 .09 .026 .21
crystal body vessel H|-.075 .075 .03 .205 -.075 .075 .03 .22|-.075 .075 .03 .205 -.075 .075 .034 .22|-.075 .075 .03 .205 -.075 .075 .038 .22|-.075 .075 .03 .205 -.075 .075 .041 .22
sail body pour-beak L|-.03 .03 -.060 .145 -.097 .19 -.094 .207 -.061 .191|-.03 .03 -.060 .145 -.098 .19 -.094 .207 -.061 .191|-.03 .03 -.060 .145 -.099 .19 -.094 .207 -.061 .191|-.03 .03 -.060 .145 -.110 .19 -.094 .207 -.061 .191
sail handle handle D|-.018 .018 .061 .191 .08 .218 .116 .212 .13 .181 .122 .077 .097 .042 .076 .041 .084 .077 .104 .097 .109 .17 .097 .19|-.018 .018 .061 .191 .08 .218 .116 .212 .13 .181 .122 .077 .097 .042 .076 .041 .084 .077 .104 .097 .109 .17 .097 .19|-.018 .018 .061 .191 .08 .218 .116 .212 .131 .181 .122 .077 .097 .042 .076 .041 .084 .077 .104 .097 .109 .17 .097 .19|-.018 .018 .061 .191 .08 .218 .116 .212 .122 .181 .122 .077 .097 .042 .076 .041 .084 .077 .104 .097 .109 .17 .097 .19
crystal lid lid L|-.066 .070 .195 .223 -.065 .065 .009 .17|-.066 .070 .195 .219 -.065 .065 .011 .17|-.066 .070 .195 .23 -.065 .065 .013 .17|-.066 .070 .195 .231 -.065 .065 .015 .17
crystal water fill O|-.063 .063 .042 .102 -.069 .069 .018 .22|-.063 .063 .042 .102 -.069 .069 .018 .22|-.063 .063 .042 .102 -.069 .069 .018 .22|-.063 .063 .042 .102 -.069 .069 .018 .22
crystal switch toggle C|.117 .133 .076 .1 -.009 .009 .003 .16|.117 .133 .076 .1 -.009 .009 .003 .16|.117 .131 .076 .1 -.009 .009 .003 .16|.117 .122 .076 .1 -.009 .009 .003 .16
""")
s.finish(["Angular electric kettle with a folded loop handle","Kantiger Wasserkocher mit gefaltetem Bügelgriff","Projecting spout opposes a deep insulated handle","Vorstehender Ausguss gegenüber einem tiefen Isoliergriff"],[["Layered hinged lid","Geschichteter Klappdeckel","Scale markings","Füllmarkierungen"],["Low cover and power foot","Flacher Deckel und Sockel","Hinge pin","Scharnierstift"],["Raised cover and wider spout","Erhöhter Deckel und breiterer Ausguss","Foot joint","Sockelfuge"],["Compact loop and extended spout","Kompakter Bügel und langer Ausguss","Switch texture","Schalterstruktur"]])
