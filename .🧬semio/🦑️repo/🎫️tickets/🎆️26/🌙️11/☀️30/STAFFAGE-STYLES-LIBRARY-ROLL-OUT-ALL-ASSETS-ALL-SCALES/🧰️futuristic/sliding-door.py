"""🧊 Pocket slider with floating glass"""
from plant_studio import Plant
s=Plant("sliding-door","steel","glass","🧱️components")
s.cut("""
crystal track head D|-.05 3.05 2.09 2.15 -.05 .05 .02 .12|-.05 3.05 2.09 2.15 -.05 .05 .025 .12|-.05 3.05 2.09 2.15 -.05 .05 .028 .12|-.05 3.05 2.09 2.15 -.05 .05 .03 .12
crystal track pocket-a H|-.05 .01 0 2.10 -.05 .05 .018 .13|-.05 .01 0 2.10 -.05 .05 .018 .13|-.05 .01 0 2.10 -.05 .05 .018 .13|-.05 .01 0 2.10 -.05 .05 .018 .13
crystal track pocket-b H|2.99 3.05 0 2.10 -.05 .05 .018 .13|2.99 3.05 0 2.10 -.05 .05 .018 .13|2.99 3.05 0 2.10 -.05 .05 .018 .13|2.99 3.05 0 2.10 -.05 .05 .018 .13
crystal track sill D|-.05 3.05 0 .026 -.05 .05 .008 .11|-.05 3.05 0 .032 -.05 .05 .008 .11|-.05 3.05 0 .04 -.05 .05 .008 .11|-.05 3.05 0 .052 -.05 .05 .008 .11
crystal leaf glazing V|1.03 1.97 .06 2.04 -.012 .012 .045 .11|1.03 1.97 .06 2.04 -.012 .012 .055 .11|1.03 1.97 .06 2.04 -.012 .012 .067 .11|1.03 1.97 .06 2.04 -.012 .012 .08 .11
crystal leaf leading L|1.94 2 .01 2.106 -.043 .043 .022 .14|1.94 2 .01 2.106 -.043 .043 .022 .14|1.94 2 .01 2.106 -.043 .043 .022 .14|1.94 2 .01 2.106 -.043 .043 .022 .14
crystal leaf trailing H|1 1.06 .01 2.106 -.043 .043 .022 .14|1 1.06 .01 2.106 -.043 .043 .022 .14|1 1.06 .01 2.106 -.043 .043 .022 .14|1 1.06 .01 2.106 -.043 .043 .022 .14
crystal leaf pull C|1.84 1.885 .845 1.21 -.045 .045 .018 .1|1.84 1.885 .845 1.21 -.045 .045 .018 .1|1.84 1.885 .845 1.21 -.045 .045 .018 .1|1.84 1.885 .845 1.21 -.045 .045 .018 .1
crystal leaf light O|1.03 1.97 1.47 1.487 -.022 .022 .008 .12|1.03 1.97 1.47 1.49 -.022 .022 .008 .12|1.03 1.97 1.47 1.505 -.022 .022 .008 .12|1.03 1.97 1.47 1.52 -.022 .022 .008 .12
""")
s.finish(["Pocket slider with floating glass","Taschenschieber mit schwebender Scheibe","Luminous glass travels below the full-width head guide","Leuchtglas gleitet unter der durchlaufenden Kopfschiene"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
