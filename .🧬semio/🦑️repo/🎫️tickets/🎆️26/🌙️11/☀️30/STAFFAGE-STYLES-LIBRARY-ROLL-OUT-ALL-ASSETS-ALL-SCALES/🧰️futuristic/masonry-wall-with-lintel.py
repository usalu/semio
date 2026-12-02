"""🧊 Masonry window opening with a broad sill"""
from plant_studio import Plant
s=Plant("masonry-wall-with-lintel","brick","concrete","🧱️components")
s.cut("""
crystal wall sill-wall H|0 3 0 .875 -.222 .223 .024 .15|0 3 0 .875 -.222 .223 .039 .15|0 3 0 .875 -.222 .223 .052 .15|0 3 0 .875 -.222 .223 .072 .15
crystal wall left-jamb L|0 .80 .834 2.49 -.222 .223 .023 .16|0 .80 .834 2.49 -.222 .223 .033 .16|0 .80 .834 2.49 -.222 .223 .042 .16|0 .80 .834 2.49 -.222 .223 .059 .16
crystal wall right-jamb H|2.20 3 .834 2.49 -.222 .223 .023 .17|2.20 3 .834 2.49 -.222 .223 .033 .17|2.20 3 .834 2.49 -.222 .223 .042 .17|2.20 3 .834 2.49 -.222 .223 .059 .17
crystal wall head-course H|0 3 2.49 2.75 -.222 .223 .021 .16|0 3 2.49 2.75 -.222 .223 .021 .16|0 3 2.49 2.75 -.222 .223 .021 .16|0 3 2.49 2.75 -.222 .223 .021 .16
crystal lintel head-beam D|.625 2.375 2.25 2.50 -.222 .208 .023 .17|.625 2.375 2.25 2.50 -.222 .208 .023 .17|.625 2.375 2.25 2.50 -.222 .208 .023 .17|.625 2.375 2.25 2.50 -.222 .208 .023 .17
crystal sill sill C|.8 2.2 .833 .917 -.272 -.047 .014 .15|.8 2.2 .833 .917 -.272 -.047 .014 .15|.8 2.2 .833 .917 -.272 -.047 .014 .15|.8 2.2 .833 .917 -.272 -.047 .014 .15
""")
s.finish(["Masonry window opening with a broad sill","Gemauerte Fensteröffnung mit breiter Sohlbank","Two piers under a bridging lintel and top course","Zwei Pfeiler unter überspannendem Sturz und oberer Lage"],[["Separate sill and lintel","Getrennte Sohlbank und Sturz","Wall ties","Maueranker"],["Clear jamb returns","Sichtbare Laibungen","Mortar pores","Mörtelporen"],["Wide reveal facets","Breite Laibungsfasen","Brick stamping","Ziegelprägung"],["Solid header course","Massive Kopflage","Sill drips","Tropfkanten"]])
