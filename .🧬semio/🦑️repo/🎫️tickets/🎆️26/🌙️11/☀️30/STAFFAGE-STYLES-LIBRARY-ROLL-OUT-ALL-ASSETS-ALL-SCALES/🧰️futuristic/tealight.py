"""🧊 A small bright flame rises from a low metal cup."""
from plant_studio import Plant
s=Plant("tealight","aluminium-cup","flame","🪑️objects")
s.cut("""
turn cup cup H|1 0 .017 .002 .019 .016 .019|1 0 .0175 .0025 .019 .016 .019|1 0 .018 .003 .019 .016 .019|1 0 .0182 .004 .019 .016 .019
turn wick wax L@paraffin|1 -.001 .017 .005 .017|1 -.001 .0168 .0055 .017|1 -.001 .0165 .006 .017|1 -.001 .016 .0066 .017
turn wick wick D@wick-cotton|1 .004 .0010 .012 .0009|1 .004 .0012 .012 .001|1 .004 .0014 .012 .0012|1 .004 .0016 .012 .0015
turn flame-body glow O|.90 -.001 .0015 .005 .004 .012 .0018|.94 -.001 .0015 .0055 .004 .012 .0018|.97 -.001 .0015 .006 .004 .012 .0018|1 -.001 .0015 .0065 .004 .012 .0018
turn flame-tip tip C|1 -.005 .0022 .002 .0028 .014 .0005|1 -.005 .0024 .002 .0028 .014 .0006|1 -.005 .0026 .002 .0028 .014 .0007|1 -.005 .003 .002 .0028 .014 .0009
""")
s.finish(["A small bright flame rises from a low metal cup.","Eine kleine helle Flamme steigt aus einem niedrigen Metallbecher.","The paraffin disc sits just below the rim around a short wick.","Die Paraffinscheibe liegt knapp unter dem Rand um einen kurzen Docht."],[["Wick and two flame zones","Docht und zwei Flammenzonen","Wax ripples","Wachswellen"],["Faceted cup and flame","Facettierter Becher und Flamme","Foil creases","Folienknicke"],["Bright taper above rim","Helle Spitze über Rand","Wick fibres","Dochtfasern"],["Low cup and pointed light","Flacher Becher und Lichtspitze","Wax marks","Wachsspuren"]])
