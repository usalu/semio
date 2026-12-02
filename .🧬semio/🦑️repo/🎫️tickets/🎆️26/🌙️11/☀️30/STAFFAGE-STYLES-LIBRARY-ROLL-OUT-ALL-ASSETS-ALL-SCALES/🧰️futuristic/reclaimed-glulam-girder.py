"""🧊 Reclaimed glulam girder with twin chokers"""
from plant_studio import Plant
s=Plant("reclaimed-glulam-girder","glulam-weathered","polyester-sling","🧱️components")
s.cut("""
crystal girder lower D|0 12 .12 .353 -.08 .08 .029 .17|0 12 .12 .353 -.08 .08 .036 .17|0 12 .12 .353 -.08 .08 .043 .17|0 12 .12 .353 -.08 .08 .051 .17
crystal girder laminated-web H|0 12 .342 .918 -.08 .08 .036 .16|0 12 .342 .918 -.08 .08 .043 .16|0 12 .342 .918 -.08 .08 .05 .16|0 12 .342 .918 -.08 .08 .059 .16
crystal girder top L|0 12 .91 1.12 -.08 .08 .022 .16|0 12 .91 1.12 -.08 .08 .022 .16|0 12 .91 1.12 -.08 .08 .022 .16|0 12 .91 1.12 -.08 .08 .022 .16
crystal shoe end-shoe D@steel-primed|0 .30 .10 .52 -.13 .13 .026 .19|0 .30 .10 .52 -.13 .13 .026 .19|0 .30 .10 .52 -.13 .13 .026 .19|0 .30 .10 .52 -.13 .13 .026 .19
crystal choker-a choker-a C|2.753 2.788 .085 1.155 -.115 .115 .009 .16|2.753 2.788 .085 1.155 -.115 .115 .009 .16|2.753 2.788 .085 1.155 -.115 .115 .009 .16|2.753 2.788 .085 1.155 -.115 .115 .009 .16
crystal choker-b choker-b C|8.753 8.788 .085 1.155 -.115 .115 .009 .16|8.753 8.788 .085 1.155 -.115 .115 .009 .16|8.753 8.788 .085 1.155 -.115 .115 .009 .16|8.753 8.788 .085 1.155 -.115 .115 .009 .16
crystal sling-leg-a lifting-leg-a O|2.77 6.77 1.12 1.155 .023 .058 .007 .18|2.77 6.77 1.12 1.155 .023 .058 .007 .18|2.77 6.77 1.12 1.155 .023 .058 .007 .18|2.77 6.77 1.12 1.155 .023 .058 .007 .18
crystal sling-leg-b lifting-leg-b O|4.77 8.77 1.12 1.155 -.057 -.022 .007 .18|4.77 8.77 1.12 1.155 -.057 -.022 .007 .18|4.77 8.77 1.12 1.155 -.057 -.022 .007 .18|4.77 8.77 1.12 1.155 -.057 -.022 .007 .18
crystal bearer-1 support-a L@softwood-bearer|.94 1.06 0 .22 -.5 .5 .014 .15|.94 1.06 0 .22 -.5 .5 .014 .15|.94 1.06 0 .22 -.5 .5 .014 .15|.94 1.06 0 .22 -.5 .5 .014 .15
crystal bearer-2 support-b L@softwood-bearer|5.94 6.06 0 .22 -.5 .5 .014 .15|5.94 6.06 0 .22 -.5 .5 .014 .15|5.94 6.06 0 .22 -.5 .5 .014 .15|5.94 6.06 0 .22 -.5 .5 .014 .15
crystal bearer-3 support-c L@softwood-bearer|10.94 11.06 0 .22 -.5 .5 .014 .15|10.94 11.06 0 .22 -.5 .5 .014 .15|10.94 11.06 0 .22 -.5 .5 .014 .15|10.94 11.06 0 .22 -.5 .5 .014 .15
""")
s.finish(["Reclaimed glulam girder with twin chokers","Geborgener Leimbinder mit zwei Umschlingungen","A deep twelve-metre beam on three crosswise sleepers","Zwölf Meter langer hoher Träger auf drei Querschwellen"],[["Three visible lamination bands","Drei sichtbare Lamellenbänder","End-grain pores","Hirnholzporen"],["Separate end shoe","Separater Endschuh","Shoe bolts","Schuhbolzen"],["Broader web facets","Breitere Stegfasen","Glue marks","Leimspuren"],["Deep lower cap","Tiefer Untergurt","Sling stitching","Gurtnähte"]])
