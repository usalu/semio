"""🧊 Tilted thermal collector with luminous headers"""
from plant_studio import Plant
s=Plant("solar-thermal-collector","anodised-aluminium","solar-glass","🏗️machinery")
s.cut("""
crystal stand sled D|-.75 .75 0 .061 -.455 .455 .022 .13|-.75 .75 0 .061 -.455 .455 .022 .13|-.75 .75 0 .061 -.455 .455 .022 .13|-.75 .75 0 .061 -.455 .455 .022 .13
sail stand stay-l H|-.448 -.406 -.69 .05 -.634 .05 -.54 1.132 -.598 1.132|-.448 -.406 -.69 .05 -.634 .05 -.54 1.132 -.598 1.132|-.448 -.406 -.69 .05 -.634 .05 -.54 1.132 -.598 1.132|-.448 -.406 -.69 .05 -.634 .05 -.54 1.132 -.598 1.132
sail stand stay-r H|.406 .448 -.69 .05 -.634 .05 -.54 1.132 -.598 1.132|.406 .448 -.69 .05 -.634 .05 -.54 1.132 -.598 1.132|.406 .448 -.69 .05 -.634 .05 -.54 1.132 -.598 1.132|.406 .448 -.69 .05 -.634 .05 -.54 1.132 -.598 1.132
sail housing tray H|-.5 .5 -.847 1.313 -.798 1.409 .847 .262 .798 .181|-.5 .5 -.847 1.313 -.798 1.409 .847 .262 .798 .181|-.5 .5 -.847 1.313 -.798 1.409 .847 .262 .798 .181|-.5 .5 -.847 1.313 -.798 1.409 .847 .262 .798 .181
sail glass glass V|-.495 .495 -.792 1.385 -.783 1.405 .843 .267 .826 .247|-.495 .495 -.792 1.385 -.783 1.405 .843 .267 .826 .247|-.495 .495 -.792 1.385 -.783 1.405 .843 .267 .826 .247|-.495 .495 -.792 1.385 -.783 1.405 .843 .267 .826 .247
beam absorber plate D|-.01 1.89 0 0 .454 .453 .014|-.01 1.89 0 0 .454 .453 .018|-.01 1.89 0 0 .454 .453 .022|-.01 1.89 0 0 .454 .453 .026
crystal headers header C|-.796 -.715 1.294 1.372 -.50 .50 .022 .13|-.796 -.715 1.294 1.372 -.50 .50 .022 .13|-.796 -.715 1.294 1.372 -.50 .50 .022 .13|-.796 -.715 1.294 1.372 -.50 .50 .022 .13
crystal headers return O|.716 .809 .241 .322 -.50 .50 .022 .13|.716 .809 .241 .322 -.50 .50 .022 .13|.716 .809 .241 .322 -.50 .50 .022 .13|.716 .809 .241 .322 -.50 .50 .022 .13
""")
s.finish(["Tilted thermal collector with luminous headers","Geneigter Solarkollektor mit leuchtenden Sammlern","A thin absorber slopes from high rear struts to a shallow toe","Ein dünner Absorber fällt von hohen hinteren Stützen zur niedrigen Spitze"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
