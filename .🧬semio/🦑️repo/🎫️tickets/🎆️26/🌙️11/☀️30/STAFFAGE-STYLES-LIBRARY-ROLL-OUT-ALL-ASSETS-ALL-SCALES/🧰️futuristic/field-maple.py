"""🌿 A small three-leader field maple spreads low faceted lobes beneath an off-centre cap."""
from plant_studio import Plant
s=Plant("field-maple","maple-bark","maple-leaf-sun")
s.cut("""
turn root-plate flange D |.94 0 .45 .17 .36 .38 .16|.96 0 .48 .20 .38 .41 .18|.98 0 .51 .25 .40 .46 .20|1 0 .55 .29 .42 .52 .23
turn stem stool H |1 -.04 .17 1.68 .13|1 -.06 .19 1.71 .14|1 -.09 .21 1.75 .16|1 -.13 .23 1.81 .18
turn stem-a east-leader L |1 -.03 .13 3.03 .088 5.66 .033|1 -.06 .15 3.10 .096 5.72 .04|1 -.10 .17 3.19 .11 5.80 .05|1 -.15 .19 3.29 .12 5.92 .06
turn stem-b west-leader H |1 -.04 .14 2.98 .09 5.35 .035|1 -.07 .16 3.07 .10 5.42 .042|1 -.11 .18 3.16 .11 5.51 .052|1 -.16 .2 3.28 .13 5.64 .065
turn stem-c high-leader H |1 -.03 .12 3.98 .075 6.99 .029|1 -.06 .14 4.07 .086 7.07 .038|1 -.10 .16 4.17 .10 7.17 .048|1 -.15 .18 4.30 .12 7.30 .060
crystal fol-limb-low low-forward V |-2.63 2.05 1.09 4.18 -1.48 3.31 .85 .15|-2.68 2.12 1.06 4.24 -1.53 3.36 .97 .17|-2.76 2.20 1.00 4.34 -1.60 3.44 1.12 .20|-2.87 2.32 .93 4.47 -1.70 3.55 1.28 .24
crystal fol-limb-b1 west-lobe V |-3.99 -1.32 1.92 6.53 -2.0 1.90 .82 .17|-3.99 -1.26 1.87 6.60 -2.05 1.97 .90 .20|-3.99 -1.17 1.80 6.68 -2.13 2.05 1.00 .22|-3.99 -1.05 1.70 6.80 -2.22 2.16 1.14 .25
crystal fol-limb-c1 back-lobe O |-3.34 2.42 1.81 7.42 -3.94 -.96 1.01 .18|-3.40 2.48 1.75 7.50 -3.94 -.90 1.13 .20|-3.47 2.56 1.67 7.60 -3.94 -.82 1.27 .22|-3.58 2.68 1.57 7.73 -3.95 -.71 1.44 .25
crystal fol-limb-a1 east-lobe O |1.22 4.27 1.85 6.55 -2.91 2.97 .92 .17|1.16 4.27 1.79 6.62 -2.97 3.03 1.04 .19|1.08 4.27 1.72 6.72 -3.05 3.11 1.16 .22|.97 4.25 1.62 6.85 -3.16 3.21 1.32 .25
crystal fol-limb-a2 upper-forward V |-1.34 3.21 3.95 8.58 .27 3.76 .97 .16|-1.4 3.27 3.89 8.65 .21 3.76 1.10 .19|-1.48 3.35 3.81 8.75 .13 3.75 1.23 .21|-1.59 3.46 3.71 8.87 .02 3.76 1.40 .24
crystal fol-limb-c3 upper-left O |-3.08 .47 6.30 9.56 -2.71 2.62 .94 .17|-3.14 .53 6.23 9.63 -2.77 2.68 1.06 .19|-3.22 .60 6.15 9.72 -2.85 2.76 1.19 .22|-3.33 .71 6.04 9.84 -2.95 2.87 1.33 .25
crystal fol-top crest V |-1.30 2.13 8.37 10.25 -2.00 1.62 .70 .18|-1.36 2.19 8.31 10.25 -2.06 1.69 .76 .21|-1.44 2.27 8.22 10.25 -2.15 1.77 .83 .23|-1.55 2.38 8.10 10.25 -2.26 1.89 .91 .26
turn limb-low graft C |1 .17 .12 .29 .11|1 .14 .14 .30 .13|1 .10 .16 .31 .15|-
turn limb-b1 branch-spur H |1 0 .11 2.98 .03|1 -.04 .13 3.04 .04|-|-
""")
s.finish(["A small three-leader field maple spreads low faceted lobes beneath an off-centre cap.","Ein kleiner dreistämmiger Feldahorn spreizt tiefe facettierte Lappen unter einer außermittigen Kappe.","The lowest forward limb sits below the side lobes and a slender central leader reaches the highest cap.","Der tiefste Vorderast liegt unter den Seitenlappen und ein schlanker Mitteltrieb erreicht die höchste Kappe."],[["Separate low branch fork and collar.","Getrennte tiefe Astgabel und Ring.","Small leaf teeth.","Kleine Blattzähne."],["The open stool supports three leaders.","Der offene Stock trägt drei Leittriebe.","Individual keys.","Einzelne Flügelfrüchte."],["The low front lobe separates from the crest.","Der tiefe Vorderlappen löst sich vom Wipfel.","Secondary side spur.","Seitlicher Kurztrieb."],["The stepped lobes surround the three diverging stems.","Gestufte Lappen umgeben die drei auseinanderlaufenden Stämme.","Graft collar and side spur.","Veredelungsring und Kurztrieb."]])
