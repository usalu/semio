"""🧊 Thin tilted display on a cantilever riser"""
from plant_studio import Plant
s=Plant("desktop-monitor","bezel-plastic","display-glass","🔌️appliances")
s.cut("""
slab base foot D|0 .012 -.000 -.08 .033 -.124 .167 -.124 .21 -.054 .21 .054 .166 .125 .038 .125 0 .077|0 .012 -.000 -.08 .033 -.124 .167 -.124 .21 -.054 .21 .054 .166 .125 .038 .125 0 .077|0 .012 -.000 -.08 .033 -.124 .167 -.124 .21 -.054 .21 .054 .166 .125 .038 .125 0 .077|0 .012 -.000 -.08 .033 -.124 .167 -.124 .21 -.054 .21 .054 .166 .125 .038 .125 0 .077
sail neck riser H|-.04 .04 -.088 .012 -.049 .009 -.047 .245 -.059 .264 -.079 .226|-.04 .04 -.088 .012 -.049 .009 -.047 .245 -.059 .264 -.079 .226|-.04 .04 -.088 .012 -.049 .009 -.047 .245 -.059 .264 -.079 .226|-.04 .04 -.088 .012 -.049 .009 -.047 .245 -.059 .264 -.079 .226
sail panel back H|-.27 .27 -.044 .088 -.019 .088 -.042 .399 -.057 .411 -.062 .399|-.27 .27 -.044 .088 -.019 .088 -.042 .399 -.057 .411 -.062 .399|-.27 .27 -.044 .088 -.019 .088 -.042 .399 -.057 .411 -.062 .399|-.27 .27 -.044 .088 -.019 .088 -.042 .399 -.057 .411 -.062 .399
sail panel display V|-.259 .259 -.019 .100 -.005 .103 -.033 .396 -.044 .399|-.259 .259 -.019 .100 -.005 .103 -.033 .396 -.044 .399|-.259 .259 -.019 .100 -.005 .103 -.033 .396 -.044 .399|-.259 .259 -.019 .100 -.005 .103 -.033 .396 -.044 .399
sail panel status C|-.036 .036 -.019 .092 -.013 .092 -.013 .098 -.019 .098|-.036 .036 -.019 .092 -.013 .092 -.013 .098 -.019 .098|-.048 .036 -.019 .092 -.013 .092 -.013 .098 -.019 .098|-
""")
s.finish(["Thin tilted display on a cantilever riser","Geneigter Flachbildschirm auf Kragstütze","Broad illuminated glass over an eight-sided support foot","Breites Leuchtglas auf achteckigem Standfuß"],[["Narrow status slit","Schmaler Statuslichtschlitz","Connector labels","Anschlussbeschriftung"],["Single riser blade","Einzelner Stützsteg","Vent perforations","Lüftungslöcher"],["Longer status line","Längere Statuslinie","Foot pads","Standpolster"],["Solid layered panel","Massives geschichtetes Panel","Status line","Statuslinie"]])
