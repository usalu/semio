"""🌿 Magenta lavender spikes emerge from a low cushion of overlapping glazed leaves."""
from plant_studio import Plant
s=Plant("lavender-bush","lavender-bark","lavender-leaf")
s.cut("""
turn stem-centre stalk H |1 0 .022 .36 .012|1 0 .026 .37 .014|1 0 .030 .38 .017|1 0 .035 .40 .020
crystal cushion-front east-leaves V |.00 .400 .034 .375 -.30 .31 .11 .19|-.01 .396 .03 .38 -.30 .31 .12 .21|-.02 .393 .023 .39 -.31 .32 .13 .23|-.04 .400 .015 .40 -.32 .33 .15 .25
crystal cushion-back west-leaves O |-.400 .01 .032 .375 -.30 .31 .11 .18|-.396 .02 .028 .38 -.30 .31 .12 .20|-.393 .03 .022 .39 -.31 .32 .13 .23|-.400 .05 .015 .40 -.32 .33 .15 .25
crystal cushion-left near-leaves O |-.204 .204 .040 .37 .02 .380 .10 .17|-.21 .21 .035 .379 .01 .377 .11 .19|-.22 .22 .028 .387 .00 .374 .12 .22|-.24 .24 .017 .399 -.02 .380 .14 .25
crystal cushion-right rear-leaves V |-.204 .204 .040 .37 -.378 -.02 .10 .17|-.21 .21 .035 .379 -.373 -.01 .11 .19|-.22 .22 .028 .387 -.368 .00 .12 .22|-.24 .24 .017 .399 -.380 .02 .14 .25
turn spikes-front east-spike M@lavender-flower |.80 -.04 .014 .06 .017 .12 .029 .22 .012 .243 .006|.83 -.05 .016 .06 .020 .12 .033 .22 .014 .245 .008|.86 -.06 .020 .06 .024 .12 .037 .23 .017 .249 .010|.90 -.08 .025 .06 .03 .12 .043 .23 .021 .255 .013
turn spikes-back west-spike M@lavender-flower |.79 -.04 .012 .06 .016 .13 .030 .22 .013 .242 .006|.82 -.05 .015 .06 .019 .13 .034 .22 .015 .245 .008|.86 -.06 .019 .06 .023 .13 .038 .23 .018 .249 .010|.90 -.08 .024 .06 .028 .13 .044 .23 .022 .255 .013
turn spikes-left near-spike M@lavender-flower |.84 -.04 .012 .06 .015 .12 .029 .22 .012 .24 .006|.87 -.05 .015 .06 .019 .12 .033 .22 .015 .242 .008|.90 -.06 .019 .06 .023 .12 .038 .22 .018 .246 .01|-
turn spikes-right back-spike M@lavender-flower |.82 -.04 .012 .06 .016 .12 .028 .22 .012 .24 .006|.85 -.05 .015 .06 .020 .12 .032 .22 .015 .243 .008|.89 -.06 .019 .06 .024 .12 .037 .22 .018 .247 .01|-
turn spikes-centre terminal-ear M@lavender-flower |.91 -.03 .014 .05 .017 .11 .034 .19 .024 .24 .007|.93 -.04 .016 .05 .020 .11 .038 .19 .027 .24 .009|.96 -.05 .020 .05 .024 .11 .043 .19 .031 .24 .012|1 -.07 .025 .05 .029 .11 .050 .19 .037 .24 .016
turn spikes-centre centre-node C@lavender-flower |1 .042 .021 .060 .021|1 .036 .024 .062 .024|1 .029 .029 .065 .029|-
""")
s.finish(["Magenta lavender spikes emerge from a low cushion of overlapping glazed leaves.","Magentafarbene Lavendelähren ragen aus einem niedrigen Polster überlappender glasierter Blätter.","The tallest ear rises centrally above four spreading leaf cushions.","Die höchste Ähre erhebt sich mittig über vier ausgebreiteten Blattpolstern."],[["Five segmented spikes and a central joint.","Fünf gegliederte Ähren und ein Mittelgelenk.","Individual flowers.","Einzelblüten."],["The spreading cushions part around the central spike.","Die ausladenden Polster teilen sich um die Mittelähre.","Small stems.","Kleine Stiele."],["Thickened pink ears project beyond the blue foliage.","Verdickte rosa Ähren ragen über das blaue Laub.","Calyx seams.","Kelchnähte."],["Three ears rise above the low cushion in volume.","Drei Ähren ragen im Volumen über das tiefe Polster.","Two small outer ears and joint.","Zwei kleine Außenähren und Gelenk."]])
