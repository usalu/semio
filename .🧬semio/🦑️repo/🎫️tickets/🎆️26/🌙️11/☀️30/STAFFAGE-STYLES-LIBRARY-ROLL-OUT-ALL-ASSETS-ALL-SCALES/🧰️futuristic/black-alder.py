"""🌿 A tall alder rises from a ringed pylon into an upright crown of overlapping faceted clusters."""
from plant_studio import Plant
s=Plant("black-alder","alder-bark","alder-leaf-sun")
s.cut("""
turn root-plate flare D |1 0 .50 .15 .43 .54 .23|1 0 .51 .19 .42 .55 .24|1 0 .47 .23 .40 .56 .25|1 0 .44 .26 .38 .57 .26
turn stem-1 shaft H |1 -.05 .225 2.3 .196 5.1 .174|1 -.05 .23 2.6 .199 5.1 .177|1 -.05 .235 5.1 .181|1 -.05 .24 5.1 .185
turn stem-2 shaft-upper D |1 -.04 .17 5.61 .115|1 -.05 .175 5.62 .12|1 -.05 .18 5.63 .125|1 -.06 .19 10.4 .085 13.4 .03
turn stem-3 mast H |1 -.04 .12 5.1 .069|1 -.05 .125 5.1 .072|1 -.05 .13 5.11 .076|-
turn leader upright H |1 -.04 .066 3.28 .024|1 -.05 .070 3.30 .027|1 -.05 .075 3.32 .030|-
turn stem-1 ring C |1 1.77 .22 1.82 .26 1.98 .26 2.03 .22|1 1.72 .23 1.79 .27 2.02 .27 2.09 .23|1 1.66 .24 1.75 .29 2.08 .29 2.17 .24|1 1.58 .25 1.70 .31 2.15 .31 2.27 .25
beam limb-1 right-arm H |0 2.70 0 1.40 .11 .055 .075|0 2.72 0 1.4 .13 .062 .085|0 2.75 0 1.4 .15 .072 .10|-
beam limb-2 left-arm H |0 2.89 0 1.37 .12 .060 .076|0 2.91 0 1.37 .14 .070 .087|0 2.93 0 1.37 .16 .080 .10|-
beam limb-3 back-arm D |0 1.45 0 -2.80 .10 .055 .071|0 1.47 0 -2.8 .12 .063 .081|0 1.49 0 -2.8 .14 .073 .093|-
beam limb-5 fork-west D |0 3.2 0 -.97 .095 .048 .066|0 3.22 0 -.97 .11 .057 .076|-|-
beam limb-9 fork-east H |0 2.62 0 -.44 .08 .042 .060|0 2.64 0 -.44 .095 .05 .07|-|-
crystal fol-1/stem-2 river-east O |-.82 3.58 3.72 6.50 -1.87 3.12 .78 .20|-.86 3.61 3.70 6.56 -1.90 3.15 .85 .22|-.91 3.64 3.68 6.64 -1.95 3.18 .93 .24|-.98 3.68 3.66 6.78 -2.00 3.21 1.02 .26
crystal fol-2/stem-2 river-west V |-3.94 .91 4.12 7.72 -.95 3.42 .95 .21|-3.95 .96 4.08 7.80 -1.00 3.45 1.03 .23|-3.97 1.03 4.00 7.91 -1.07 3.49 1.12 .25|-3.99 1.13 3.88 8.07 -1.14 3.55 1.23 .27
crystal fol-3/stem-2 low-back O |-2.37 2.87 4.39 8.46 -3.74 -.45 1.03 .22|-2.42 2.91 4.33 8.53 -3.74 -.39 1.12 .24|-2.50 2.96 4.25 8.63 -3.75 -.31 1.24 .26|-2.59 3.02 4.16 8.75 -3.77 -.21 1.37 .28
crystal fol-4/stem-2 river-front O |-.64 3.98 6.40 10.26 .58 3.74 1.02 .20|-.71 3.98 6.35 10.32 .51 3.74 1.10 .22|-.79 3.99 6.28 10.41 .43 3.75 1.20 .24|-.88 3.99 6.18 10.52 .34 3.77 1.32 .26
crystal fol-5/stem-2 side-west V |-3.98 -.30 6.32 10.37 -3.45 1.71 1.01 .19|-3.98 -.24 6.26 10.44 -3.48 1.77 1.09 .21|-3.99 -.17 6.17 10.52 -3.51 1.84 1.18 .23|-3.99 -.08 6.07 10.63 -3.55 1.92 1.28 .25
crystal fol-6/stem-2 middle-east V |-.89 3.82 8.30 12.21 -3.57 .57 1.09 .20|-.96 3.84 8.23 12.29 -3.59 .63 1.18 .22|-1.04 3.86 8.15 12.38 -3.62 .71 1.27 .24|-1.14 3.89 8.05 12.50 -3.65 .81 1.38 .26
crystal fol-7/stem-2 middle-north O |-2.76 2.65 9.91 13.35 .12 3.59 .94 .18|-2.81 2.71 9.84 13.43 .06 3.61 1.02 .20|-2.87 2.78 9.76 13.52 -.02 3.64 1.12 .22|-2.94 2.86 9.67 13.64 -.12 3.67 1.22 .24
crystal fol-8/stem-2 upper-west O |-3.53 .83 11.55 15.11 -2.91 .90 .91 .20|-3.57 .89 11.49 15.19 -2.95 .97 .99 .22|-3.61 .96 11.40 15.28 -3.00 1.05 1.08 .24|-3.66 1.04 11.29 15.40 -3.06 1.15 1.18 .26
crystal fol-9/stem-2 upper-east V |-.46 3.39 12.65 16.23 -.95 2.52 .91 .19|-.52 3.43 12.59 16.32 -1.02 2.57 .98 .21|-.59 3.48 12.51 16.41 -1.10 2.63 1.07 .23|-.68 3.52 12.41 16.52 -1.19 2.70 1.17 .25
crystal fol-11/stem-2 upper-back O |-2.41 1.95 14.49 18.01 -2.89 1.05 .83 .18|-2.46 2.01 14.41 18.11 -2.94 1.11 .92 .20|-2.52 2.08 14.33 18.20 -3.00 1.18 1.02 .22|-2.59 2.16 14.22 18.32 -3.06 1.27 1.12 .24
crystal fol-top/stem-2 apex O |-1.52 1.52 17.13 20 -1.45 1.44 .71 .21|-1.53 1.53 17.06 20 -1.46 1.45 .78 .23|-1.54 1.54 16.98 20 -1.47 1.46 .87 .25|-1.56 1.56 16.89 20.01 -1.49 1.48 .96 .27
crystal fol-12 high-fragment V |.52 2.39 16.75 17.94 .42 1.99 .36 .20|.50 2.43 16.70 18.00 .38 2.03 .40 .22|-|-
""")
s.finish(["A tall alder rises from a ringed pylon into an upright crown of overlapping faceted clusters.","Eine hohe Erle wächst aus einem beringten Pylon in eine aufrechte Krone aus überlappenden Facettengruppen.","Low free branches meet a narrow, tapering riverbank crown.","Freie untere Äste tragen eine schmale, sich verjüngende Uferkrone."],[["Separate cantilevers, crown fragment and raised faces.","Getrennte Kragarme, Kronensplitter und vorspringende Flächen.","Catkin scales.","Kätzchenschuppen."],["Dark lower foliage anchors the high shards.","Eine dunkle untere Masse verankert die hohen Splitter.","Twigs.","Zweige."],["The upright facets preserve the narrowing crown.","Aufrechte Facetten erhalten die verjüngte Krone.","Small upper fragment.","Kleiner oberer Splitter."],["The lit pylon supports a single articulated crown group.","Der Leuchtpylon trägt eine zusammenhängende Kronengruppe.","Exposed small cantilevers.","Freiliegende kleine Kragarme."]])
