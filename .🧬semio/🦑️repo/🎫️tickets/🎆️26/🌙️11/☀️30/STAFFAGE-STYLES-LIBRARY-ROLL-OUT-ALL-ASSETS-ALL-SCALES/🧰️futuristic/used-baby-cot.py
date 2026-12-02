"""🪑 A cot on small castors has upright bars and a bright replacement slat."""
from plant_studio import Plant
s=Plant("used-baby-cot","beech-lacquered-aged","mattress-cover","🛋️furniture")
s.cut("""
crystal frame head H|0 .047 .069 .88 -.345 .345 .018 .14|0 .052 .065 .88 -.345 .345 .022 .17|0 .06 .06 .88 -.345 .345 .026 .20|0 .072 .052 .88 -.345 .345 .031 .23
crystal frame foot H|1.243 1.29 .069 .88 -.345 .345 .018 .14|1.238 1.29 .065 .88 -.345 .345 .022 .17|1.23 1.29 .06 .88 -.345 .345 .026 .20|1.218 1.29 .052 .88 -.345 .345 .031 .23
crystal frame near-rail L|.025 1.265 .818 .88 -.345 -.302 .015 .13|.025 1.265 .813 .88 -.345 -.298 .018 .16|.025 1.265 .806 .88 -.345 -.291 .021 .19|.025 1.265 .794 .88 -.345 -.28 .027 .22
crystal frame far-rail L|.025 1.265 .818 .88 .302 .345 .015 .13|.025 1.265 .813 .88 .298 .345 .018 .16|.025 1.265 .806 .88 .291 .345 .021 .19|.025 1.265 .794 .88 .28 .345 .027 .22
crystal base sling D|.04 1.25 .418 .47 -.32 .32 .015 .12|.04 1.25 .411 .47 -.32 .32 .020 .15|.04 1.25 .401 .47 -.32 .32 .027 .18|.04 1.25 .387 .47 -.32 .32 .036 .22
crystal mattress pad O|.045 1.245 .47 .57 -.3 .3 .033 .15|.045 1.245 .47 .57 -.3 .3 .039 .17|.045 1.245 .47 .57 -.3 .3 .046 .20|.045 1.245 .47 .57 -.3 .3 .054 .23
crystal bars-right near-1 L@beech-slat|0.12 0.15 .164 .83 -.335 -.313 .007 .12|0.12 0.15 .161 .83 -.335 -.313 .009 .16|0.12 0.15 .156 .83 -.335 -.313 .011 .19|0.12 0.15 .149 .83 -.335 -.313 .013 .23
crystal bars-right near-2 L@beech-slat|0.31 0.34 .164 .83 -.335 -.313 .007 .12|0.31 0.34 .161 .83 -.335 -.313 .009 .16|-|-
crystal bars-right near-3 L@beech-slat|0.49 0.52 .164 .83 -.335 -.313 .007 .12|0.49 0.52 .161 .83 -.335 -.313 .009 .16|0.49 0.52 .156 .83 -.335 -.313 .011 .19|0.49 0.52 .149 .83 -.335 -.313 .013 .23
crystal slip-bars near-4 L@beech-slat|0.67 0.7 .164 .83 -.335 -.313 .007 .12|0.67 0.7 .161 .83 -.335 -.313 .009 .16|0.67 0.7 .156 .83 -.335 -.313 .011 .19|0.67 0.7 .149 .83 -.335 -.313 .013 .23
crystal bars-right near-5 C@pine-slat-replacement|0.85 0.88 .164 .83 -.335 -.313 .007 .12|0.85 0.88 .161 .83 -.335 -.313 .009 .16|0.85 0.88 .156 .83 -.335 -.313 .011 .19|0.85 0.88 .149 .83 -.335 -.313 .013 .23
crystal bars-right near-6 L@beech-slat|1.04 1.07 .164 .83 -.335 -.313 .007 .12|1.04 1.07 .161 .83 -.335 -.313 .009 .16|-|-
crystal bars-right near-7 L@beech-slat|1.16 1.19 .164 .83 -.335 -.313 .007 .12|1.16 1.19 .161 .83 -.335 -.313 .009 .16|1.16 1.19 .156 .83 -.335 -.313 .011 .19|1.16 1.19 .149 .83 -.335 -.313 .013 .23
crystal bars-left far-1 L@beech-slat|0.12 0.15 .164 .83 .313 .335 .007 .12|0.12 0.15 .161 .83 .313 .335 .009 .16|0.12 0.15 .156 .83 .313 .335 .011 .19|0.12 0.15 .149 .83 .313 .335 .013 .23
crystal bars-left far-2 L@beech-slat|0.31 0.34 .164 .83 .313 .335 .007 .12|0.31 0.34 .161 .83 .313 .335 .009 .16|-|-
crystal bars-left far-3 L@beech-slat|0.49 0.52 .164 .83 .313 .335 .007 .12|0.49 0.52 .161 .83 .313 .335 .009 .16|0.49 0.52 .156 .83 .313 .335 .011 .19|0.49 0.52 .149 .83 .313 .335 .013 .23
crystal bars-left far-4 L@beech-slat|0.67 0.7 .164 .83 .313 .335 .007 .12|0.67 0.7 .161 .83 .313 .335 .009 .16|0.67 0.7 .156 .83 .313 .335 .011 .19|0.67 0.7 .149 .83 .313 .335 .013 .23
crystal bars-left far-5 C@pine-slat-replacement|0.85 0.88 .164 .83 .313 .335 .007 .12|0.85 0.88 .161 .83 .313 .335 .009 .16|0.85 0.88 .156 .83 .313 .335 .011 .19|0.85 0.88 .149 .83 .313 .335 .013 .23
crystal bars-left far-6 L@beech-slat|1.04 1.07 .164 .83 .313 .335 .007 .12|1.04 1.07 .161 .83 .313 .335 .009 .16|-|-
crystal bars-left far-7 L@beech-slat|1.16 1.19 .164 .83 .313 .335 .007 .12|1.16 1.19 .161 .83 .313 .335 .009 .16|1.16 1.19 .156 .83 .313 .335 .011 .19|1.16 1.19 .149 .83 .313 .335 .013 .23
crystal wheel-hl wheel-hl V@castor-rubber|.005 .055 0 .073 .306 .34 .010 .13|.005 .055 0 .076 .306 .34 .012 .16|.005 .055 0 .081 .306 .34 .016 .19|.005 .055 0 .087 .306 .34 .019 .22
crystal wheel-hr wheel-hr V@castor-rubber|.005 .055 0 .073 -.34 -.306 .010 .13|.005 .055 0 .076 -.34 -.306 .012 .16|.005 .055 0 .081 -.34 -.306 .016 .19|.005 .055 0 .087 -.34 -.306 .019 .22
crystal wheel-fl wheel-fl V@castor-rubber|1.235 1.285 0 .073 .306 .34 .010 .13|1.235 1.285 0 .076 .306 .34 .012 .16|1.235 1.285 0 .081 .306 .34 .016 .19|1.235 1.285 0 .087 .306 .34 .019 .22
crystal wheel-fr wheel-fr V@castor-rubber|1.235 1.285 0 .073 -.34 -.306 .010 .13|1.235 1.285 0 .076 -.34 -.306 .012 .16|1.235 1.285 0 .081 -.34 -.306 .016 .19|1.235 1.285 0 .087 -.34 -.306 .019 .22
""")
s.finish(["A cot on small castors has upright bars and a bright replacement slat.","Ein Kinderbett auf Rollen trägt senkrechte Stäbe und eine helle Ersatzleiste.","The mattress floats between two high rails and solid end panels.","Die Matratze schwebt zwischen hohen Holmen und geschlossenen Stirnteilen."],[["Open guard rails and removable bar","Offene Gitter und Schlupfsprosse","Fasteners","Beschläge"],["Replacement slat and rolling feet","Ersatzleiste und Rollenfüße","Rubber tread","Rollenprofil"],["Five guard bars per side","Fünf Gitterstäbe je Seite","Fine rails","Feine Streben"],["Broad end panels and grouped bars","Breite Stirnteile und gebündelte Stäbe","Castor forks","Rollengabeln"]])
