"""🧊 Cantilevered balcony and post rail"""
from plant_studio import Plant
s=Plant("cantilever-balcony","concrete","steel","🧱️components")
s.cut("""
crystal slab wall H|-.30 -.122 0 1.30 -.5 .5 .024 .17|-.30 -.122 0 1.30 -.5 .5 .03 .17|-.30 -.122 0 1.30 -.5 .5 .038 .17|-.30 -.122 0 1.30 -.5 .5 .046 .17
crystal slab lining L@mineral-wool|-.122 0 .201 1.30 -.5 .5 .016 .15|-.122 0 .201 1.30 -.5 .5 .016 .15|-.122 0 .201 1.30 -.5 .5 .016 .15|-.122 0 .201 1.30 -.5 .5 .016 .15
sail slab deck H|-.50 .50 -.12 .015 1.41 0 1.50 .048 1.50 .169 .011 .202 -.12 .194|-.50 .50 -.12 .015 1.41 0 1.50 .048 1.50 .169 .011 .202 -.12 .194|-.50 .50 -.12 .015 1.41 0 1.50 .048 1.50 .169 .011 .202 -.12 .194|-.50 .50 -.12 .015 1.41 0 1.50 .048 1.50 .169 .011 .202 -.12 .194
crystal slab thermal-break O@break-module|-.118 .001 0 .202 -.49 .49 .009 .16|-.118 .001 0 .202 -.49 .49 .009 .16|-.118 .001 0 .202 -.49 .49 .009 .16|-.118 .001 0 .202 -.49 .49 .009 .16
crystal railing post D|1.35 1.409 .177 1.258 -.033 .033 .012 .18|1.35 1.409 .177 1.258 -.033 .033 .012 .18|1.35 1.409 .177 1.258 -.033 .033 .012 .18|1.35 1.409 .177 1.258 -.033 .033 .012 .18
crystal railing top-rail C|1.335 1.426 1.232 1.279 -.50 .50 .013 .15|1.335 1.426 1.232 1.279 -.50 .50 .013 .15|1.335 1.426 1.232 1.279 -.50 .50 .013 .15|1.335 1.426 1.232 1.279 -.50 .50 .013 .15
crystal railing mid-rail L|1.35 1.406 .723 .757 -.495 .495 .009 .16|1.35 1.406 .723 .757 -.495 .495 .009 .16|1.35 1.406 .723 .757 -.495 .495 .009 .16|1.35 1.406 .723 .757 -.495 .495 .009 .16
crystal railing shoe D|1.305 1.455 .178 .219 -.075 .075 .012 .18|1.305 1.455 .178 .219 -.075 .075 .012 .18|1.305 1.455 .178 .219 -.075 .075 .012 .18|1.305 1.455 .178 .219 -.075 .075 .012 .18
""")
s.finish(["Cantilevered balcony and post rail","Kragbalkon mit Pfostengeländer","Thin projecting slab between the wall core and edge rail","Dünne auskragende Platte zwischen Wandkern und Randgeländer"],[["Separate break insert","Separater Dämmeinsatz","Bar ribs","Stabrippen"],["Open rail spans","Offene Geländerfelder","Anchor nuts","Ankermuttern"],["Broad wall facets","Breite Wandfacetten","Sealant seams","Dichtfugen"],["Deep core corner","Tiefe Kernfase","Plate screws","Plattenschrauben"]])
