"""🧊 Steel stanchion with a load-axis indicator"""
from plant_studio import Plant
s=Plant("steel-column","steel","steel","🧱️components")
s.cut("""
crystal column base D|-.15 .15 0 .025 -.13 .13 .016 .14|-.15 .15 0 .031 -.13 .13 .016 .14|-.15 .15 0 .043 -.13 .13 .016 .14|-.15 .15 0 .055 -.13 .13 .016 .14
crystal column near-flange H|-.13 -.105 .021 2.974 -.115 .115 .014 .13|-.13 -.098 .021 2.974 -.115 .115 .014 .13|-.13 -.092 .021 2.974 -.115 .115 .014 .13|-.13 -.084 .021 2.974 -.115 .115 .014 .13
crystal column far-flange L|.104 .13 .021 2.974 -.115 .115 .014 .13|.099 .13 .021 2.974 -.115 .115 .014 .13|.091 .13 .021 2.974 -.115 .115 .014 .13|.084 .13 .021 2.974 -.115 .115 .014 .13
crystal column web D|-.108 .108 .021 2.974 -.006 .006 .012 .11|-.108 .108 .021 2.974 -.009 .009 .012 .11|-.108 .108 .021 2.974 -.015 .015 .012 .11|-.108 .108 .021 2.974 -.024 .024 .012 .11
crystal column cap L|-.15 .15 2.972 3 -.13 .13 .015 .14|-.15 .15 2.965 3 -.13 .13 .015 .14|-.15 .15 2.95 3 -.13 .13 .015 .14|-.15 .15 2.94 3 -.13 .13 .015 .14
crystal column axis C|.127 .136 .18 2.84 -.015 .015 .005 .11|.127 .136 .18 2.84 -.015 .015 .005 .11|.127 .136 .18 2.84 -.015 .015 .005 .11|.127 .136 .18 2.84 -.015 .015 .005 .11
""")
s.finish(["Steel stanchion with a load-axis indicator","Stahlstütze mit Lastachsenanzeige","Two flanges frame the recessed full-height web","Zwei Flansche fassen den tief liegenden Steg"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
