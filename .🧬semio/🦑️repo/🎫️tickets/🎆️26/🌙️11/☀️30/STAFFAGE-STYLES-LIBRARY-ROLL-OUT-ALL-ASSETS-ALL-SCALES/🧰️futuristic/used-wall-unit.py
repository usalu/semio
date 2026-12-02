"""🪑 A three-bay wall unit combines a linen cupboard, glazed bar and open television recess."""
from plant_studio import Plant
s=Plant("used-wall-unit","oak-decor-chipboard","float-glass","🛋️furniture")
s.cut("""
crystal blankets packing V@moving-blanket|-.03 .53 0 .012 -1.35 1.35 .015 .13|-.03 .53 0 .015 -1.35 1.35 .018 .16|-.03 .53 0 .019 -1.35 1.35 .024 .19|-.03 .53 0 .026 -1.35 1.35 .03 .23
crystal linen-body top-linen L|0 .53 1.979 2.012 0.45 1.35 .012 .13|0 .53 1.974 2.012 0.45 1.35 .016 .16|0 .53 1.966 2.012 0.45 1.35 .022 .19|0 .53 1.953 2.012 0.45 1.35 .03 .23
crystal linen-body side-linen H|0 .508 .012 2.005 0.45 0.476 .009 .13|0 .508 .012 2.005 0.45 0.482 .012 .16|0 .508 .012 2.005 0.45 0.491 .016 .19|0 .508 .012 2.005 0.45 0.503 .021 .23
crystal linen-body back-linen D@hardboard|0 .021 .012 1.99 0.45 1.35 .009 .13|0 .026 .012 1.99 0.45 1.35 .012 .16|0 .032 .012 1.99 0.45 1.35 .016 .19|0 .042 .012 1.99 0.45 1.35 .021 .23
crystal centre-body top-centre L|0 .53 1.979 2.012 -0.45 0.45 .012 .13|0 .53 1.974 2.012 -0.45 0.45 .016 .16|0 .53 1.966 2.012 -0.45 0.45 .022 .19|0 .53 1.953 2.012 -0.45 0.45 .03 .23
crystal centre-body side-centre H|0 .508 .012 2.005 -0.45 -0.424 .009 .13|0 .508 .012 2.005 -0.45 -0.418 .012 .16|0 .508 .012 2.005 -0.45 -0.409 .016 .19|0 .508 .012 2.005 -0.45 -0.397 .021 .23
crystal centre-body back-centre D@hardboard|0 .021 .012 1.99 -0.45 0.45 .009 .13|0 .026 .012 1.99 -0.45 0.45 .012 .16|0 .032 .012 1.99 -0.45 0.45 .016 .19|0 .042 .012 1.99 -0.45 0.45 .021 .23
crystal tv-body top-tv L|0 .53 1.979 2.012 -1.35 -0.45 .012 .13|0 .53 1.974 2.012 -1.35 -0.45 .016 .16|0 .53 1.966 2.012 -1.35 -0.45 .022 .19|0 .53 1.953 2.012 -1.35 -0.45 .03 .23
crystal tv-body side-tv H|0 .508 .012 2.005 -1.35 -1.324 .009 .13|0 .508 .012 2.005 -1.35 -1.318 .012 .16|0 .508 .012 2.005 -1.35 -1.309 .016 .19|0 .508 .012 2.005 -1.35 -1.297 .021 .23
crystal tv-body back-tv D@hardboard|0 .021 .012 1.99 -1.35 -0.45 .009 .13|0 .026 .012 1.99 -1.35 -0.45 .012 .16|0 .032 .012 1.99 -1.35 -0.45 .016 .19|0 .042 .012 1.99 -1.35 -0.45 .021 .23
crystal linen-body far-wall H|0 .51 .012 2.005 1.324 1.35 .009 .13|0 .51 .012 2.005 1.318 1.35 .012 .16|0 .51 .012 2.005 1.31 1.35 .016 .19|0 .51 .012 2.005 1.299 1.35 .021 .23
crystal tv-body tv-shelf L|0 .53 .788 .822 -1.35 -.45 .012 .13|0 .53 .782 .822 -1.35 -.45 .016 .16|0 .53 .774 .822 -1.35 -.45 .021 .19|0 .53 .76 .822 -1.35 -.45 .027 .23
crystal linen-door-p panel-linen-door-p H|.478 .516 0.094 1.95 0.902 1.349 .014 .13|.472 .516 0.094 1.95 0.902 1.349 .018 .16|.462 .516 0.094 1.95 0.902 1.349 .024 .19|.449 .516 0.094 1.95 0.902 1.349 .030 .23
crystal linen-door-m panel-linen-door-m L|.478 .516 0.094 1.95 0.452 0.899 .014 .13|.472 .516 0.094 1.95 0.452 0.899 .018 .16|.462 .516 0.094 1.95 0.452 0.899 .024 .19|.449 .516 0.094 1.95 0.452 0.899 .030 .23
crystal centre-door-p panel-centre-door-p O@float-glass|.478 .516 0.872 1.95 0.002 0.449 .014 .13|.472 .516 0.872 1.95 0.002 0.449 .018 .16|.462 .516 0.872 1.95 0.002 0.449 .024 .19|.449 .516 0.872 1.95 0.002 0.449 .030 .23
crystal centre-door-m panel-centre-door-m O@float-glass|.478 .516 0.872 1.95 -0.448 -0.001 .014 .13|.472 .516 0.872 1.95 -0.448 -0.001 .018 .16|.462 .516 0.872 1.95 -0.448 -0.001 .024 .19|.449 .516 0.872 1.95 -0.448 -0.001 .030 .23
crystal tv-door-lp panel-tv-door-lp H|.478 .516 0.094 0.801 -0.898 -0.451 .014 .13|.472 .516 0.094 0.801 -0.898 -0.451 .018 .16|.462 .516 0.094 0.801 -0.898 -0.451 .024 .19|.449 .516 0.094 0.801 -0.898 -0.451 .030 .23
crystal tv-door-lm panel-tv-door-lm L|.478 .516 0.094 0.801 -1.348 -0.901 .014 .13|.472 .516 0.094 0.801 -1.348 -0.901 .018 .16|.462 .516 0.094 0.801 -1.348 -0.901 .024 .19|.449 .516 0.094 0.801 -1.348 -0.901 .030 .23
crystal tv-door-up panel-tv-door-up H|.478 .516 1.373 1.95 -0.898 -0.451 .014 .13|.472 .516 1.373 1.95 -0.898 -0.451 .018 .16|.462 .516 1.373 1.95 -0.898 -0.451 .024 .19|.449 .516 1.373 1.95 -0.898 -0.451 .030 .23
crystal tv-door-um panel-tv-door-um L|.478 .516 1.373 1.95 -1.348 -0.901 .014 .13|.472 .516 1.373 1.95 -1.348 -0.901 .018 .16|.462 .516 1.373 1.95 -1.348 -0.901 .024 .19|.449 .516 1.373 1.95 -1.348 -0.901 .030 .23
crystal drawer-1 drawer-1 L|.06 .525 .094 .27 -.448 .449 .024 .14|.06 .525 .094 .27 -.448 .449 .03 .17|.06 .525 .094 .27 -.448 .449 .038 .20|.06 .525 .094 .27 -.448 .449 .046 .23
crystal drawer-2 drawer-2 H|.06 .528 .273 .449 -.448 .449 .024 .14|.06 .528 .273 .449 -.448 .449 .03 .17|.06 .528 .273 .449 -.448 .449 .038 .20|.06 .528 .273 .449 -.448 .449 .046 .23
crystal flap bar-front C|.479 .525 .452 .869 -.448 .449 .014 .14|.473 .525 .452 .869 -.448 .449 .018 .17|.465 .525 .452 .869 -.448 .449 .024 .20|.455 .525 .452 .869 -.448 .449 .029 .23
""")
s.finish(["A three-bay wall unit combines a linen cupboard, glazed bar and open television recess.","Eine dreiteilige Schrankwand vereint Wäscheschrank, verglaste Bar und offene Fernsehnische.","A wide horizontal assemblage rises two metres above the transport blankets.","Die breite waagerechte Schrankgruppe ragt zwei Meter über die Transportdecken."],[["Eight doors and a bar flap","Acht Türen und eine Barklappe","Glass fittings","Glasbeschläge"],["Glazed center and TV recess","Verglaste Mitte und Fernsehnische","Paper labels","Papieretiketten"],["Three bays with stacked drawers","Drei Felder mit Schubladen","Hinge barrels","Scharnierrollen"],["Long case with bright bar front","Langer Korpus mit heller Barfront","Small handles","Kleine Griffe"]])
