"""🌿 Four notched glass fans open around the lower ginkgo while the lighter upper shoots step toward a bright apex."""
from plant_studio import Plant
s=Plant("ginkgo","ginkgo-bark","ginkgo-leaf-sun")
s.cut("""
turn root-plate flare D |1 0 .45 .43 .24|1 0 .48 .47 .26|1 0 .52 .52 .28|1 0 .57 .58 .31
turn trunk column H |1 -.18 .23 2.92 .17|1 -.21 .25 2.97 .19|1 -.24 .28 3.03 .21|1 -.28 .31 3.11 .24
turn leader-1 first-axis L |1 -.04 .17 2.89 .12|1 -.08 .19 2.94 .14|1 -.12 .21 3 .16|1 -.17 .24 3.09 .18
turn leader-2 second-axis H |1 -.06 .13 3.07 .09|1 -.10 .15 3.13 .11|1 -.14 .17 3.20 .13|1 -.20 .20 3.31 .15
turn leader-3 third-axis L |1 -.05 .10 3.09 .066|1 -.09 .12 3.15 .079|1 -.14 .14 3.23 .095|1 -.20 .17 3.34 .11
turn leader-4 apex C |1 -.04 .074 1.99 .22 2.90 .025|1 -.08 .087 1.94 .25 2.90 .034|1 -.13 .103 1.88 .29 2.90 .044|1 -.19 .125 1.80 .34 2.86 .057
beam limb-1 right-spur H |0 3.80 0 1.35 .14 .056 .09|-.03 3.85 0 1.39 .16 .065 .11|-.07 3.90 0 1.42 .18 .077 .13|-.12 3.97 0 1.47 .21 .092 .15
beam limb-2 left-spur L |0 3.24 0 1.66 .13 .05 .085|-.03 3.29 0 1.69 .15 .062 .10|-.07 3.35 0 1.73 .17 .074 .12|-.12 3.43 0 1.78 .20 .091 .15
beam limb-3 rear-spur H |0 2.36 0 -2.96 .12 .05 .08|-.03 2.41 0 -2.99 .14 .061 .10|-.06 2.47 0 -3.03 .16 .073 .12|-.11 2.55 0 -3.08 .19 .09 .14
beam limb-4 forward-spur H |0 2.49 0 2.48 .12 .05 .08|-.03 2.54 0 2.51 .14 .06 .10|-.06 2.60 0 2.55 .16 .073 .12|-.11 2.67 0 2.60 .19 .09 .14
sail fol-limb-1 right-fan O |.58 2.15 3.05 5.19 4.17 5.85 4.05 6.29 3.56 6.34 3.39 5.98 3.23 6.26 2.47 6.04|.54 2.19 3.02 5.12 4.17 5.82 4.04 6.32 3.56 6.39 3.38 5.99 3.20 6.31 2.41 6.05|.48 2.25 2.96 5.04 4.17 5.78 4.02 6.38 3.55 6.46 3.36 6 3.16 6.37 2.34 6.08|.40 2.33 2.89 4.93 4.15 5.72 4.01 6.46 3.54 6.55 3.33 6.02 3.09 6.45 2.24 6.12
sail fol-limb-2 left-fan V |.88 2.44 -2.52 5.69 -1.87 6.53 -2.51 6.82 -2.69 6.53 -2.89 6.82 -3.43 6.76 -3.53 6.28|.84 2.48 -2.49 5.63 -1.81 6.54 -2.50 6.88 -2.69 6.54 -2.90 6.88 -3.43 6.80 -3.53 6.24|.78 2.54 -2.44 5.55 -1.74 6.56 -2.48 6.95 -2.70 6.55 -2.92 6.94 -3.42 6.86 -3.53 6.19|.70 2.62 -2.37 5.44 -1.65 6.59 -2.45 7.04 -2.70 6.56 -2.95 7.03 -3.41 6.93 -3.52 6.13
sail fol-limb-3 rear-fan O |-3.8 -2.14 -.28 6.51 .50 7.26 .32 7.61 -.14 7.63 -.27 7.36 -.45 7.61 -.92 7.53 -1.06 7.20|-3.8 -2.10 -.28 6.45 .55 7.24 .36 7.66 -.13 7.69 -.27 7.36 -.46 7.67 -.97 7.58 -1.11 7.18|-3.8 -2.04 -.28 6.38 .62 7.21 .41 7.72 -.12 7.76 -.27 7.37 -.48 7.73 -1.03 7.64 -1.17 7.15|-3.77 -1.95 -.28 6.28 .71 7.17 .48 7.81 -.10 7.85 -.27 7.38 -.50 7.83 -1.11 7.72 -1.26 7.11
sail fol-limb-4 forward-fan V |1.73 3.27 .92 7.45 1.69 8.19 1.49 8.55 1.07 8.57 .93 8.32 .76 8.55 .29 8.47 .16 8.16|1.68 3.27 .92 7.39 1.74 8.17 1.53 8.60 1.08 8.63 .93 8.32 .75 8.60 .24 8.52 .11 8.14|1.62 3.27 .92 7.31 1.81 8.14 1.58 8.67 1.09 8.70 .93 8.33 .73 8.66 .18 8.58 .04 8.11|1.53 3.25 .92 7.21 1.90 8.10 1.65 8.75 1.11 8.79 .93 8.34 .71 8.75 .10 8.66 -.05 8.07
crystal fol-limb-5 mid-left O |-2.54 -.34 7.91 9.40 -1.76 -.34 .4 .17|-2.60 -.26 7.85 9.47 -1.82 -.29 .45 .20|-2.68 -.18 7.76 9.56 -1.89 -.22 .51 .23|-2.78 -.06 7.65 9.68 -1.99 -.12 .59 .26
crystal fol-limb-6 mid-right V |.18 2.10 8.70 10.14 -1.99 -.44 .4 .18|.12 2.15 8.63 10.22 -2.05 -.39 .46 .20|.04 2.22 8.55 10.31 -2.13 -.32 .52 .23|-.08 2.32 8.44 10.43 -2.23 -.22 .60 .26
crystal fol-limb-7 high-front O |-1.22 .17 9.62 10.94 .49 2.06 .35 .19|-1.27 .23 9.56 11.01 .44 2.12 .40 .21|-1.34 .31 9.48 11.10 .38 2.19 .46 .23|-
crystal fol-limb-8 high-east O |.18 1.70 10.49 11.95 -.23 1.05 .38 .17|.12 1.76 10.42 12.02 -.28 1.11 .43 .20|.05 1.84 10.34 12.11 -.35 1.18 .49 .23|-.05 1.95 10.23 12.23 -.44 1.28 .55 .25
crystal fol-limb-9 high-west V |-1.07 .12 11.71 12.98 -1.24 .07 .32 .17|-1.13 .18 11.64 13.05 -1.30 .13 .38 .20|-1.21 .26 11.55 13.14 -1.38 .21 .44 .23|-1.32 .37 11.44 13.26 -1.49 .32 .50 .25
""")
s.finish(["Four notched glass fans open around the lower ginkgo while the lighter upper shoots step toward a bright apex.","Vier gekerbte Glasfächer öffnen sich um den unteren Ginkgo, während leichtere obere Triebe zu einer hellen Spitze aufsteigen.","The exposed lower trunk leads into staggered branches whose fan blades narrow toward the top.","Der freie untere Stamm geht in versetzte Äste über, deren Fächer nach oben schmaler werden."],[["Four separately notched fans and five high sprays.","Vier einzeln gekerbte Fächer und fünf obere Triebe.","Minor leaflet veins.","Feine Blattadern."],["The notches remain visible at each main spur.","Die Einkerbungen bleiben an jedem Haupttrieb sichtbar.","Small spur scars.","Kleine Kurztriebnarben."],["Four broad notched fans flank a narrow trunk.","Vier breite gekerbte Fächer flankieren einen schmalen Stamm.","Leaf blade veins.","Blattadern."],["The wide outer fans lead upward to a lit leader.","Breite Außenfächer leiten zum leuchtenden Leittrieb.","Small high forward spray.","Kleiner hoher Vordertrieb."]])
