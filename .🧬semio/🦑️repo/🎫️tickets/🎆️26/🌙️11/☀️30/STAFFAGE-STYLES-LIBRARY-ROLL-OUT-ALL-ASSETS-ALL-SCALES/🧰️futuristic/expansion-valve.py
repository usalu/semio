"""🧊 Thermostatic valve with a remote sensing bulb"""
from plant_studio import Plant
s=Plant("expansion-valve","brass","copper","🏗️machinery")
s.cut("""
crystal body elbow H|-.011 .016 0 .086 -.011 .012 .004 .15|-.011 .016 0 .086 -.011 .012 .005 .15|-.011 .016 0 .086 -.011 .012 .006 .15|-.011 .016 0 .086 -.011 .012 .007 .15
turn body outlet L|1 -.004 .011 .021 .011 .028 .009 .082 .009|1 -.004 .011 .021 .011 .028 .009 .082 .009|1 -.004 .011 .021 .011 .028 .009 .082 .009|1 -.004 .011 .021 .011 .028 .009 .082 .009
turn head diaphragm H|1 -.004 .024 .004 .030 .021 .030 .035 .012|1 -.004 .024 .004 .030 .021 .030 .035 .012|1 -.004 .024 .004 .030 .021 .030 .035 .012|1 -.004 .024 .004 .030 .021 .030 .035 .012
turn stem stem-light C|1 -.008 .006 .026 .007|1 -.008 .006 .026 .007|1 -.008 .006 .026 .007|1 -.008 .006 .026 .007
sail head capillary O|.006 .023 -.058 .071 -.055 .07 -.014 .085 -.013 .09|.006 .023 -.058 .071 -.055 .07 -.014 .085 -.013 .09|.006 .023 -.058 .071 -.055 .07 -.014 .085 -.013 .09|.006 .023 -.058 .071 -.055 .07 -.014 .085 -.013 .09
turn bulb probe L|1.04 -.005 .004 .002 .008 .051 .008 .057 .004|1.04 -.005 .004 .002 .008 .051 .008 .057 .004|1.04 -.005 .004 .002 .008 .051 .008 .057 .004|1.04 -.005 .004 .002 .008 .051 .008 .057 .004
""")
s.finish(["Thermostatic valve with a remote sensing bulb","Thermostatventil mit Fernfühler","A broad diaphragm sits above the small elbow and capillary","Über Winkelstück und Kapillare sitzt ein breiter Membrankopf"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
