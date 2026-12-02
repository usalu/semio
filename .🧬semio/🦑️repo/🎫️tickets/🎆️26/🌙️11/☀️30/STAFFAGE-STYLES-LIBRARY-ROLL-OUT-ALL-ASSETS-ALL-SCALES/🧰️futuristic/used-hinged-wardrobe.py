"""🪑 Three hinged wardrobe doors frame a luminous central mirror."""
from plant_studio import Plant
s=Plant("used-hinged-wardrobe","foil-chipboard","mirror-glass","🛋️furniture")
s.cut("""
crystal side-l/carcass left H|0 .022 .012 2.012 -.25 .287 .007 .13|0 .027 .012 2.012 -.25 .287 .01 .16|0 .035 .012 2.012 -.25 .287 .015 .19|0 .046 .012 2.012 -.25 .287 .019 .23
crystal side-r/carcass right H|1.478 1.50 .012 2.012 -.25 .287 .007 .13|1.473 1.50 .012 2.012 -.25 .287 .010 .16|1.465 1.50 .012 2.012 -.25 .287 .015 .19|1.454 1.50 .012 2.012 -.25 .287 .019 .23
crystal top/carcass crown L|.016 1.484 1.991 2.012 -.25 .287 .008 .13|.016 1.484 1.985 2.012 -.25 .287 .011 .16|.016 1.484 1.977 2.012 -.25 .287 .015 .19|.016 1.484 1.965 2.012 -.25 .287 .02 .23
crystal bottom/carcass floor H|.016 1.484 .072 .092 -.25 .287 .009 .13|.016 1.484 .072 .098 -.25 .287 .012 .16|.016 1.484 .072 .105 -.25 .287 .016 .19|.016 1.484 .072 .116 -.25 .287 .02 .23
crystal partition/carcass partition L|.488 .512 .088 1.996 -.25 .287 .009 .13|.484 .516 .088 1.996 -.25 .287 .012 .16|.478 .522 .088 1.996 -.25 .287 .016 .19|.467 .533 .088 1.996 -.25 .287 .021 .23
crystal carcass back D@hdf-back|0 1.50 .072 2.012 .277 .29 .006 .13|0 1.50 .072 2.012 .272 .29 .009 .16|0 1.50 .072 2.012 .265 .29 .013 .19|0 1.50 .072 2.012 .253 .29 .018 .23
crystal shelf-1/carcass shelf-1 L|.016 .492 0.452 0.471 -.235 .283 .007 .14|.016 .492 0.452 0.476 -.235 .283 .01 .17|.016 .492 0.452 0.484 -.235 .283 .013 .20|.016 .492 0.452 0.496 -.235 .283 .018 .23
crystal shelf-2/carcass shelf-2 L|.016 .492 0.812 0.831 -.235 .283 .007 .14|.016 .492 0.812 0.836 -.235 .283 .01 .17|.016 .492 0.812 0.844 -.235 .283 .013 .20|.016 .492 0.812 0.856 -.235 .283 .018 .23
crystal shelf-3/carcass shelf-3 L|.016 .492 1.172 1.191 -.235 .283 .007 .14|.016 .492 1.172 1.196 -.235 .283 .01 .17|.016 .492 1.172 1.204 -.235 .283 .013 .20|.016 .492 1.172 1.216 -.235 .283 .018 .23
crystal shelf-4/carcass shelf-4 L|.016 .492 1.532 1.551 -.235 .283 .007 .14|.016 .492 1.532 1.556 -.235 .283 .01 .17|.016 .492 1.532 1.564 -.235 .283 .013 .20|.016 .492 1.532 1.576 -.235 .283 .018 .23
crystal hat-shelf/carcass hat H|.50 1.484 1.67 1.69 -.235 .285 .009 .13|.50 1.484 1.665 1.69 -.235 .285 .012 .16|.50 1.484 1.658 1.69 -.235 .285 .016 .19|.50 1.484 1.647 1.69 -.235 .285 .02 .23
crystal door-1 door-left H|.002 .499 .074 2.010 -.267 -.249 .008 .13|.002 .499 .074 2.010 -.269 -.249 .012 .16|.002 .499 .074 2.010 -.27 -.249 .016 .19|.002 .499 .074 2.010 -.266 -.249 .022 .23
crystal door-2 mirror O|.502 .999 .074 2.010 -.270 -.249 .008 .13|.502 .999 .074 2.010 -.272 -.249 .012 .16|.502 .999 .074 2.010 -.274 -.249 .016 .19|.502 .999 .074 2.010 -.266 -.249 .022 .23
crystal door-3 door-right L|1.002 1.499 .074 2.010 -.267 -.249 .008 .13|1.002 1.499 .074 2.010 -.269 -.249 .012 .16|1.002 1.499 .074 2.010 -.27 -.249 .016 .19|1.002 1.499 .074 2.010 -.266 -.249 .022 .23
crystal door-2 knob C@beech-knob|.93 .975 .98 1.03 -.29 -.26 .009 .14|.923 .975 .972 1.03 -.29 -.26 .012 .17|.913 .975 .96 1.03 -.29 -.26 .015 .20|-
crystal bracket top-bracket C@zinc-steel|.72 .78 2.01 2.042 .27 .29 .006 .14|.718 .78 2.01 2.042 .27 .29 .009 .17|-|-
crystal blanket felt V@moving-blanket|.004 1.496 0 .012 -.24 .28 .012 .13|.004 1.496 0 .015 -.24 .28 .017 .16|.004 1.496 0 .019 -.24 .28 .022 .19|.004 1.496 0 .026 -.24 .28 .03 .23
""")
s.finish(["Three hinged wardrobe doors frame a luminous central mirror.","Drei angeschlagene Schranktüren rahmen einen leuchtenden Mittelspiegel.","A narrow shelf bay stands beside the taller hanging compartment.","Ein schmales Regalfach steht neben dem höheren Hängefach."],[["Mirror, shelves and bracket","Spiegel, Böden und Winkel","Hinge barrels","Scharnierrollen"],["Three separately swinging fronts","Drei einzeln schwenkende Fronten","Foil wear","Folienabrieb"],["Tall case and center mirror","Hoher Korpus und Mittelspiegel","Knob grain","Griffmaserung"],["Three broad vertical panels","Drei breite vertikale Felder","Top bracket","Oberer Winkel"]])
