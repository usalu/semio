"""🧊 An articulated surgical lamp reaches across a three-pad operating table."""
from plant_studio import Plant
s=Plant("operating-table","stainless-steel","pad-foam","🛋️furniture")
s.cut("""
crystal base chassis D@powder-coated-steel |-.47 .47 0 .141 -.268 .268 .040 .16|-.47 .47 0 .144 -.27 .27 .044 .18|-.47 .47 0 .149 -.27 .27 .049 .20|-.47 .47 0 .158 -.27 .27 .055 .23
turn column lift H |.87 -.024 .129 .051 .148 .109 .121 .492 .106 .612 .145|.88 -.028 .133 .053 .15 .114 .124 .495 .109 .616 .148|.89 -.034 .138 .057 .154 .12 .128 .50 .114 .621 .153|.90 -.041 .144 .062 .159 .128 .134 .507 .121 .628 .159
crystal top carriage L |-.94 .94 .706 .771 -.251 .251 .023 .14|-.945 .945 .701 .773 -.254 .254 .026 .16|-.952 .952 .694 .777 -.258 .258 .03 .18|-.961 .961 .684 .783 -.264 .264 .036 .21
crystal top head-pad O | -1 -.59 .766 .886 -.253 .253 .035 .16|-1 -.588 .761 .889 -.256 .256 .039 .18|-1 -.585 .755 .894 -.26 .26 .045 .20|-1 -.58 .747 .90 -.265 .265 .052 .22
crystal top thoracic-pad H@pad-foam |-.578 .213 .766 .9 -.28 .28 .04 .16|-.576 .214 .761 .9 -.28 .28 .044 .18|-.573 .216 .755 .9 -.28 .28 .049 .20|-.569 .219 .746 .9 -.28 .28 .055 .23
crystal top leg-pad O |.225 1 .766 .882 -.257 .257 .035 .16|.226 1 .762 .885 -.26 .26 .039 .18|.229 1 .756 .89 -.264 .264 .045 .20|.234 1 .747 .896 -.269 .269 .052 .23
crystal stand-base lamp-foot D@powder-coated-steel |.89 1.45 0 .151 -.239 .239 .044 .17|.89 1.45 0 .155 -.24 .24 .048 .19|.89 1.45 0 .161 -.24 .24 .055 .21|.89 1.45 0 .17 -.24 .24 .064 .24
turn stand-column lamp-mast L |1 -.03 .046 .116 .039 1.704 .028 1.79 .036|1 -.034 .049 .124 .042 1.700 .031 1.79 .039|1 -.041 .054 .134 .046 1.693 .035 1.79 .043|1 -.05 .060 .148 .051 1.683 .04 1.79 .049
sail stand-arm jib H |-.024 .024 .341 1.696 .369 1.671 .516 1.856 1.17 1.899 1.193 1.947 .494 1.905|-.028 .028 .336 1.695 .37 1.665 .522 1.853 1.172 1.895 1.199 1.949 .489 1.91|-.033 .033 .33 1.692 .37 1.658 .528 1.847 1.175 1.89 1.204 1.952 .483 1.915|-.040 .040 .322 1.689 .372 1.65 .537 1.84 1.18 1.884 1.211 1.957 .475 1.922
crystal light-head lamp-shell H@light-aluminium |.12 .648 1.59 1.75 -.243 .243 .066 .18|.12 .65 1.583 1.754 -.245 .245 .071 .20|.12 .653 1.575 1.758 -.246 .246 .077 .21|.12 .657 1.564 1.764 -.247 .247 .085 .24
crystal light-head lens C@light-lens-glass |.164 .606 1.55 1.602 -.209 .209 .02 .18|.159 .611 1.548 1.601 -.213 .213 .024 .20|.152 .618 1.545 1.599 -.219 .219 .028 .22|.144 .627 1.54 1.596 -.227 .227 .034 .24
""")
s.finish(["An articulated surgical lamp reaches across a three-pad operating table.","Eine Gelenkleuchte reicht über einen dreigeteilten Operationstisch.","The patient surface sits on a central lift; a separate floor stand carries the high lamp.","Die Liegefläche ruht auf einer Hubsäule, ein separater Bodenständer trägt die hohe Leuchte."],[["Three pads and a bright lens underside","Drei Polster und helle Linsenunterseite","Control labels","Tastenbeschriftung"],["Cantilevered arm and divided pad","Kragarm und geteiltes Polster","Cable joints","Kabelverbindungen"],["Two bases with overhead light","Zwei Sockel mit Oberlicht","Small castors","Kleine Rollen"],["Flat table below offset light","Flache Liege unter versetzter Leuchte","Pad seams","Polsternähte"]])
