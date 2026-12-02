"""🧊 Container generator with acoustic rooftop exhaust"""
from plant_studio import Plant
s=Plant("diesel-generator","container-steel","exhaust-steel","🏗️machinery")
s.cut("""
crystal container container H|-3.03 3.03 0 2.61 -1.22 1.22 .16 .12|-3.03 3.03 0 2.61 -1.22 1.22 .19 .12|-3.03 3.03 0 2.61 -1.22 1.22 .22 .12|-3.03 3.03 0 2.61 -1.22 1.22 .25 .12
crystal container service D|-1.93 1.63 .24 2.33 1.18 1.226 .11 .13|-1.93 1.63 .24 2.33 1.18 1.226 .11 .13|-1.93 1.63 .24 2.33 1.18 1.226 .11 .13|-1.93 1.63 .24 2.33 1.18 1.226 .11 .13
crystal container vent V|-2.91 -2.05 .52 2.15 1.16 1.228 .073 .13|-2.91 -2.05 .52 2.15 1.16 1.228 .073 .13|-2.91 -2.05 .52 2.15 1.16 1.228 .073 .13|-2.91 -2.05 .52 2.15 1.16 1.228 .073 .13
crystal container door-seam C|-.38 -.33 .30 2.24 1.224 1.235 .015 .12|-.38 -.33 .30 2.24 1.224 1.235 .015 .12|-.38 -.33 .30 2.24 1.224 1.235 .015 .12|-.38 -.33 .30 2.24 1.224 1.235 .015 .12
crystal silencer muffler L|-2.01 .21 2.57 3.258 -1.19 -.607 .18 .18|-2.01 .21 2.57 3.258 -1.19 -.607 .18 .18|-2.01 .21 2.57 3.258 -1.19 -.607 .18 .18|-2.01 .21 2.57 3.258 -1.19 -.607 .18 .18
crystal stack pipe D|-1.34 -1.04 3.10 3.47 -1.038 -.76 .055 .14|-1.34 -1.04 3.10 3.47 -1.038 -.76 .055 .14|-1.34 -1.04 3.10 3.47 -1.038 -.76 .055 .14|-1.34 -1.04 3.10 3.47 -1.038 -.76 .055 .14
crystal cap-flap flap C|-1.35 -1.035 3.435 3.565 -1.05 -.75 .032 .14|-1.35 -1.035 3.435 3.565 -1.05 -.75 .032 .14|-1.35 -1.035 3.435 3.565 -1.05 -.75 .032 .14|-1.35 -1.035 3.435 3.565 -1.05 -.75 .032 .14
crystal outlet-hood hood L|1.9 3.03 2.576 3.25 -.90 .90 .13 .13|1.9 3.03 2.576 3.25 -.90 .90 .13 .13|1.9 3.03 2.576 3.25 -.90 .90 .13 .13|1.9 3.03 2.576 3.25 -.90 .90 .13 .13
crystal outlet-flap damper O|2.966 3.046 2.62 3.266 -.85 .85 .03 .14|2.966 3.046 2.62 3.266 -.85 .85 .03 .14|2.966 3.046 2.62 3.266 -.85 .85 .03 .14|2.966 3.046 2.62 3.266 -.85 .85 .03 .14
""")
s.finish(["Container generator with acoustic rooftop exhaust","Containeraggregat mit Dachschalldämpfer","The horizontal silencer and vertical outlet hood break the roofline","Liegender Dämpfer und hohe Ausblashaube gliedern die Dachkante"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
