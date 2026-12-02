"""🧊 An opal lantern caps a short aluminium bollard above a buried footing."""
from plant_studio import Plant
s=Plant("used-bollard-light","alu-tube","pmma-opal","🪑️objects")
s.cut("""
turn footing foot D@concrete|1 0 .24 .055 .25 .60 .228|1 0 .243 .062 .25 .60 .228|1 0 .247 .073 .25 .60 .228|1 0 .25 .087 .25 .60 .228
turn cage cage L@steel-galv|1 0 .125 .445 .14|1 0 .13 .445 .14|1 0 .136 .445 .14|1 0 .142 .445 .14
turn bollard stem H|1 0 .15 .06 .145 .113 .095 .701 .096|1 0 .15 .066 .145 .113 .099 .701 .096|1 0 .15 .077 .145 .113 .105 .701 .096|1 0 .15 .094 .145 .113 .114 .701 .096
turn head lens C|1 0 .101 .033 .110 .157 .108|1 0 .103 .033 .110 .157 .108|1 0 .106 .033 .110 .157 .108|1 0 .11 .033 .110 .157 .108
turn head cap H@alu-cast|1 .15 .109 .186 .11 .20 .091|1 .145 .109 .186 .11 .20 .091|1 .138 .109 .186 .11 .20 .091|1 .128 .109 .186 .11 .20 .091
""")
s.finish(["An opal lantern caps a short aluminium bollard above a buried footing.","Eine opale Laterne krönt einen kurzen Aluminiumpoller über einem versenkten Fundament.","The narrow stem rises through a flared base to a broad luminous head.","Der schmale Schaft steigt aus einem ausgestellten Fuß zu einem breiten Leuchtkopf."],[["Separate lens and cap","Getrennte Linse und Kappe","Seal threads","Dichtgewinde"],["Footing and lift cage","Fundament und Hebekorb","Fasteners","Beschläge"],["Bright head above column","Heller Kopf über Säule","Casting marks","Gussmarken"],["Short post and footing","Kurzer Poller und Fundament","Small joints","Kleinfugen"]])
