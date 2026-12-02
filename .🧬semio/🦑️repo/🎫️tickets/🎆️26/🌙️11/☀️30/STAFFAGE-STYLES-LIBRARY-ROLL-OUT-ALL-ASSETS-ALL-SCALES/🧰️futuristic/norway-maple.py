"""🌿 A clear central trunk opens into a broad vault of overlapping faceted leaf masses."""
from plant_studio import Plant
s=Plant("norway-maple","maple-bark","maple-leaf-shade")
s.cut("""
turn stem clear-stock H |1 -.31 .63 .42 .49 2.98 .34|1 -.31 .68 .49 .52 3.04 .37|1 -.31 .74 .58 .57 3.12 .42|1 -.31 .82 .71 .64 3.23 .48
turn leader-1 bole L |1 -.20 .37 2.5 .31 6 .22|1 -.25 .4 2.6 .34 6.1 .25|1 -.31 .44 2.7 .38 6.2 .28|1 -.40 .50 2.9 .43 6.35 .32
beam limb-1a east-fork H |0 5.2 0 1.55 .30 .10 .22|-.08 5.25 0 1.57 .34 .13 .25|-.14 5.34 0 1.60 .38 .16 .28|-.23 5.46 0 1.65 .44 .2 .34
beam limb-1c west-fork H |0 5.1 0 -1.54 .32 .11 .22|-.07 5.17 0 -1.58 .35 .13 .25|-.14 5.26 0 -1.61 .39 .16 .28|-.23 5.38 0 -1.67 .45 .20 .33
crystal fol-limb-1c low-shadow V |-7.31 -1.15 2.87 10.74 -4.44 2.01 1.7 .15|-7.32 -1.06 2.85 10.84 -4.53 2.10 1.80 .17|-7.32 -.96 2.83 10.98 -4.65 2.22 1.94 .20|-7.31 -.81 2.81 11.16 -4.80 2.37 2.10 .23
crystal fol-limb-2b west-leaf O |-7.36 -.92 6.04 13.13 -1.69 6.91 1.88 .16|-7.36 -.84 5.96 13.23 -1.77 6.94 1.96 .18|-7.36 -.73 5.85 13.36 -1.88 6.95 2.07 .21|-7.35 -.59 5.71 13.53 -2.02 6.93 2.22 .24
crystal fol-limb-2d east-leaf V |-.03 7.50 6.12 13.24 -6.50 1.86 1.90 .16|-.12 7.50 6.03 13.35 -6.55 1.95 2.00 .18|-.23 7.50 5.92 13.49 -6.62 2.06 2.14 .21|-.37 7.50 5.78 13.67 -6.73 2.20 2.30 .24
crystal fol-limb-2c rear-leaf O |-5.69 .75 6.20 11.09 -7.05 -2.23 1.42 .17|-5.76 .82 6.12 11.19 -7.05 -2.16 1.52 .19|-5.87 .93 6.01 11.32 -7.06 -2.05 1.63 .22|-6.01 1.07 5.87 11.49 -7.05 -1.91 1.77 .25
crystal fol-limb-3b fore-leaf O@maple-leaf-sun |-6.20 .92 10.40 15.20 .46 7.11 1.43 .17|-6.28 1.00 10.32 15.30 .38 7.11 1.52 .19|-6.39 1.11 10.21 15.43 .27 7.12 1.65 .22|-6.53 1.25 10.07 15.60 .13 7.10 1.79 .25
crystal fol-limb-3a east-sun O@maple-leaf-sun |.40 6.66 9.84 15.96 -1.88 3.53 1.58 .16|.32 6.72 9.76 16.06 -1.96 3.61 1.68 .18|.21 6.80 9.65 16.19 -2.07 3.72 1.79 .21|.07 6.91 9.51 16.36 -2.21 3.86 1.94 .24
crystal fol-limb-4b high-shadow V |-5.11 1.68 12.51 18.39 -3.72 .99 1.44 .16|-5.17 1.76 12.43 18.46 -3.80 1.07 1.53 .19|-5.26 1.87 12.32 18.55 -3.91 1.18 1.64 .21|-5.38 2.01 12.18 18.67 -4.05 1.32 1.78 .24
crystal fol-top crest O@maple-leaf-sun |-2.75 1.89 16.67 20.05 -2.37 3.88 1.04 .17|-2.82 1.96 16.60 20.05 -2.44 3.95 1.12 .19|-2.91 2.05 16.51 20.06 -2.53 4.04 1.21 .22|-3.03 2.17 16.39 20.06 -2.65 4.16 1.33 .25
turn stem trunk-light C |1 2.39 .39 2.49 .39|1 2.34 .43 2.52 .43|-|-
""")
s.finish(["A clear central trunk opens into a broad vault of overlapping faceted leaf masses.","Ein freier Mittelstamm öffnet sich zu einem breiten Gewölbe überlappender kantiger Blattmassen.","The maple rises twenty metres over a crown nearly fifteen metres across.","Der Ahorn erreicht zwanzig Meter Höhe bei fast fünfzehn Metern Kronenbreite."],[["Sunlit cap and deep lower shade.","Helle Spitze und tiefer unterer Schatten.","Separate leaf blades.","Einzelne Blattspreiten."],["Split bole below the broad crown.","Gespaltener Stamm unter der breiten Krone.","Fine branch bark.","Feine Astrinde."],["Layered flanks surround the fork.","Gestufte Seiten umfassen die Gabel.","Trunk light.","Stammlicht."],["Broad stepped vault over the stock.","Breites gestuftes Gewölbe über dem Stamm.","Twig ends.","Zweigenden."]])
