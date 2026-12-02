"""🧊 Rack of parallel radiant panels"""
from plant_studio import Plant
s=Plant("used-panel-radiator-pallet","painted-steel","rack-steel","🧱️components")
s.cut("""
crystal pallet deck D@softwood|0 1.2 0 .199 -.40 .4 .035 .12|0 1.2 0 .199 -.40 .4 .035 .12|0 1.2 0 .199 -.40 .4 .035 .12|0 1.2 0 .199 -.40 .4 .035 .12
crystal pallet rack-left H|.015 .075 .18 .80 .30 .38 .014 .14|.015 .075 .18 .80 .30 .38 .014 .14|.015 .075 .18 .80 .30 .38 .014 .14|.015 .075 .18 .80 .30 .38 .014 .14
crystal pallet rack-right H|1.126 1.19 .18 .80 .30 .38 .014 .14|1.126 1.19 .18 .80 .30 .38 .014 .14|1.126 1.19 .18 .80 .30 .38 .014 .14|1.126 1.19 .18 .80 .30 .38 .014 .14
crystal radiator lead L|.06 1.08 .199 .824 -.398 -.308 .048 .13|.06 1.08 .199 .824 -.398 -.308 .054 .13|.06 1.08 .199 .824 -.398 -.308 .061 .13|.06 1.08 .199 .824 -.398 -.308 .07 .13
crystal radiator valve C@brass|1.05 1.15 .64 .73 -.434 -.326 .018 .14|1.05 1.15 .64 .73 -.432 -.326 .018 .14|1.05 1.15 .64 .73 -.417 -.326 .018 .14|1.05 1.15 .64 .73 -.40 -.326 .018 .14
crystal stack row-a H|.06 1.08 .20 .824 -.299 -.185 .048 .13|.06 1.08 .20 .824 -.299 -.185 .048 .13|.06 1.08 .20 .824 -.299 -.185 .048 .13|.06 1.08 .20 .824 -.299 -.185 .048 .13
crystal stack row-b D|.06 1.08 .20 .824 -.144 -.03 .048 .13|.06 1.08 .20 .824 -.144 -.03 .048 .13|.06 1.08 .20 .824 -.144 -.03 .048 .13|.06 1.08 .20 .824 -.144 -.03 .048 .13
crystal stack row-c H|.06 1.08 .20 .824 .018 .134 .048 .13|.06 1.08 .20 .824 .018 .134 .048 .13|.06 1.08 .20 .824 .018 .134 .048 .13|.06 1.08 .20 .824 .018 .134 .048 .13
crystal stack row-d L|.06 1.08 .20 .824 .177 .289 .048 .13|.06 1.08 .20 .824 .177 .289 .048 .13|.06 1.08 .20 .824 .177 .289 .048 .13|.06 1.08 .20 .824 .177 .289 .048 .13
crystal stack row-e H|.06 1.08 .20 .824 .315 .402 .048 .13|.06 1.08 .20 .824 .315 .402 .048 .13|.06 1.08 .20 .824 .315 .402 .048 .13|.06 1.08 .20 .824 .315 .402 .048 .13
""")
s.finish(["Rack of parallel radiant panels","Gestell mit parallelen Heizplatten","A separate leading emitter stands ahead of four rack bays","Eine einzelne Heizplatte steht vor den Fächern des Gestells"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
