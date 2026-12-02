"""🧊 A reflective bollard telescopes through a dark pavement collar."""
from plant_studio import Plant
s=Plant("retractable-bollard","steel-grey","retro-film","🪑️objects")
s.cut("""
turn sleeve liner D@steel-sleeve|1 0 .153 .051 .164 .992 .164 1.21 .188|1 0 .156 .051 .164 .992 .164 1.21 .188|1 0 .160 .051 .164 .992 .164 1.21 .188|1 0 .167 .051 .164 .992 .164 1.21 .188
turn sleeve flange H@cast-iron-frame|1 1.202 .165 1.233 .2 1.265 .2|1 1.196 .165 1.233 .2 1.265 .2|1 1.186 .165 1.233 .2 1.265 .2|1 1.174 .165 1.233 .2 1.265 .2
turn shaft column H|1 0 .119 .046 .136 .965 .136 1.146 .129|1 0 .12 .046 .136 .965 .136 1.146 .129|1 0 .124 .046 .136 .965 .136 1.146 .129|1 0 .13 .046 .136 .965 .136 1.146 .129
turn shaft stripe C|1 .962 .14 1.034 .14|1 .957 .14 1.039 .14|1 .948 .14 1.046 .14|1 .935 .14 1.055 .14
turn shaft lamp O@pc-amber|1 1.110 .110 1.15 .105|1 1.107 .110 1.15 .105|1 1.10 .110 1.15 .105|1 1.09 .110 1.15 .105
crystal hydraulic feed H@steel-hyd|.014 .36 -.847 -.789 .125 .200 .015 .14|.014 .36 -.85 -.789 .125 .200 .019 .17|.014 .36 -.858 -.789 .125 .200 .025 .20|.014 .36 -.87 -.789 .125 .200 .032 .23
turn hydraulic ram L@steel-hyd|1 .005 .045 .978 .036|1 .005 .049 .978 .041|1 .005 .055 .978 .047|1 .005 .064 .978 .055
""")
s.finish(["A reflective bollard telescopes through a dark pavement collar.","Ein reflektierender Poller fährt durch einen dunklen Bodenkragen.","The underground sleeve and side feed extend below the moving shaft.","Hülse und Seitenleitung reichen unter den beweglichen Schaft."],[["Separate column and collar","Getrennte Säule und Kragen","Fasteners","Beschläge"],["Light band over lifting ram","Lichtband über Hubkolben","Seal grooves","Dichtnuten"],["Sleeve and bright cap","Hülse und helle Kappe","Service markings","Wartungszeichen"],["Telescoping post and footing","Hubpoller und Fuß","Surface joints","Oberflächenfugen"]])
