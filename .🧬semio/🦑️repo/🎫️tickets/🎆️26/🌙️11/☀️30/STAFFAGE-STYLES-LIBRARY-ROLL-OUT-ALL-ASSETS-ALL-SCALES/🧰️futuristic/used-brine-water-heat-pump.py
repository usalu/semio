"""🧊 Brine heat pump with exposed service bay"""
from plant_studio import Plant
s=Plant("used-brine-water-heat-pump","casing-panel","copper","🧱️components")
s.cut("""
crystal pallet base D@softwood|-.4 .4 0 .144 -.30 .30 .031 .13|-.4 .4 0 .144 -.30 .30 .031 .13|-.4 .4 0 .144 -.30 .30 .031 .13|-.4 .4 0 .144 -.30 .30 .031 .13
crystal unit carcase H|-.35 .35 .144 1.33 -.30 .237 .055 .12|-.35 .35 .144 1.33 -.30 .237 .066 .12|-.35 .35 .144 1.33 -.30 .237 .079 .12|-.35 .35 .144 1.33 -.30 .237 .095 .12
crystal unit port-top L|-.275 .218 1.31 1.42 -.22 .20 .047 .13|-.275 .218 1.31 1.42 -.22 .20 .047 .13|-.275 .218 1.31 1.42 -.22 .20 .047 .13|-.275 .218 1.31 1.42 -.22 .20 .047 .13
crystal unit compressor D@compressor-steel|-.24 .058 .27 .80 .21 .3 .082 .14|-.24 .058 .27 .80 .21 .3 .082 .14|-.24 .058 .27 .80 .21 .3 .082 .14|-.24 .058 .27 .80 .21 .3 .082 .14
crystal unit riser C|.14 .183 .26 1.21 .22 .30 .014 .12|.14 .183 .26 1.21 .22 .30 .014 .12|.14 .183 .26 1.21 .22 .30 .014 .12|.14 .183 .26 1.21 .22 .30 .014 .12
crystal unit return O|.222 .255 .34 1.12 .22 .30 .013 .13|.222 .255 .34 1.12 .22 .30 .013 .13|.222 .255 .34 1.12 .22 .30 .013 .13|.222 .255 .34 1.12 .22 .30 .013 .13
crystal unit service V|-.29 .23 .96 1.235 .235 .298 .035 .12|-.29 .23 .96 1.235 .235 .298 .035 .12|-.29 .23 .96 1.235 .235 .298 .035 .12|-.29 .23 .96 1.235 .235 .298 .035 .12
""")
s.finish(["Brine heat pump with exposed service bay","Solewärmepumpe mit offenem Servicefach","Twin risers flank the dark compressor pod","Zwei Steigleitungen flankieren die dunkle Verdichterkapsel"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
