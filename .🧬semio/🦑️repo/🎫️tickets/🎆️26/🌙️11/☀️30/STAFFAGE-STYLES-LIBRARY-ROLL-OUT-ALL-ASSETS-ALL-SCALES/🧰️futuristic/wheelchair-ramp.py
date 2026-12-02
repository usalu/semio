"""🧊 Long accessible ramp with twin guidance rails"""
from plant_studio import Plant
s=Plant("wheelchair-ramp","concrete","steel","🧱️components")
s.cut("""
sail body incline H|-.7 .7 1.492 0 11.70 0 11.70 .70 10.1 .70 1.492 .094|-.7 .7 1.492 0 11.70 0 11.70 .70 10.1 .70 1.492 .099|-.7 .7 1.492 0 11.70 0 11.70 .70 10.1 .70 1.492 .105|-.7 .7 1.492 0 11.70 0 11.70 .70 10.1 .70 1.492 .11
sail handrail rail-front C|.64 .685 1.2 .89 1.23 .83 10.5 1.408 10.48 1.471|.64 .685 1.2 .89 1.23 .83 10.5 1.408 10.48 1.471|.64 .685 1.2 .89 1.23 .83 10.5 1.408 10.48 1.471|.64 .685 1.2 .89 1.23 .83 10.5 1.408 10.48 1.471
sail handrail rail-back L|-.685 -.64 1.2 .89 1.23 .83 10.5 1.408 10.48 1.471|-.685 -.64 1.2 .89 1.23 .83 10.5 1.408 10.48 1.471|-.685 -.64 1.2 .89 1.23 .83 10.5 1.408 10.48 1.471|-.685 -.64 1.2 .89 1.23 .83 10.5 1.408 10.48 1.471
crystal handrail support-a0 H|1.54 1.585 0.104 0.89 .64 .685 .01 .13|1.54 1.585 0.104 0.89 .64 .685 .01 .13|1.54 1.585 0.104 0.89 .64 .685 .01 .13|1.54 1.585 0.104 0.89 .64 .685 .01 .13
crystal handrail support-b0 H|1.54 1.585 0.104 0.89 -.685 -.64 .01 .13|1.54 1.585 0.104 0.89 -.685 -.64 .01 .13|1.54 1.585 0.104 0.89 -.685 -.64 .01 .13|1.54 1.585 0.104 0.89 -.685 -.64 .01 .13
crystal handrail support-a1 H|3.58 3.625 0.22 1.02 .64 .685 .01 .13|3.58 3.625 0.22 1.02 .64 .685 .01 .13|3.58 3.625 0.22 1.02 .64 .685 .01 .13|3.58 3.625 0.22 1.02 .64 .685 .01 .13
crystal handrail support-b1 H|3.58 3.625 0.22 1.02 -.685 -.64 .01 .13|3.58 3.625 0.22 1.02 -.685 -.64 .01 .13|3.58 3.625 0.22 1.02 -.685 -.64 .01 .13|3.58 3.625 0.22 1.02 -.685 -.64 .01 .13
crystal handrail support-a2 H|5.92 5.965 0.37 1.17 .64 .685 .01 .13|5.92 5.965 0.37 1.17 .64 .685 .01 .13|5.92 5.965 0.37 1.17 .64 .685 .01 .13|5.92 5.965 0.37 1.17 .64 .685 .01 .13
crystal handrail support-b2 H|5.92 5.965 0.37 1.17 -.685 -.64 .01 .13|5.92 5.965 0.37 1.17 -.685 -.64 .01 .13|5.92 5.965 0.37 1.17 -.685 -.64 .01 .13|5.92 5.965 0.37 1.17 -.685 -.64 .01 .13
crystal handrail support-a3 H|8.21 8.255 0.52 1.31 .64 .685 .01 .13|8.21 8.255 0.52 1.31 .64 .685 .01 .13|8.21 8.255 0.52 1.31 .64 .685 .01 .13|8.21 8.255 0.52 1.31 .64 .685 .01 .13
crystal handrail support-b3 H|8.21 8.255 0.52 1.31 -.685 -.64 .01 .13|8.21 8.255 0.52 1.31 -.685 -.64 .01 .13|8.21 8.255 0.52 1.31 -.685 -.64 .01 .13|8.21 8.255 0.52 1.31 -.685 -.64 .01 .13
crystal handrail support-a4 H|10.23 10.275 0.66 1.442 .64 .685 .01 .13|10.23 10.275 0.66 1.442 .64 .685 .01 .13|10.23 10.275 0.66 1.442 .64 .685 .01 .13|10.23 10.275 0.66 1.442 .64 .685 .01 .13
crystal handrail support-b4 H|10.23 10.275 0.66 1.442 -.685 -.64 .01 .13|10.23 10.275 0.66 1.442 -.685 -.64 .01 .13|10.23 10.275 0.66 1.442 -.685 -.64 .01 .13|10.23 10.275 0.66 1.442 -.685 -.64 .01 .13
""")
s.finish(["Long accessible ramp with twin guidance rails","Lange barrierefreie Rampe mit zwei Führungsholmen","The graded deck levels into a broad upper landing","Die geneigte Platte geht in ein breites oberes Podest über"],[["Cut edges and recessed lights","Schnittkanten und Lichtfugen","Surface wear","Gebrauchsspuren"],["Grouped inset strips","Gebündelte Lichtstreifen","Small fasteners","Kleine Beschläge"],["Structural planes and principal joints","Tragflächen und Hauptfugen","Minor seams","Nebenfugen"],["Silhouette with primary light band","Silhouette mit Leitlicht","Secondary lights and joints","Nebenlichter und Fugen"]])
