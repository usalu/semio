"""🧊 Three pressure cells inside an open cage"""
from plant_studio import Plant
s=Plant("used-expansion-vessels","powder-red","galvanised-weathered","🧱️components")
s.cut("""
crystal cage floor D|0 1.24 0 .172 -.417 .417 .042 .13|0 1.24 0 .172 -.417 .417 .042 .13|0 1.24 0 .172 -.417 .417 .042 .13|0 1.24 0 .172 -.417 .417 .042 .13
crystal cage post-a L|0 .045 .165 .97 -.417 -.373 .015 .14|0 .045 .165 .97 -.417 -.373 .015 .14|0 .045 .165 .97 -.417 -.373 .015 .14|0 .045 .165 .97 -.417 -.373 .015 .14
crystal cage post-b L|1.191 1.24 .165 .97 -.417 -.373 .015 .14|1.191 1.24 .165 .97 -.417 -.373 .015 .14|1.191 1.24 .165 .97 -.417 -.373 .015 .14|1.191 1.24 .165 .97 -.417 -.373 .015 .14
crystal cage post-c H|0 .045 .165 .97 .373 .417 .015 .14|0 .045 .165 .97 .373 .417 .015 .14|0 .045 .165 .97 .373 .417 .015 .14|0 .045 .165 .97 .373 .417 .015 .14
crystal cage post-d H|1.191 1.24 .165 .97 .373 .417 .015 .14|1.191 1.24 .165 .97 .373 .417 .015 .14|1.191 1.24 .165 .97 .373 .417 .015 .14|1.191 1.24 .165 .97 .373 .417 .015 .14
crystal cage front-rail C|0 1.24 .928 .97 -.417 -.373 .015 .12|0 1.24 .928 .97 -.417 -.373 .015 .12|0 1.24 .928 .97 -.417 -.373 .015 .12|0 1.24 .928 .97 -.417 -.373 .015 .12
crystal cage back-rail L|0 1.24 .928 .97 .373 .417 .015 .12|0 1.24 .928 .97 .373 .417 .015 .12|0 1.24 .928 .97 .373 .417 .015 .12|0 1.24 .928 .97 .373 .417 .015 .12
turn vessel-80 large H|.83 .001 .09 .065 .222 .16 .284 .33 .284 .43 .208 .48 .083|.83 .001 .09 .065 .222 .16 .286 .33 .284 .43 .208 .48 .083|.83 .001 .09 .065 .222 .16 .29 .33 .284 .43 .208 .48 .083|.83 .001 .09 .065 .222 .16 .295 .33 .284 .43 .208 .48 .083
turn vessel-50 middle L|.80 .003 .07 .055 .20 .14 .249 .28 .246 .36 .15 .41 .074|.80 .003 .07 .055 .20 .14 .25 .28 .246 .36 .15 .41 .074|.80 .003 .07 .055 .20 .14 .254 .28 .246 .36 .15 .41 .074|.80 .003 .07 .055 .20 .14 .257 .28 .246 .36 .15 .41 .074
turn vessel-35 small H|.76 -.04 .061 .018 .18 .11 .22 .24 .218 .32 .14 .36 .063|.76 -.04 .061 .018 .18 .11 .222 .24 .218 .32 .14 .36 .063|.76 -.04 .061 .018 .18 .11 .226 .24 .218 .32 .14 .36 .063|.76 -.04 .061 .018 .18 .11 .23 .24 .218 .32 .14 .36 .063
turn vessel-80 large-band M|.83 .215 .286 .242 .286|.83 .215 .286 .25 .286|.83 .215 .286 .261 .286|.83 .215 .286 .272 .286
""")
s.finish(["Three pressure cells inside an open cage","Drei Druckzellen im offenen Gitterkorb","The scaled vessels nest diagonally on a common tray","Die gestaffelten Behälter stehen diagonal auf einem Boden"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
