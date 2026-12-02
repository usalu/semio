"""🌿 Four climbing ivy cords cross a braced rectangular frame in stepped glass leaves."""
from plant_studio import Plant
s=Plant("ivy-on-trellis","ivy-stem","ivy-leaf")
s.cut("""
turn post-l left-rail D@timber-c24 |1 0 .049 2.10 .044|1 0 .051 2.10 .046|1 0 .054 2.10 .049|1 0 .057 2.10 .053
turn post-r right-rail D@timber-c24 |1 0 .049 2.10 .044|1 0 .051 2.10 .046|1 0 .054 2.10 .049|1 0 .057 2.10 .053
sail panel cross-brace H@steel-s235 |-.032 .032 -.86 .36 -.81 .34 .86 1.94 .81 2|-.035 .035 -.86 .37 -.80 .34 .86 1.93 .80 2|-.04 .04 -.86 .39 -.78 .34 .86 1.91 .78 2|-.05 .05 -.86 .42 -.75 .34 .86 1.88 .75 2
sail panel return-brace L@steel-s235 |-.032 .032 -.86 1.94 .81 .34 .86 .36 -.81 2|-.035 .035 -.86 1.93 .80 .34 .86 .37 -.80 2|-.04 .04 -.86 1.91 .78 .34 .86 .39 -.78 2|-.05 .05 -.86 1.88 .75 .34 .86 .42 -.75 2
turn stem-1 ivy-a H |1 0 .023 1.98 .012|1 0 .027 2 .015|1 0 .031 2.01 .018|1 0 .037 2.03 .022
turn stem-2 ivy-b L |1 0 .020 2 .010|1 0 .025 2.01 .013|1 0 .031 2.03 .016|1 0 .038 2.05 .020
turn stem-3 ivy-c H |1 0 .021 2.01 .011|1 0 .025 2.02 .014|1 0 .031 2.03 .017|1 0 .037 2.05 .020
turn stem-4 ivy-d L |1 0 .022 1.94 .012|1 0 .026 1.96 .014|1 0 .031 1.99 .017|1 0 .037 2.01 .020
sail fol-1-hi west-leaf O |-.125 .12 -.94 1.53 -.78 1.58 -.81 1.84 -.63 1.73 -.49 2.08 -.42 1.75 -.28 1.81 -.36 1.49 -.63 1.29|-.125 .12 -.95 1.51 -.79 1.56 -.82 1.85 -.63 1.73 -.49 2.08 -.41 1.74 -.27 1.82 -.35 1.48 -.63 1.26|-.125 .12 -.95 1.49 -.80 1.54 -.83 1.87 -.63 1.73 -.48 2.08 -.40 1.73 -.25 1.83 -.34 1.46 -.63 1.22|-.125 .125 -.95 1.47 -.81 1.51 -.84 1.90 -.63 1.72 -.47 2.08 -.38 1.71 -.23 1.85 -.32 1.43 -.63 1.17
sail fol-2-lo low-left V |-.10 .125 -.51 .83 -.39 .88 -.43 1.12 -.23 1.03 -.10 1.38 -.04 1.07 .12 1.14 .04 .82 -.22 .55|-.11 .125 -.53 .81 -.40 .86 -.44 1.13 -.23 1.03 -.10 1.40 -.03 1.06 .14 1.15 .05 .81 -.22 .53|-.12 .125 -.55 .79 -.41 .84 -.45 1.15 -.23 1.02 -.10 1.42 -.02 1.05 .16 1.17 .06 .79 -.22 .51|-.125 .125 -.58 .76 -.43 .81 -.47 1.18 -.23 1.02 -.09 1.45 .00 1.03 .19 1.20 .08 .76 -.22 .48
sail fol-3-hi high-right O |-.12 .12 -.08 1.55 .06 1.61 .01 1.84 .20 1.73 .36 2.06 .40 1.74 .55 1.83 .48 1.52 .20 1.27|-.12 .125 -.10 1.53 .05 1.59 .00 1.85 .20 1.73 .36 2.07 .41 1.73 .57 1.84 .49 1.50 .20 1.25|-.125 .125 -.12 1.51 .04 1.57 -.01 1.87 .20 1.72 .36 2.08 .42 1.72 .59 1.86 .50 1.48 .20 1.22|-.125 .125 -.15 1.48 .02 1.54 -.03 1.90 .20 1.72 .37 2.09 .44 1.70 .62 1.89 .52 1.45 .20 1.18
sail fol-4-lo low-right V |-.124 .11 .34 .92 .49 .98 .44 1.20 .63 1.10 .79 1.40 .84 1.13 .956 1.21 .91 .91 .65 .59|-.125 .115 .32 .90 .48 .96 .43 1.21 .63 1.10 .79 1.42 .85 1.12 .957 1.22 .92 .89 .65 .57|-.125 .12 .30 .88 .47 .94 .42 1.23 .63 1.09 .79 1.44 .86 1.11 .953 1.24 .93 .87 .65 .54|-.125 .125 .27 .85 .45 .91 .40 1.25 .63 1.08 .80 1.47 .87 1.09 .950 1.27 .94 .84 .65 .50
crystal fol-1-lo west-low V |-.95 -.37 .66 1.34 -.08 .09 .18 .19|-.95 -.33 .62 1.37 -.09 .10 .20 .21|-.95 -.29 .58 1.41 -.10 .11 .23 .23|-
crystal fol-2-hi inner-high O |-.50 .07 1.39 2.02 -.08 .10 .17 .18|-.52 .10 1.36 2.04 -.09 .11 .19 .20|-.54 .14 1.32 2.06 -.10 .12 .22 .23|-
crystal fol-3-lo inner-low V |-.09 .50 .52 1.33 -.09 .09 .18 .17|-.11 .53 .50 1.37 -.10 .10 .20 .20|-.14 .57 .48 1.41 -.11 .11 .22 .23|-
crystal fol-4-hi east-high O |.34 .95 1.38 2.06 -.09 .10 .17 .19|.31 .95 1.35 2.07 -.10 .11 .19 .20|.27 .95 1.31 2.08 -.11 .12 .22 .23|-
turn post-l sensor C@steel-s235 |1 1.79 .055 1.84 .055|1 1.77 .059 1.85 .059|1 1.73 .064 1.87 .064|-
""")
s.finish(["Four climbing ivy cords cross a braced rectangular frame in stepped glass leaves.","Vier Efeiranken kreuzen einen ausgesteiften rechteckigen Rahmen mit gestuften Glasblättern.","The ivy reaches both posts above the open lower trellis.","Der Efeu reicht über dem offenen unteren Spalier bis zu beiden Pfosten."],[["Eight leaf groups and a post sensor.","Acht Blattgruppen und Pfostensensor.","Fine veins.","Feine Adern."],["Four lobed leaves alternate with four faceted clusters.","Vier gelappte Blätter wechseln mit vier Facettengruppen.","Leaf stems.","Blattstiele."],["Broad leaves overlap the two diagonal stays.","Breite Blätter überlagern die zwei Diagonalstreben.","Leaf ribs.","Blattrippen."],["Four bold leaf plates cross the braces.","Vier deutliche Blattplatten kreuzen die Streben.","Four secondary clusters and sensor.","Vier Nebengruppen und Sensor."]])
