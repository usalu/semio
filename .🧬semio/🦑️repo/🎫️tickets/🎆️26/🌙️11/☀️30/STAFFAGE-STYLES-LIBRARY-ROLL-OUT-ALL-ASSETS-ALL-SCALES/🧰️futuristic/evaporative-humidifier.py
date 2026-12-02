"""🧊 Evaporator with suspended wet media"""
from plant_studio import Plant
s=Plant("evaporative-humidifier","galvanised-steel","cellulose","🏗️machinery")
s.cut("""
crystal casing sump D|-.25 .25 0 .08 -.204 .204 .024 .13|-.25 .25 0 .08 -.204 .204 .03 .13|-.25 .25 0 .08 -.204 .204 .038 .13|-.25 .25 0 .08 -.204 .204 .045 .13
crystal casing return H|-.25 -.208 .057 .60 -.202 .202 .015 .13|-.25 -.208 .057 .60 -.202 .202 .015 .13|-.25 -.208 .057 .60 -.202 .202 .015 .13|-.25 -.208 .057 .60 -.202 .202 .015 .13
crystal casing cap L|-.25 .25 .54 .60 -.202 .202 .025 .13|-.25 .25 .54 .60 -.202 .202 .025 .13|-.25 .25 .54 .60 -.202 .202 .025 .13|-.25 .25 .54 .60 -.202 .202 .025 .13
crystal casing edge H|.208 .25 .056 .56 .167 .204 .015 .13|.208 .25 .056 .56 .167 .204 .015 .13|.208 .25 .056 .56 .167 .204 .015 .13|.208 .25 .056 .56 .167 .204 .015 .13
crystal pad fill O|-.117 .117 .080 .493 -.187 .187 .025 .14|-.117 .117 .080 .493 -.187 .187 .025 .14|-.117 .117 .080 .493 -.187 .187 .025 .14|-.117 .117 .080 .493 -.187 .187 .025 .14
crystal trough header L|-.12 .12 .48 .530 -.190 .190 .014 .13|-.12 .12 .48 .530 -.190 .190 .014 .13|-.12 .12 .48 .530 -.190 .190 .014 .13|-.12 .12 .48 .530 -.190 .190 .014 .13
crystal water surface V@water|-.24 .24 .034 .057 -.199 .199 .009 .14|-.24 .24 .034 .057 -.199 .199 .009 .14|-.24 .24 .034 .057 -.199 .199 .009 .14|-.24 .24 .034 .057 -.199 .199 .009 .14
crystal drip drops C|-.105 .105 .481 .514 -.11 .11 .011 .13|-.105 .105 .481 .514 -.11 .11 .011 .13|-.105 .105 .481 .514 -.11 .11 .011 .13|-.105 .105 .481 .514 -.11 .11 .011 .13
""")
s.finish(["Evaporator with suspended wet media","Verdunster mit aufgehängtem Nassmedium","A luminous pad hangs between a trough and low sump","Ein leuchtendes Pad hängt zwischen Rinne und Sammelwanne"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
