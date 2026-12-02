"""🧊 Battery of three jacketed oil cells"""
from plant_studio import Plant
s=Plant("used-steel-oil-storage-tanks","steel-jacket","copper-oxidised","🧱️components")
s.cut("""
crystal bearer-a a D@spruce-weathered|.27 .37 0 .10 -1.25 1.25 .021 .12|.27 .37 0 .10 -1.25 1.25 .021 .12|.27 .37 0 .10 -1.25 1.25 .021 .12|.27 .37 0 .10 -1.25 1.25 .021 .12
crystal bearer-b b D@spruce-weathered|1.27 1.37 0 .10 -1.25 1.25 .021 .12|1.27 1.37 0 .10 -1.25 1.25 .021 .12|1.27 1.37 0 .10 -1.25 1.25 .021 .12|1.27 1.37 0 .10 -1.25 1.25 .021 .12
crystal tank-1 front L|0 1.705 .096 1.204 .426 1.194 .17 .19|0 1.705 .096 1.204 .426 1.194 .19 .19|0 1.705 .096 1.204 .426 1.194 .20 .19|0 1.705 .096 1.204 .426 1.194 .23 .19
crystal tank-2 center H|0 1.705 .096 1.204 -.384 .384 .17 .19|0 1.705 .096 1.204 -.384 .384 .19 .19|0 1.705 .096 1.204 -.384 .384 .20 .19|0 1.705 .096 1.204 -.384 .384 .23 .19
crystal tank-3 back D|0 1.705 .096 1.204 -1.194 -.426 .17 .19|0 1.705 .096 1.204 -1.194 -.426 .19 .19|0 1.705 .096 1.204 -1.194 -.426 .20 .19|0 1.705 .096 1.204 -1.194 -.426 .23 .19
crystal lines header C|1.684 1.755 .84 .906 -.96 .97 .022 .14|1.684 1.755 .84 .906 -.96 .97 .022 .14|1.684 1.755 .84 .906 -.96 .97 .022 .14|1.684 1.755 .84 .906 -.96 .97 .022 .14
crystal lines return O|1.687 1.75 .37 .421 -.95 .96 .022 .13|1.687 1.75 .37 .421 -.95 .96 .022 .13|1.687 1.75 .37 .421 -.95 .96 .022 .13|1.687 1.75 .37 .421 -.95 .96 .022 .13
""")
s.finish(["Battery of three jacketed oil cells","Batterie aus drei ummantelten Öltanks","Parallel upright reservoirs meet a common pair of headers","Parallele Hochbehälter münden in ein gemeinsames Leitungspaar"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
