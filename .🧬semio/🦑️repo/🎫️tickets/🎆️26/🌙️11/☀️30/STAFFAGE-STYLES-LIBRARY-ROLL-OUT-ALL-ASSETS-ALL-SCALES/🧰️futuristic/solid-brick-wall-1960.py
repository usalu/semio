"""🧊 Solid masonry section with exposed strata"""
from plant_studio import Plant
s=Plant("solid-brick-wall-1960","solid-brick","lime-plaster","🧱️components")
s.cut("""
crystal root core H|.025 .376 0 1 -.5 .5 .024 .1|.025 .376 0 1 -.5 .5 .035 .1|.025 .376 0 1 -.5 .5 .045 .1|.025 .376 0 1 -.5 .5 .06 .1
crystal root render L@mineral-render|.373 .40 .01 .99 -.49 .49 .012 .13|.373 .40 .01 .99 -.49 .49 .012 .13|.373 .40 .01 .99 -.49 .49 .012 .13|.373 .40 .01 .99 -.49 .49 .012 .13
crystal root plaster D@lime-plaster|0 .029 .006 .994 -.498 .498 .01 .13|0 .029 .006 .994 -.498 .498 .01 .13|0 .029 .006 .994 -.498 .498 .01 .13|0 .029 .006 .994 -.498 .498 .01 .13
sail root scan C|.494 .50 .036 .28 .368 .43 .368 .465 .036 .316|.494 .50 .036 .28 .368 .43 .368 .465 .036 .316|.494 .50 .036 .28 .368 .43 .368 .465 .036 .316|.494 .50 .036 .28 .368 .43 .368 .465 .036 .316
crystal root bed O|.068 .31 .69 .704 -.5 -.49 .006 .10|.068 .31 .69 .704 -.5 -.49 .006 .10|.068 .31 .69 .704 -.5 -.49 .006 .10|-
""")
s.finish(["Solid masonry section with exposed strata","Vollmauerwerk mit freigelegten Schichten","Two thin facing skins sandwich the thick brick core","Zwei dünne Decklagen fassen den massiven Ziegelkern"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
