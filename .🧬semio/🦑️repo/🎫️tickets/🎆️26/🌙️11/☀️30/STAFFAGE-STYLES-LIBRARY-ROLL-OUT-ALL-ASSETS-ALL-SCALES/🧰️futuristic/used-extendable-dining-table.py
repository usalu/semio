"""🪑 Two aged end leaves slide apart to reveal a pale folding insert."""
from plant_studio import Plant
s=Plant("used-extendable-dining-table","beech-aged","beech-pale","🛋️furniture")
s.cut("""
crystal top-left left H|0 .70 .721 .75 -.45 .45 .012 .13|0 .70 .716 .75 -.45 .45 .016 .16|0 .70 .708 .75 -.45 .45 .021 .19|0 .70 .696 .75 -.45 .45 .026 .23
crystal top-right right L|.70 1.40 .721 .75 -.45 .45 .012 .13|.70 1.40 .716 .75 -.45 .45 .016 .16|.70 1.40 .708 .75 -.45 .45 .021 .19|.70 1.40 .696 .75 -.45 .45 .026 .23
crystal leaf-a leaf-a C|.5 .7 .681 .703 -.45 .45 .008 .14|.5 .7 .678 .703 -.45 .45 .011 .17|.5 .7 .672 .703 -.45 .45 .016 .20|.5 .7 .664 .703 -.45 .45 .02 .23
crystal leaf-b leaf-b O|.5 .7 .703 .725 -.45 .45 .008 .14|.5 .7 .7 .725 -.45 .45 .011 .17|.5 .7 .694 .725 -.45 .45 .016 .20|.5 .7 .686 .725 -.45 .45 .02 .23
crystal frame near-slide D@steel-zinc|.20 1.2 .625 .68 -.378 -.322 .015 .14|.20 1.2 .62 .68 -.378 -.316 .018 .17|.20 1.2 .612 .68 -.378 -.308 .023 .20|.20 1.2 .601 .68 -.378 -.297 .029 .23
crystal frame far-slide D@steel-zinc|.20 1.2 .625 .68 .322 .378 .015 .14|.20 1.2 .62 .68 .316 .378 .018 .17|.20 1.2 .612 .68 .308 .378 .023 .20|.20 1.2 .601 .68 .297 .378 .029 .23
crystal top-left leg-fl H|0.07 0.13 0 .722 0.34 0.4 .012 .14|0.07 0.13 0 .725 0.34 0.4 .016 .17|0.07 0.13 0 .73 0.34 0.4 .021 .20|0.07 0.13 0 .736 0.34 0.4 .025 .23
crystal top-left leg-rl H|0.07 0.13 0 .722 -0.4 -0.34 .012 .14|0.07 0.13 0 .725 -0.4 -0.34 .016 .17|0.07 0.13 0 .73 -0.4 -0.34 .021 .20|0.07 0.13 0 .736 -0.4 -0.34 .025 .23
crystal top-right leg-fr H|1.27 1.33 0 .722 0.34 0.4 .012 .14|1.27 1.33 0 .725 0.34 0.4 .016 .17|1.27 1.33 0 .73 0.34 0.4 .021 .20|1.27 1.33 0 .736 0.34 0.4 .025 .23
crystal leg-rr leg-rr H|1.27 1.33 .016 .722 -0.4 -0.34 .012 .14|1.27 1.33 .016 .725 -0.4 -0.34 .016 .17|1.27 1.33 .016 .73 -0.4 -0.34 .021 .20|1.27 1.33 .016 .736 -0.4 -0.34 .025 .23
crystal shim shim M@cardboard|1.225 1.375 0 .016 -.420 -.32 .007 .14|1.225 1.375 0 .019 -.420 -.32 .009 .17|1.225 1.375 0 .023 -.420 -.32 .013 .20|1.225 1.375 0 .029 -.420 -.32 .016 .23
""")
s.finish(["Two aged end leaves slide apart to reveal a pale folding insert.","Zwei gealterte Tischhälften gleiten auseinander und geben eine helle Klappeinlage frei.","Four square legs frame the long slide rails, with a folded shim beneath one foot.","Vier kantige Beine rahmen die langen Auszüge, unter einem Fuß liegt ein gefalteter Keil."],[["Double folding leaf and shim","Doppelte Klappeinlage und Keil","Wear scratches","Kratzer"],["Sliding halves and pale insert","Schiebehälften und helle Einlage","Hinge pins","Scharnierstifte"],["Four legs and two rails","Vier Beine und zwei Schienen","Board grain","Brettmaserung"],["Split top over open frame","Geteilte Platte über offenem Gestell","Small fittings","Kleine Beschläge"]])
