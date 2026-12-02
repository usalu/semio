"""🧊 Fridge-freezer next to a moving trolley"""
from plant_studio import Plant
s=Plant("used-fridge-freezer","cabinet-wall","door-panel","🔌️appliances")
s.cut("""
crystal cardboard board D@corrugated-board|-.03 .66 0 .003 -.33 .33 .001 .12|-.03 .66 0 .003 -.33 .33 .001 .12|-.03 .66 0 .003 -.33 .33 .001 .12|-.03 .66 0 .003 -.33 .33 .001 .12
crystal cabinet shell H|-.03 .53 .003 1.853 -.30 .30 .031 .15|-.03 .53 .003 1.841 -.30 .30 .038 .15|-.03 .53 .003 1.841 -.30 .30 .046 .15|-.03 .53 .003 1.841 -.30 .30 .057 .15
crystal fridge-door fridge L|.484 .62 .779 1.839 -.299 .299 .025 .18|.484 .62 .779 1.839 -.299 .299 .025 .18|.484 .62 .779 1.839 -.299 .299 .025 .18|.484 .62 .779 1.839 -.299 .299 .025 .18
crystal freezer-door freezer H|.51 .606 .093 .775 -.299 .299 .019 .16|.51 .606 .093 .775 -.299 .299 .019 .16|.51 .606 .093 .775 -.299 .299 .019 .16|.51 .606 .093 .775 -.299 .299 .019 .16
crystal fridge-door handle C|.598 .62 .889 1.248 .218 .252 .007 .17|.598 .62 .889 1.248 .218 .252 .007 .17|.598 .62 .889 1.248 .218 .252 .007 .17|.598 .62 .889 1.248 .218 .252 .007 .17
crystal condenser coil D|-.022 0 .331 1.776 -.245 .245 .007 .18|-.022 0 .331 1.776 -.245 .245 .007 .18|-.022 0 .331 1.776 -.245 .245 .007 .18|-.022 0 .331 1.776 -.245 .245 .007 .18
crystal truck-base wheels D@tyre-rubber|-.82 -.56 .003 .259 -.30 .30 .058 .18|-.816 -.56 .003 .259 -.30 .30 .063 .18|-.82 -.56 .003 .259 -.30 .30 .071 .18|-.82 -.56 .003 .259 -.30 .30 .078 .18
sail truck-frame trolley L|-.031 .031 -.705 .036 -.667 .021 -.39 1.36 -.427 1.383|-.031 .031 -.705 .036 -.667 .021 -.39 1.36 -.427 1.383|-.031 .031 -.705 .036 -.667 .021 -.39 1.36 -.427 1.383|-.031 .031 -.705 .036 -.667 .021 -.39 1.36 -.427 1.383
crystal truck-frame grip H|-.455 -.39 1.301 1.383 -.213 .213 .015 .17|-.455 -.39 1.301 1.383 -.213 .213 .015 .17|-.455 -.39 1.301 1.383 -.213 .213 .015 .17|-.455 -.39 1.301 1.383 -.213 .213 .015 .17
""")
s.finish(["Fridge-freezer next to a moving trolley","Kühl-Gefrierkombination neben einer Sackkarre","Tall double-door cabinet beside a slanted trolley frame","Hohes Doppeltürgehäuse neben geneigtem Karrenrahmen"],[["Independent freezer and fridge fronts","Getrennte Kühl- und Gefrierfronten","Rack-wire detail","Gitterdrahtdetails"],["Raised cooler handle","Erhöhter Kühlschrankgriff","Packing tape","Packband"],["Wide trolley axle","Breite Karrenachse","Door seal lines","Türdichtungslinien"],["Strong door separation","Deutliche Türteilung","Hinge seams","Scharnierfugen"]])
