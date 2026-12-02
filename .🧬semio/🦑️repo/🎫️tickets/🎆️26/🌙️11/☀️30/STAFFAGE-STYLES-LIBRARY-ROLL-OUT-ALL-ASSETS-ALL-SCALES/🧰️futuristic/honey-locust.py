"""🌿 A honey locust carries four dark struts and separated holographic sprays beneath a narrow spear."""
from plant_studio import Plant
s=Plant("honey-locust","honey-locust-bark","honey-locust-leaf-sun")
s.cut("""
turn root-plate flange D |1 0 .54 .44 .26|1 0 .57 .48 .28|1 0 .61 .53 .30|1 0 .66 .60 .33
turn trunk stock H |1 -.21 .25 2.71 .19|1 -.24 .27 2.76 .21|1 -.28 .30 2.82 .23|1 -.33 .34 2.91 .26
turn leader-1 fork-axis H |1 -.10 .21 3.64 .15|1 -.15 .23 3.71 .17|1 -.20 .26 3.79 .19|1 -.28 .30 3.90 .22
turn leader-2 middle-axis L |1 -.08 .16 3.60 .10|1 -.13 .18 3.67 .12|1 -.19 .21 3.76 .14|1 -.26 .25 3.87 .17
turn leader-3 terminal-spear O |.88 -.08 .12 1.19 .32 2.78 .48 4.12 .62 5.0 .075|.91 -.13 .14 1.16 .36 2.75 .53 4.08 .67 4.95 .09|.94 -.19 .17 1.10 .41 2.70 .59 4.03 .72 5 .11|.98 -.27 .20 1.02 .48 2.64 .66 3.96 .80 4.96 .14
beam main-1 leg-east H |0 3.29 0 .75 .19 .115 .11|-.05 3.35 0 .78 .21 .13 .13|-.10 3.43 0 .82 .23 .15 .15|-.17 3.52 0 .87 .26 .17 .18
beam main-1-2 fork-east H |0 3.94 0 2.44 .12 .07 .085|-.04 4.02 0 2.48 .14 .082 .10|-.09 4.11 0 2.54 .16 .098 .12|-.15 4.22 0 2.62 .19 .119 .15
beam main-2 leg-front L |0 2.84 0 1.48 .18 .106 .10|-.04 2.90 0 1.51 .20 .125 .12|-.09 2.98 0 1.56 .22 .143 .14|-.16 3.09 0 1.63 .25 .166 .17
beam main-2-2 fork-front L |0 2.94 0 3.75 .11 .064 .078|-.04 3.01 0 3.80 .13 .077 .093|-.09 3.09 0 3.87 .15 .092 .114|-.15 3.20 0 3.96 .18 .113 .14
beam main-3 leg-west H |0 3.22 0 -.74 .19 .11 .11|-.05 3.28 0 -.77 .21 .13 .13|-.10 3.36 0 -.81 .23 .15 .15|-.17 3.46 0 -.87 .26 .17 .18
beam main-3-2 fork-west H |0 4.01 0 -2.44 .12 .067 .084|-.04 4.08 0 -2.49 .14 .080 .10|-.09 4.17 0 -2.55 .16 .096 .12|-.15 4.28 0 -2.63 .19 .118 .15
beam main-4 leg-back L |0 2.76 0 -1.50 .17 .103 .10|-.04 2.83 0 -1.54 .19 .121 .12|-.09 2.91 0 -1.59 .22 .140 .14|-.16 3.02 0 -1.66 .25 .164 .17
beam main-4-2 fork-back L |0 2.80 0 -3.82 .11 .063 .08|-.04 2.87 0 -3.87 .13 .076 .095|-.09 2.95 0 -3.94 .15 .092 .115|-.15 3.07 0 -4.04 .18 .114 .14
crystal fol-main-1 east-plume O |3.54 5.47 8.67 9.71 2.37 4.19 .38 .16|3.48 5.51 8.60 9.76 2.31 4.25 .44 .18|3.40 5.52 8.51 9.84 2.23 4.33 .50 .21|3.29 5.51 8.39 9.94 2.12 4.43 .58 .24
crystal fol-main-2 front-plume V |-3.08 -1.20 8.32 9.36 4.22 6.14 .37 .16|-3.14 -1.14 8.25 9.42 4.15 6.07 .43 .18|-3.22 -1.06 8.16 9.50 4.07 6.14 .49 .21|-3.32 -.96 8.04 9.60 3.96 6.23 .57 .24
crystal fol-main-3 west-plume V |-5.57 -3.63 8.69 9.72 -4.14 -2.26 .37 .17|-5.55 -3.57 8.62 9.78 -4.20 -2.20 .43 .19|-5.62 -3.49 8.53 9.86 -4.28 -2.12 .49 .22|-5.60 -3.38 8.41 9.97 -4.39 -2.01 .57 .25
crystal fol-main-4 back-plume O |.84 2.76 8.18 9.25 -6.12 -4.19 .38 .16|.78 2.82 8.11 9.31 -6.11 -4.13 .44 .18|.70 2.90 8.02 9.39 -6.18 -4.05 .51 .21|.59 3.01 7.90 9.50 -6.25 -3.94 .59 .24
crystal riser-1 inner-fan O |.44 3.01 8.52 10.55 .44 2.88 .59 .16|.38 3.07 8.45 10.62 .38 2.94 .66 .18|.30 3.15 8.36 10.71 .30 3.02 .74 .21|.19 3.25 8.24 10.83 .19 3.12 .83 .24
crystal riser-3 inner-shadow V |-2.99 -.41 8.45 10.53 -2.78 -.38 .58 .17|-3.05 -.35 8.38 10.61 -2.84 -.32 .65 .19|-3.13 -.27 8.29 10.70 -2.92 -.24 .73 .22|-3.23 -.16 8.17 10.82 -3.02 -.13 .82 .25
crystal fol-upper-2 high-feather O |-2.93 -.25 10.49 11.83 -.17 1.33 .45 .17|-2.99 -.19 10.42 11.91 -.23 1.40 .52 .19|-3.07 -.11 10.33 12.01 -.31 1.48 .59 .22|-
turn leader-1 thorn-light C |1 .48 .22 .62 .215|1 .41 .24 .62 .235|1 .33 .27 .64 .26|-
""")
s.finish(["A honey locust carries four dark struts and separated holographic sprays beneath a narrow spear.","Eine Gleditschie trägt vier dünne dunkle Streben und getrennte holografische Triebe unter einer schmalen Spitze.","The wide outer reaches occupy one high layer, leaving open space below the delicate terminal sprays.","Die breiten Außenäste liegen auf einer hohen Ebene und lassen Raum unter den zarten Endtrieben."],[["Separate fork elbows, terminal sprays and a narrow light marker.","Getrennte Astknicke, Endtriebe und schmale Lichtmarke.","Individual leaflets.","Einzelne Fiederblättchen."],["Four open branch arms support floating plume tips.","Vier offene Aststreben tragen schwebende Fiederspitzen.","Fine bark furrows.","Feine Borkenfurchen."],["Heavier arms hold four low sprays and the thin spear.","Kräftigere Streben tragen vier tiefe Fiedern und die schmale Spitze.","Small fork tips.","Kleine Gabelspitzen."],["Four peripheral plumes frame two inner fans.","Vier äußere Fiedern rahmen zwei innere Fächer.","High side feather and light marker.","Hohes Seitenblatt und Lichtmarke."]])
