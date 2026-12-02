"""🧊 Long laminated beam with a luminous bond line"""
from plant_studio import Plant
s=Plant("glulam-beam","glulam","steel","🧱️components")
s.cut("""
sail beam soffit D|-.08 .08 0 .021 .07 0 7.93 0 8 .026 8 .126 0 .126|-.08 .08 0 .021 .07 0 7.93 0 8 .026 8 .126 0 .126|-.08 .08 0 .021 .07 0 7.93 0 8 .026 8 .126 0 .126|-.08 .08 0 .021 .07 0 7.93 0 8 .026 8 .126 0 .126
crystal beam centre H|0 8 .115 .509 -.08 .08 .021 .14|0 8 .115 .509 -.08 .08 .028 .14|0 8 .115 .509 -.08 .08 .035 .14|0 8 .115 .509 -.08 .08 .042 .14
crystal beam cap L|0 8 .505 .620 -.08 .08 .016 .17|0 8 .505 .620 -.08 .08 .022 .17|0 8 .505 .620 -.08 .08 .028 .17|0 8 .505 .620 -.08 .08 .035 .17
sail beam bond-line C|-.081 -.076 .21 .281 7.74 .281 7.80 .294 .27 .294|-.081 -.076 .21 .281 7.74 .281 7.80 .294 .27 .294|-.081 -.076 .21 .281 7.74 .281 7.80 .294 .27 .294|-.081 -.076 .21 .281 7.74 .281 7.80 .294 .27 .294
""")
s.finish(["Long laminated beam with a luminous bond line","Langer Leimbinder mit leuchtender Klebefuge","A shallow timber section spans eight metres","Flacher Holzquerschnitt über acht Meter"],[["Three lamination bands","Drei Lamellenbänder","Bolt heads","Schraubenköpfe"],["Inset soffit plane","Eingesetzter Untergurt","Wood pores","Holzporen"],["Wider edge facets","Breitere Kantenfasen","Glue residue","Leimreste"],["Heavy cap plane","Kräftige Deckfläche","End checks","Stirnrisse"]])
