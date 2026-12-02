"""🧊 Elbow valve and projecting thermostat"""
from plant_studio import Plant
s=Plant("thermostatic-radiator-valve","brass","abs-plastic","🔌️appliances")
s.cut("""
crystal body supply H|-.015 .016 -.080 .012 -.015 .016 .005 .17|-.015 .016 -.080 .012 -.015 .016 .006 .17|-.015 .016 -.080 .012 -.015 .016 .007 .17|-.015 .016 -.080 .012 -.015 .016 .008 .17
crystal body branch L|-.011 .058 -.014 .015 -.019 .015 .004 .16|-.011 .058 -.014 .015 -.019 .015 .004 .16|-.011 .058 -.014 .015 -.019 .015 .004 .16|-.011 .058 -.014 .015 -.019 .015 .004 .16
crystal head collar D|-.022 .022 -.022 .022 -.038 -.012 .006 .19|-.022 .022 -.022 .022 -.038 -.012 .006 .19|-.022 .022 -.022 .022 -.038 -.012 .006 .19|-.022 .022 -.022 .022 -.038 -.012 .006 .19
crystal knob regulator L|-.026 .027 -.026 .027 -.094 -.035 .008 .22|-.026 .027 -.026 .027 -.093 -.035 .009 .22|-.026 .027 -.026 .027 -.093 -.035 .01 .22|-.026 .027 -.026 .027 -.093 -.035 .011 .22
crystal knob marker C|-.006 .006 .012 .022 -.093 -.083 .002 .16|-.006 .006 .012 .022 -.093 -.083 .002 .16|-.006 .006 .012 .022 -.093 -.083 .002 .16|-.006 .006 .012 .022 -.093 -.083 .002 .16
""")
s.finish(["Elbow valve and projecting thermostat","Eckventil mit vorstehendem Thermostat","Three perpendicular connections meet at a short neck","Drei senkrecht zueinander stehende Anschlüsse am kurzen Hals"],[["Separate regulator marker","Separate Reglermarke","Threads","Gewinde"],["Faceted adjustment knob","Facettierter Stellknopf","Scale marks","Skalenmarken"],["Broad collar facets","Breite Kragenfacetten","Seal seams","Dichtfugen"],["Thick end cap","Starke Endkappe","Fine legends","Feine Legenden"]])
