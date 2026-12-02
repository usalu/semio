"""🧊 Two-slot toaster with a sliding latch"""
from plant_studio import Plant
s=Plant("toaster","chrome-steel","mica-steel","🔌️appliances")
s.cut("""
crystal base case H|-.14 .134 0 .188 -.085 .085 .021 .17|-.136 .134 0 .188 -.085 .085 .026 .17|-.134 .134 0 .188 -.085 .085 .031 .17|-.134 .134 0 .188 -.085 .085 .035 .17
crystal base slot-a D|-.105 .097 .177 .187 -.052 -.025 .004 .15|-.105 .097 .177 .187 -.052 -.025 .004 .15|-.105 .097 .177 .187 -.052 -.025 .004 .15|-.105 .097 .177 .187 -.052 -.025 .004 .15
crystal base slot-b D|-.105 .097 .177 .187 .025 .052 .004 .15|-.105 .097 .177 .187 .025 .052 .004 .15|-.105 .097 .177 .187 .025 .052 .004 .15|-.105 .097 .177 .187 .025 .052 .004 .15
crystal slices bread-left L@bread-crust|-.082 .078 .07 .2 -.043 -.026 .009 .16|-.082 .078 .07 .2 -.043 -.026 .012 .16|-.082 .078 .07 .2 -.043 -.026 .014 .16|-.082 .078 .07 .2 -.043 -.026 .017 .16
crystal slices bread-right L@bread-crust|-.079 .074 .07 .198 .026 .043 .009 .16|-.079 .074 .07 .198 .026 .043 .009 .16|-.079 .074 .07 .198 .026 .043 .009 .16|-.079 .074 .07 .198 .026 .043 .009 .16
crystal lever latch C|.13 .15 .132 .149 -.02 .02 .004 .19|.13 .15 .132 .149 -.02 .02 .004 .19|.13 .15 .132 .149 -.02 .02 .004 .19|.13 .15 .132 .149 -.02 .02 .004 .19
crystal dial browning D|.131 .146 .04 .072 -.016 .016 .005 .17|.131 .146 .04 .072 -.016 .016 .005 .17|.131 .146 .04 .072 -.016 .016 .005 .17|.131 .146 .04 .072 -.016 .016 .005 .17
""")
s.finish(["Two-slot toaster with a sliding latch","Zweischlitztoaster mit Schiebetaste","Two bread plates rise above a shallow slotted case","Zwei Brotplatten ragen über das flache Schlitzgehäuse"],[["Separate slices and latch","Einzelne Scheiben und Taste","Slot grating","Schlitzgitter"],["Faceted browning dial","Gefaster Bräunungsregler","Dial legends","Reglerbeschriftung"],["Broader crust bevel","Breitere Krustenfase","Lever ribs","Tastenrippen"],["Deep compact case","Tiefes kompaktes Gehäuse","Steel seams","Stahlfugen"]])
