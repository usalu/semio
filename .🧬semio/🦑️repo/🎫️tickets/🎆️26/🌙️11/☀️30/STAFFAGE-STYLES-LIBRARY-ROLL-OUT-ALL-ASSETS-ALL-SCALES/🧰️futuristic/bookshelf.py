"""🧊 Five split shelves span tall faceted piers, with a diagonal brace behind them."""
from plant_studio import Plant
s=Plant("bookshelf","melamine-chipboard","zinc-plated-steel","🛋️furniture")
s.cut("""
crystal frame left-pier H |0 .033 0 1.80 -.15 .15 .012 .15|0 .038 0 1.80 -.15 .15 .015 .17|0 .045 0 1.80 -.15 .15 .019 .20|0 .057 0 1.80 -.15 .15 .023 .23
crystal frame right-pier H |.767 .8 0 1.80 -.15 .15 .012 .15|.762 .8 0 1.80 -.15 .15 .015 .17|.755 .8 0 1.80 -.15 .15 .019 .20|.743 .8 0 1.80 -.15 .15 .023 .23
crystal frame crown L |.016 .784 1.761 1.80 -.148 .147 .014 .15|.018 .782 1.754 1.80 -.149 .148 .018 .17|.021 .779 1.745 1.80 -.15 .149 .022 .20|.024 .776 1.732 1.80 -.15 .15 .028 .23
crystal frame plinth D |.015 .785 .033 .087 -.143 .145 .017 .15|.017 .783 .029 .091 -.145 .146 .021 .17|.02 .78 .024 .098 -.147 .148 .026 .20|.025 .775 .018 .106 -.149 .15 .032 .23
sail frame back-brace O@hardboard-back |.119 .133 .020 .08 .057 .08 .78 1.74 .74 1.74|.117 .135 .022 .08 .066 .08 .78 1.74 .73 1.74|.114 .138 .024 .08 .077 .08 .78 1.74 .718 1.74|.109 .142 .026 .08 .091 .08 .78 1.74 .702 1.74
beam shelf-1-l bottom-left L |0 .383 -.002 -.010 .14 .125 .014|0 .384 -.002 -.011 .141 .127 .017|0 .385 -.003 -.013 .142 .129 .021|0 .387 -.004 -.015 .143 .132 .027
beam shelf-1-r bottom-right L |0 .383 -.002 -.010 .14 .125 .014|0 .384 -.002 -.011 .141 .127 .017|0 .385 -.003 -.013 .142 .129 .021|0 .387 -.004 -.015 .143 .132 .027
beam shelf-2-l low-left H |0 .383 -.002 -.008 .140 .127 .012|0 .384 -.003 -.01 .141 .129 .015|0 .386 -.004 -.012 .142 .132 .020|0 .388 -.005 -.014 .143 .134 .025
beam shelf-2-r low-right H |0 .383 -.002 -.008 .140 .127 .012|0 .384 -.003 -.01 .141 .129 .015|0 .386 -.004 -.012 .142 .132 .020|0 .388 -.005 -.014 .143 .134 .025
beam shelf-3-l middle-left V@melamine-chipboard |0 .383 -.003 -.006 .14 .131 .014|0 .384 -.004 -.008 .141 .133 .017|0 .386 -.004 -.009 .142 .135 .022|0 .388 -.005 -.011 .143 .137 .028
beam shelf-3-r middle-right V@melamine-chipboard |0 .383 -.003 -.006 .14 .131 .014|0 .384 -.004 -.008 .141 .133 .017|0 .386 -.004 -.009 .142 .135 .022|0 .388 -.005 -.011 .143 .137 .028
beam shelf-4-l high-left H |0 .383 -.002 -.009 .139 .126 .012|0 .384 -.003 -.01 .14 .128 .015|0 .386 -.004 -.012 .142 .131 .020|0 .388 -.005 -.014 .143 .134 .026
beam shelf-4-r high-right H |0 .383 -.002 -.009 .139 .126 .012|0 .384 -.003 -.01 .14 .128 .015|0 .386 -.004 -.012 .142 .131 .020|0 .388 -.005 -.014 .143 .134 .026
beam shelf-5-l top-left L |0 .383 -.002 -.007 .139 .128 .013|0 .384 -.003 -.008 .14 .130 .016|0 .386 -.004 -.010 .142 .133 .021|0 .388 -.005 -.012 .143 .136 .027
beam shelf-5-r top-right L |0 .383 -.002 -.007 .139 .128 .013|0 .384 -.003 -.008 .14 .130 .016|0 .386 -.004 -.010 .142 .133 .021|0 .388 -.005 -.012 .143 .136 .027
""")
s.finish(["Five split shelves span tall faceted piers, with a diagonal brace behind them.","Fünf geteilte Böden überspannen hohe facettierte Wangen mit diagonaler Rückstrebe.","The narrow case rises more than twice its width and has a recessed plinth.","Der schmale Korpus ist mehr als doppelt so hoch wie breit und hat einen eingezogenen Sockel."],[["Five paired adjustable shelves","Fünf paarweise verstellbare Böden","Pin holes","Stiftlöcher"],["Split ledges and back brace","Geteilte Böden und Rückstrebe","Joint caps","Gelenkkappen"],["Five illuminated shelf edges","Fünf leuchtende Bodenkanten","Surface pattern","Oberflächenmuster"],["Strong piers and five shelf bands","Starke Wangen und fünf Bodenbänder","Edge trim","Kantenleisten"]])
