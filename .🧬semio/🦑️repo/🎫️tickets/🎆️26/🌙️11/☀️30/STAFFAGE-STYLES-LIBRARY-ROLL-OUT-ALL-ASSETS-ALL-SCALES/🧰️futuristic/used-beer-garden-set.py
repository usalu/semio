"""🪑 Two independent folding benches flank a long beer-garden table."""
from plant_studio import Plant
s=Plant("used-beer-garden-set","steel-painted","spruce-fresh","🛋️furniture")
s.cut("""
crystal table table-board L@spruce-weathered|-0.25 0.25 0.7 0.77 -1.1 1.1 .014 .13|-0.25 0.25 0.7 0.77 -1.1 1.1 .018 .16|-0.25 0.25 0.7 0.77 -1.1 1.1 .023 .19|-0.25 0.25 0.7 0.77 -1.1 1.1 .029 .22
crystal table-trestle-r table-leg-r-0 H@steel-painted|-0.21 -0.17 0 .732 -.817 -.785 .008 .14|-0.21 -0.17 0 .736 -.821 -.782 .010 .17|-0.21 -0.17 0 .741 -.827 -.777 .013 .20|-0.21 -0.17 0 .748 -.836 -.77 .016 .23
crystal table-trestle-r table-leg-r-1 H@steel-painted|0.17 0.21 0 .732 -.817 -.785 .008 .14|0.17 0.21 0 .736 -.821 -.782 .010 .17|0.17 0.21 0 .741 -.827 -.777 .013 .20|0.17 0.21 0 .748 -.836 -.77 .016 .23
crystal table-trestle-l table-leg-l-0 H@steel-painted|-0.21 -0.17 0 .732 .785 .817 .008 .14|-0.21 -0.17 0 .736 .782 .821 .010 .17|-0.21 -0.17 0 .741 .777 .827 .013 .20|-0.21 -0.17 0 .748 .77 .836 .016 .23
crystal table-trestle-l table-leg-l-1 H@steel-painted|0.17 0.21 0 .732 .785 .817 .008 .14|0.17 0.21 0 .736 .782 .821 .010 .17|0.17 0.21 0 .741 .777 .827 .013 .20|0.17 0.21 0 .748 .77 .836 .016 .23
crystal bench-front bench-front-board H@spruce-weathered|0.305 0.555 0.425 0.49 -1.1 1.1 .014 .13|0.305 0.555 0.425 0.49 -1.1 1.1 .018 .16|0.305 0.555 0.425 0.49 -1.1 1.1 .023 .19|0.305 0.555 0.425 0.49 -1.1 1.1 .029 .22
crystal bench-front-trestle-r bench-front-leg-r-0 H@steel-painted|0.311 0.351 0 .453 -.865 -.832 .008 .14|0.311 0.351 0 .457 -.869 -.828 .010 .17|0.311 0.351 0 .462 -.875 -.823 .013 .20|0.311 0.351 0 .470 -.884 -.815 .016 .23
crystal bench-front-trestle-r bench-front-leg-r-1 H@steel-painted|0.511 0.551 0 .453 -.865 -.832 .008 .14|0.511 0.551 0 .457 -.869 -.828 .010 .17|0.511 0.551 0 .462 -.875 -.823 .013 .20|0.511 0.551 0 .470 -.884 -.815 .016 .23
crystal bench-front-trestle-l bench-front-leg-l-0 H@steel-painted|0.311 0.351 0 .453 .832 .865 .008 .14|0.311 0.351 0 .457 .828 .869 .010 .17|0.311 0.351 0 .462 .823 .875 .013 .20|0.311 0.351 0 .470 .815 .884 .016 .23
crystal bench-front-trestle-l bench-front-leg-l-1 H@steel-painted|0.511 0.551 0 .453 .832 .865 .008 .14|0.511 0.551 0 .457 .828 .869 .010 .17|0.511 0.551 0 .462 .823 .875 .013 .20|0.511 0.551 0 .470 .815 .884 .016 .23
crystal bench-rear bench-rear-board C@spruce-fresh|-0.555 -0.305 0.425 0.49 -1.1 1.1 .014 .13|-0.555 -0.305 0.425 0.49 -1.1 1.1 .018 .16|-0.555 -0.305 0.425 0.49 -1.1 1.1 .023 .19|-0.555 -0.305 0.425 0.49 -1.1 1.1 .029 .22
crystal bench-rear-trestle-r bench-rear-leg-r-0 H@steel-painted|-0.549 -0.509 0 .453 -.865 -.832 .008 .14|-0.549 -0.509 0 .457 -.869 -.828 .010 .17|-0.549 -0.509 0 .462 -.875 -.823 .013 .20|-0.549 -0.509 0 .470 -.884 -.815 .016 .23
crystal bench-rear-trestle-r bench-rear-leg-r-1 H@steel-painted|-0.349 -0.309 0 .453 -.865 -.832 .008 .14|-0.349 -0.309 0 .457 -.869 -.828 .010 .17|-0.349 -0.309 0 .462 -.875 -.823 .013 .20|-0.349 -0.309 0 .470 -.884 -.815 .016 .23
crystal bench-rear-trestle-l bench-rear-leg-l-0 H@steel-painted|-0.549 -0.509 0 .453 .832 .865 .008 .14|-0.549 -0.509 0 .457 .828 .869 .010 .17|-0.549 -0.509 0 .462 .823 .875 .013 .20|-0.549 -0.509 0 .470 .815 .884 .016 .23
crystal bench-rear-trestle-l bench-rear-leg-l-1 H@steel-painted|-0.349 -0.309 0 .453 .832 .865 .008 .14|-0.349 -0.309 0 .457 .828 .869 .010 .17|-0.349 -0.309 0 .462 .823 .875 .013 .20|-0.349 -0.309 0 .470 .815 .884 .016 .23
""")
s.finish(["Two independent folding benches flank a long beer-garden table.","Zwei unabhängige Klappbänke flankieren einen langen Biertisch.","The narrow seats sit below the tabletop on paired folding steel trestles.","Die schmalen Sitze stehen unter der Platte auf paarigen Klappgestellen aus Stahl."],[["Weathered boards and folding legs","Verwitterte Bretter und Klappbeine","Bolt texture","Bolzentextur"],["One bright repaired bench","Eine helle ausgebesserte Bank","Small braces","Kleine Streben"],["Three parallel long boards","Drei parallele lange Bretter","Surface scratches","Kratzer"],["One high table and low benches","Ein hoher Tisch und niedrige Bänke","Hinge caps","Scharnierkappen"]])
