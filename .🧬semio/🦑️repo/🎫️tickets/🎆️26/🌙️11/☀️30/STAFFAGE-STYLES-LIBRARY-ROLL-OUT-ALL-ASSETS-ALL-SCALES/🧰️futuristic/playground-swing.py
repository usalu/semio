"""🧊 Two braced A-frames suspend a single bright swing seat."""
from plant_studio import Plant
s=Plant("playground-swing","steel-galvanised","rubber","🪑️objects")
s.cut("""
sail leg-left left-near H|-.925 -.83 -.09 0 .022 0 1.034 2.40 .951 2.44|-.925 -.821 -.09 0 .022 0 1.034 2.40 .951 2.44|-.925 -.81 -.09 0 .022 0 1.034 2.40 .951 2.44|-.925 -.794 -.09 0 .022 0 1.034 2.40 .951 2.44
sail leg-right right-near H|-.925 -.83 1.978 0 2.09 0 1.049 2.44 .966 2.40|-.925 -.821 1.978 0 2.09 0 1.049 2.44 .966 2.40|-.925 -.81 1.978 0 2.09 0 1.049 2.44 .966 2.40|-.925 -.794 1.978 0 2.09 0 1.049 2.44 .966 2.40
sail leg-left left-far H|.83 .925 -.09 0 .022 0 1.034 2.40 .951 2.44|.821 .925 -.09 0 .022 0 1.034 2.40 .951 2.44|.81 .925 -.09 0 .022 0 1.034 2.40 .951 2.44|.794 .925 -.09 0 .022 0 1.034 2.40 .951 2.44
sail leg-right right-far H|.83 .925 1.978 0 2.09 0 1.049 2.44 .966 2.40|.821 .925 1.978 0 2.09 0 1.049 2.44 .966 2.40|.81 .925 1.978 0 2.09 0 1.049 2.44 .966 2.40|.794 .925 1.978 0 2.09 0 1.049 2.44 .966 2.40
crystal beam beam L|.947 1.053 2.38 2.507 -.95 .95 .025 .14|.947 1.053 2.373 2.501 -.95 .95 .031 .17|.947 1.053 2.364 2.509 -.95 .95 .038 .20|.947 1.053 2.351 2.501 -.95 .95 .046 .23
beam chain-left chain-l H|0 1.935 .25 .20 .011 .011 .010|0 1.935 .25 .20 .014 .014 .013|0 1.935 .25 .20 .018 .018 .018|0 1.935 .25 .20 .025 .025 .025
beam chain-right chain-r H|0 1.935 -.25 -.20 .011 .011 .010|0 1.935 -.25 -.20 .014 .014 .013|0 1.935 -.25 -.20 .018 .018 .018|0 1.935 -.25 -.20 .025 .025 .025
crystal seat saddle C|.912 1.088 .400 .436 -.216 .216 .015 .14|.912 1.088 .395 .436 -.216 .216 .018 .17|.912 1.088 .389 .436 -.216 .216 .022 .20|.912 1.088 .381 .436 -.216 .216 .026 .23
crystal brace brace-near D|.245 1.755 .575 .624 -.9 -.852 .014 .14|.245 1.755 .57 .624 -.9 -.845 .018 .17|.245 1.755 .562 .624 -.9 -.837 .022 .20|.245 1.755 .551 .624 -.9 -.825 .027 .23
crystal brace brace-far D|.245 1.755 .575 .624 .852 .9 .014 .14|.245 1.755 .57 .624 .845 .9 .018 .17|.245 1.755 .562 .624 .837 .9 .022 .20|.245 1.755 .551 .624 .825 .9 .027 .23
""")
s.finish(["Two braced A-frames suspend a single bright swing seat.","Zwei verstrebte A-Gestelle tragen einen einzelnen leuchtenden Schaukelsitz.","Two narrow chains connect the low saddle to the crossbeam.","Zwei schmale Ketten verbinden den niedrigen Sitz mit dem Querbalken."],[["Four tapered legs and seat","Vier Beine und Sitz","Chain links","Kettenglieder"],["Paired chains and braces","Ketten und Streben","Joint caps","Gelenkkappen"],["Free saddle under crossbeam","Freier Sitz unter Balken","Bolts","Bolzen"],["Two triangular ends","Zwei dreieckige Enden","Link texture","Kettentextur"]])
