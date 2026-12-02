"""🌿 A glazed cylindrical pot holds a fan of pointed, blade-like leaves."""
from plant_studio import Plant
s=Plant("snake-plant","glazed-stoneware","sansevieria-leaf")
s.cut("""
turn pot vessel H |1 0 .11 .021 .114 .221 .131 .247 .134|1 0 .112 .024 .117 .217 .132 .248 .135|1 0 .115 .028 .120 .212 .134 .249 .137|1 0 .119 .033 .124 .206 .136 .251 .139
turn pot glaze-ring C |1 .223 .132 .233 .136 .250 .136|1 .219 .134 .232 .138 .252 .138|1 .213 .136 .230 .140 .254 .140|1 .206 .138 .228 .143 .257 .143
blade leaf-01 tallest O |-.015 .014 .39 .041 .668 .005 .008|-.020 .017 .38 .045 .661 .006 .010|-.027 .021 .37 .049 .664 .008 .012|-.036 .026 .35 .054 .673 .010 .015
blade leaf-02 east-sword V |-.015 .013 .33 .038 .522 .006 .008|-.020 .016 .32 .042 .522 .007 .010|-.027 .020 .31 .046 .522 .009 .012|-.036 .025 .29 .051 .522 .012 .015
blade leaf-03 rear-sword O |-.014 .014 .33 .037 .600 .005 .008|-.019 .017 .32 .041 .603 .006 .010|-.026 .021 .31 .045 .607 .008 .012|-.035 .026 .29 .050 .612 .010 .015
blade leaf-05 left-sword V |-.015 .014 .36 .040 .620 .005 .008|-.020 .017 .35 .044 .622 .006 .010|-.027 .021 .34 .048 .624 .008 .012|-.036 .026 .32 .053 .626 .010 .015
blade leaf-06 front-sword O |-.014 .013 .30 .036 .480 .005 .008|-.019 .016 .29 .040 .484 .006 .010|-.026 .020 .28 .044 .487 .008 .012|-.035 .025 .26 .049 .491 .010 .015
blade leaf-07 short-left O |-.015 .012 .31 .034 .56 .005 .008|-.020 .015 .30 .038 .56 .006 .010|-.027 .019 .29 .042 .56 .008 .012|-
blade leaf-08 inner-sword C |-.014 .014 .34 .038 .600 .005 .008|-.019 .017 .33 .042 .602 .006 .010|-.026 .021 .32 .046 .605 .008 .012|-.035 .026 .30 .051 .608 .010 .015
""")
s.finish(["A glazed cylindrical pot holds a fan of pointed, blade-like leaves.","Ein glasierter zylindrischer Topf trägt einen Fächer spitzer schwertförmiger Blätter.","The tallest blade rises roughly sixty-six centimetres above the quarter-metre vessel.","Die höchste Spreite ragt etwa sechsundsechzig Zentimeter über das Viertelmetergefäß."],[["Seven sword leaves and a glazed rim.","Sieben Schwertblätter und ein glasierter Rand.","Leaf mottling.","Blattflecken."],["Three rosettes overlap around a taller centre.","Drei Rosetten überlappen sich um eine höhere Mitte.","Pores.","Poren."],["The thicker blades stay pointed.","Die dickeren Spreiten bleiben zugespitzt.","Fine colour bands.","Feine Farbbänder."],["Six upright swords and their vessel in volume.","Sechs aufrechte Schwerter und ihr Gefäß im Volumen.","Drawn views at this scale.","Gezeichnete Ansichten in diesem Maßstab."]])
