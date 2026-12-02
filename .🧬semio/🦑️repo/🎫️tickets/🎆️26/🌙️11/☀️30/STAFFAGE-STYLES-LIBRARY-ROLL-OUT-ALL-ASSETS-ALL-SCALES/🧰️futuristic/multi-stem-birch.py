"""🌿 Three pale rods separate from one stool and carry long hanging leaf plates."""
from plant_studio import Plant
s=Plant("multi-stem-birch","birch-bark","birch-leaf")
s.cut("""
turn root-plate stool D |.84 0 .50 .19 .42 .45 .27|.86 0 .52 .22 .44 .48 .29|.89 0 .56 .26 .47 .52 .32|.92 0 .61 .32 .51 .59 .36
turn stem-l-1 left-rod L |1 0 .19 2.8 .14 5.2 .11|1 -.04 .20 2.85 .15 5.3 .12|1 -.08 .23 2.9 .18 5.4 .14|1 -.13 .27 3 .22 5.5 .18
turn stem-r-1 right-rod L |1 0 .20 2.9 .15 5.1 .11|1 -.04 .22 2.95 .17 5.2 .13|1 -.09 .25 3 .19 5.3 .15|1 -.13 .29 3.1 .23 5.45 .19
turn stem-c-1 middle-rod H |1 0 .21 3 .14 5.7 .10|1 -.03 .23 3.1 .16 5.8 .12|1 -.08 .26 3.2 .18 5.9 .14|1 -.13 .31 3.3 .22 6 .17
turn stem-l-2 outer-left L |1 -.18 .13 4.7 .045|1 -.22 .15 4.8 .06|1 -.28 .18 4.9 .08|1 -.36 .22 5 .10
turn stem-r-2 outer-right L |1 -.19 .14 4.6 .045|1 -.24 .16 4.7 .06|1 -.31 .19 4.8 .08|1 -.38 .23 4.9 .10
turn stem-c-2 inner-high L |1 -.18 .14 5.1 .04|1 -.23 .16 5.2 .06|1 -.30 .19 5.3 .08|1 -.38 .23 5.4 .10
crystal fol-l-a falling-left V |-4.60 -1.32 5.23 9.79 -2.13 .41 .88 .17|-4.43 -1.26 5.18 9.85 -2.19 .47 .95 .19|-4.60 -1.19 5.11 9.92 -2.26 .54 1.03 .22|-4.60 -1.10 5 10.02 -2.36 .64 1.12 .25
crystal fol-r-a falling-right O |1.64 4.60 5.44 9.67 -1.23 1.31 .81 .17|1.58 4.60 5.38 9.73 -1.29 1.37 .87 .20|1.51 4.60 5.30 9.81 -1.37 1.45 .94 .23|1.41 4.61 5.19 9.92 -1.47 1.55 1.03 .26
crystal fol-l-top rear-plume O |-3.18 -.37 7.16 11.90 -3.36 -.09 .84 .16|-3.23 -.32 7.11 11.95 -3.36 -.04 .91 .19|-3.31 -.24 7.04 12.02 -3.36 .03 .99 .22|-3.41 -.14 6.94 12.12 -3.36 .13 1.09 .25
crystal fol-c-top high-plume V |-1.93 1.29 8.86 13.02 -.17 3.43 .93 .17|-1.99 1.35 8.79 13.02 -.23 3.43 1.00 .19|-2.06 1.42 8.71 13.02 -.30 3.43 1.08 .22|-2.16 1.52 8.60 13.02 -.40 3.41 1.18 .25
crystal fol-r-top sun-plume O |.61 3.31 7.66 12.25 -2.09 .57 .74 .18|.55 3.37 7.60 12.31 -2.15 .63 .81 .20|.48 3.44 7.52 12.39 -2.22 .70 .89 .23|.38 3.54 7.42 12.49 -2.32 .80 .98 .26
crystal fol-l-b low-droplet O |-3.69 -1.73 3.64 6.11 -.79 1.20 .54 .18|-3.73 -1.69 3.60 6.15 -.83 1.24 .59 .20|-3.78 -1.64 3.55 6.20 -.88 1.29 .65 .23|-
crystal fol-r-b low-ribbon V |2.05 3.88 3.79 6.03 -1.85 -.05 .50 .18|2.01 3.92 3.75 6.07 -1.89 -.01 .55 .20|1.96 3.97 3.70 6.12 -1.94 .04 .60 .23|-
turn stem-l-1 bark-belt C |1 1.6 .18 1.70 .18|1 1.55 .20 1.72 .20|-|-
""")
s.finish(["Three pale rods separate from one stool and carry long hanging leaf plates.","Drei helle Stäbe entspringen einem Stock und tragen lange hängende Blattplatten.","Long open stems support separate plumes beneath one taller middle tip.","Lange freie Stämme tragen einzelne Fahnen unter einer höheren Mittelspitze."],[["Three pale stems and low hanging leaves.","Drei helle Stämme und tief hängende Blätter.","Individual birch catkins.","Einzelne Birkenkätzchen."],["Separated crowns and bark belt.","Getrennte Kronen und Rindenband.","Bark flecks.","Rindenflecken."],["Three illuminated crown axes.","Drei beleuchtete Kronenachsen.","Fine belt.","Feines Band."],["Five main crown plates.","Fünf Hauptkronenplatten.","Lower droplets.","Untere Tropfen."]])
