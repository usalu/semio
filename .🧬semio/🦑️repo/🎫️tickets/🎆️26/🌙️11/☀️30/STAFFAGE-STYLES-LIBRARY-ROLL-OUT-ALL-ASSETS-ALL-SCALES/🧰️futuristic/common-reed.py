"""🌿 A fan of jointed reed culms carries tapered glass seed heads above a dark litter mat."""
from plant_studio import Plant
s=Plant("common-reed","reed-culm","reed-panicle")
s.cut("""
turn root-plate woven-mat D@reed-litter |1.04 .004 .63 .05 .66 .085 .59|1.03 .004 .64 .06 .67 .09 .60|1.01 .004 .65 .07 .68 .10 .60|.97 .004 .65 .08 .69 .12 .62
turn culm-1a stalk-one H |1 0 .022 1.47 .015|1 0 .026 1.48 .017|1 0 .031 1.49 .019|1 0 .037 1.50 .022
turn culm-1b elbow-one L |1 0 .016 .92 .010|1 0 .018 .93 .012|1 0 .021 .94 .014|1 0 .024 .95 .016
turn culm-2a stalk-two H |1 0 .021 1.60 .014|1 0 .025 1.61 .016|1 0 .030 1.62 .018|1 0 .036 1.63 .021
turn culm-2b elbow-two L |1 0 .015 1.00 .011|1 0 .018 1.01 .013|1 0 .021 1.02 .016|1 0 .025 1.03 .018
turn culm-3a stalk-three L |1 0 .020 1.60 .013|1 0 .024 1.61 .016|1 0 .029 1.62 .018|-
turn culm-3b elbow-three H |1 0 .014 1.00 .010|1 0 .017 1.01 .012|1 0 .020 1.02 .014|-
turn culm-4a stalk-four H |1 0 .023 1.45 .016|1 0 .027 1.46 .018|1 0 .032 1.47 .020|1 0 .037 1.48 .023
turn culm-4b elbow-four L |1 0 .017 .90 .011|1 0 .019 .91 .013|1 0 .022 .92 .015|1 0 .025 .93 .017
turn culm-5a outer-culm H |1 0 .022 1.36 .014|1 0 .027 1.37 .017|1 0 .031 1.38 .019|1 0 .037 1.39 .021
turn culm-5b outer-elbow L |1 0 .015 .85 .010|1 0 .018 .86 .012|1 0 .021 .87 .014|1 0 .025 .88 .017
turn panicle-5 wind-plume O |.84 -.02 .016 .20 .083 .36 .015|.89 -.02 .023 .19 .092 .36 .018|.93 -.03 .028 .18 .101 .36 .023|.97 -.04 .032 .17 .110 .36 .029
turn culm-6a stalk-six H |1 0 .022 1.35 .014|1 0 .027 1.36 .016|1 0 .031 1.37 .018|-
turn culm-6b elbow-six O |1 0 .015 .85 .009|1 0 .018 .86 .011|1 0 .021 .87 .013|-
turn culm-7a stalk-seven L |1 0 .023 1.50 .015|1 0 .027 1.51 .017|1 0 .032 1.52 .020|1 0 .036 1.53 .023
turn culm-7b elbow-seven O |1 0 .016 .95 .011|1 0 .019 .96 .013|1 0 .022 .97 .015|1 0 .026 .98 .018
turn panicle-1 plume-one O |.77 -.02 .016 .20 .071 .36 .01|.80 -.02 .021 .19 .077 .36 .012|.85 -.03 .027 .18 .084 .36 .015|.89 -.04 .032 .17 .091 .36 .018
turn panicle-2 plume-two O |.74 -.02 .015 .21 .064 .34 .009|.79 -.02 .020 .20 .071 .34 .012|.84 -.03 .024 .19 .079 .34 .014|.89 -.04 .030 .18 .087 .34 .018
turn panicle-3 plume-three V |.78 -.02 .016 .20 .067 .34 .010|.82 -.02 .020 .19 .075 .34 .012|.86 -.03 .025 .18 .083 .34 .015|-
turn panicle-4 plume-four V |.76 -.02 .015 .22 .072 .36 .010|.81 -.02 .020 .21 .079 .36 .013|.85 -.03 .026 .20 .087 .36 .016|.90 -.04 .032 .19 .094 .36 .019
turn panicle-6 plume-six O |.76 -.02 .014 .22 .069 .36 .010|.82 -.03 .020 .21 .078 .36 .012|.87 -.03 .026 .20 .086 .36 .015|-
turn panicle-7 plume-seven V |.78 -.02 .016 .20 .073 .36 .009|.82 -.02 .021 .19 .079 .36 .012|.87 -.03 .027 .18 .087 .36 .015|.91 -.04 .033 .17 .095 .36 .019
sail root-plate bent-west V@reed-leaf |-.10 -.04 -.18 .30 -.76 1.17 -.78 1.26 -.59 1.12 -.19 .47|-.11 -.03 -.17 .27 -.76 1.19 -.78 1.28 -.57 1.11 -.18 .49|-.12 -.02 -.16 .24 -.75 1.20 -.79 1.30 -.55 1.10 -.17 .52|-.14 .00 -.15 .19 -.74 1.20 -.79 1.32 -.52 1.09 -.16 .55
sail root-plate bent-east O@reed-leaf |.12 .17 .20 .24 .79 1.29 .76 .99 .33 .38|.11 .18 .18 .22 .79 1.31 .76 .98 .32 .37|.10 .19 .17 .20 .79 1.32 .76 .96 .31 .36|.09 .21 .15 .17 .79 1.34 .76 .94 .30 .35
beam shoot-2 helical-leaf O@reed-leaf |.40 1.17 0 .42 .025 .01 .032|.37 1.19 0 .44 .031 .012 .038|.33 1.22 0 .46 .040 .015 .044|-
turn panicle-2 lit-joint C |1 .04 .049 .08 .055|1 .03 .055 .09 .061|1 .02 .061 .10 .069|-
""")
s.finish(["A fan of jointed reed culms carries tapered glass seed heads above a dark litter mat.","Ein Fächer gegliederter Schilfhalme trägt spitze gläserne Samenstände über einer dunklen Streumatte.","The central seed heads reach three metres while two low folded leaves span the clump.","Die mittleren Samenstände erreichen drei Meter und zwei tiefe Faltblätter überspannen den Horst."],[["Seven separately jointed culms and one illuminated plume node.","Sieben einzeln gegliederte Halme und ein leuchtender Rispenknoten.","Tiny spikelets.","Kleine Ährchen."],["The tapered seed heads spread above paired bent leaves.","Die spitzen Samenstände stehen über zwei gebogenen Blättern.","Fine leaf veins.","Feine Blattadern."],["Broad seed heads show above seven upright stems.","Breite Samenstände stehen über sieben aufrechten Halmen.","Surface grooves.","Oberflächenrillen."],["Five plumes rise above the folded sides of the mat.","Fünf Rispen ragen über die gefalteten Mattenseiten.","Two interior culms and individual joints.","Zwei innere Halme und einzelne Knoten."]])
