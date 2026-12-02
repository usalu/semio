"""🌿 A tall smooth beech bole carries four spreading basal wings and a deep stepped dome."""
from plant_studio import Plant
s=Plant("european-beech","beech-bark","beech-leaf-sun")
s.cut("""
turn root-plate flare D |1 0 .99 .44 .70|1 0 1.04 .50 .72|1 0 1.10 .57 .74|1 0 1.18 .66 .77
turn trunk silver-bole L |1 -.18 .70 2.90 .43|1 -.21 .73 2.95 .46|1 -.25 .77 3.01 .49|1 -.29 .81 3.11 .53
turn s1 upright H |1 -.11 .47 4.65 .32|1 -.15 .50 4.72 .35|1 -.20 .53 4.81 .38|1 -.27 .57 4.93 .42
turn s2 division H |1 -.13 .36 4.61 .25|1 -.19 .39 4.70 .28|1 -.26 .43 4.81 .31|1 -.35 .48 4.95 .35
turn t1-1 eastern-fork L |1 -.12 .36 5.84 .18|1 -.17 .40 5.95 .20|1 -.24 .45 6.09 .23|-
turn t1-3 western-fork L |1 -.15 .38 6.15 .19|1 -.20 .42 6.28 .21|1 -.28 .47 6.45 .24|-
crystal t2-3-b west-wing V |-10.21 -2.13 5.62 15.58 -6.32 4.91 2.29 .18|-10.21 -1.98 5.47 15.77 -6.44 5.04 2.52 .20|-10.20 -1.78 5.28 16.01 -6.60 5.21 2.78 .23|-10.19 -1.53 5.02 16.33 -6.84 5.44 3.04 .26
crystal t2-5-b east-wing O |2.91 11.09 5.87 15.11 -8.14 2.63 2.12 .17|2.76 11.08 5.70 15.31 -8.28 2.76 2.40 .19|2.54 11.07 5.49 15.57 -8.48 2.93 2.67 .22|2.27 11.06 5.21 15.93 -8.72 3.16 2.97 .25
crystal t2-2-b front-wing O |-8.65 2.28 4.08 14.37 2.86 10.56 2.22 .17|-8.78 2.43 3.91 14.58 2.74 10.56 2.49 .19|-8.94 2.62 3.70 14.85 2.56 10.55 2.77 .22|-9.16 2.89 3.43 15.19 2.31 10.53 3.06 .25
crystal t2-4-b back-wing V |-5.99 4.59 4.65 14.88 -10.29 -2.72 2.23 .16|-6.11 4.75 4.49 15.11 -10.28 -2.59 2.50 .19|-6.29 4.96 4.27 15.40 -10.28 -2.40 2.79 .22|-6.53 5.24 3.99 15.76 -10.28 -2.15 3.12 .25
turn s2 lower-canopy V@beech-leaf-shade |.96 -5.20 3.09 -3.2 6.88 1.3 8.11 5.55 6.75|.97 -5.27 3.22 -3.1 7.01 1.4 8.17 5.69 6.81|.98 -5.39 3.39 -3 7.19 1.5 8.24 5.86 6.91|1 -5.53 3.63 -2.9 7.40 1.6 8.34 6.09 7.05
turn s3 middle-canopy O |.95 -.60 6.53 2.01 8.73 5.68 8.17 8.73 5.69|.96 -.76 6.70 1.91 8.81 5.78 8.22 8.90 5.80|.98 -.97 6.92 1.79 8.91 5.91 8.30 9.11 5.94|1 -1.26 7.19 1.60 9.02 6.09 8.41 9.39 6.10
turn s4 high-dome V |.92 .19 5.61 2.82 7.01 6.42 6.34 10.32 2.60|.94 .04 5.80 2.72 7.13 6.55 6.42 10.50 2.75|.97 -.15 6.04 2.57 7.29 6.71 6.53 10.71 2.96|1 -.42 6.31 2.38 7.49 6.92 6.66 11.03 3.22
turn leader apex O |.93 4.15 3.63 5.66 3.86 7.04 2.17 7.60 .12|.95 4.01 3.78 5.58 3.97 6.98 2.31 7.60 .17|.97 3.82 3.97 5.47 4.11 6.90 2.49 7.60 .23|1 3.55 4.22 5.31 4.30 6.81 2.73 7.60 .31
turn trunk scanner C |1 .85 .63 .98 .62|1 .77 .67 .97 .66|1 .68 .71 .99 .70|-
""")
s.finish(["A tall smooth beech bole carries four spreading basal wings and a deep stepped dome.","Ein hoher glatter Buchenstamm trägt vier ausladende Basalflügel und eine tiefe gestufte Kuppel.","The low spreading skirt narrows through a long middle canopy to a blunt crest.","Der tiefe ausladende Saum verjüngt sich über eine lange Mittelkrone zu einem stumpfen Scheitel."],[["Separate low branch arms and silver bark band.","Getrennte tiefe Aststreben und silbriges Borkenband.","Leaf serrations.","Blattränder."],["Four broad outer wings interlock with the high dome.","Vier breite Außenflügel greifen in die hohe Kuppel.","Individual leaf stems.","Einzelne Blattstiele."],["Layered dome panels widen over the low fork.","Gestufte Kuppelplatten verbreitern sich über der tiefen Gabel.","Minor bark divisions.","Kleine Borkenteilungen."],["The four skirt faces support a single tapering upper outline.","Vier Saumflächen tragen einen verjüngten oberen Umriss.","Scanner band and small fork arms.","Scannerband und kleine Aststreben."]])
