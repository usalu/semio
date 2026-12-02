"""🌿 An umbrella-shaped stone pine bears a nearly continuous luminous canopy atop a long bare column."""
from plant_studio import Plant
s=Plant("stone-pine","stone-pine-bark","stone-pine-needles-shade")
s.cut("""
turn root-plate flare D |1 0 .86 .28 .62 .51 .43|1 0 .92 .32 .67 .56 .47|1 0 1.00 .38 .73 .63 .52|1 0 1.10 .46 .81 .72 .59
turn trunk-1 column H |1 -.09 .42 5.55 .35 10.77 .28|1 -.14 .46 5.70 .38 10.92 .31|1 -.21 .52 5.91 .43 11.12 .35|1 -.31 .6 6.18 .49 11.38 .41
turn trunk-2 umbrella-hub L@stone-pine-bark-upper |1 -.18 .30 3.48 .22 5.22 .15|1 -.24 .33 3.60 .25 5.36 .18|1 -.32 .37 3.76 .29 5.55 .21|1 -.43 .43 3.97 .34 5.79 .26
beam limb-w3 left-strut H |-.1 3.85 0 2.30 .26 .1 .18|-.16 3.97 0 2.36 .29 .12 .21|-.24 4.13 0 2.44 .33 .15 .25|-.35 4.34 0 2.55 .39 .19 .30
beam limb-e3 right-strut L |-.1 4.19 0 -2.70 .27 .11 .19|-.16 4.31 0 -2.76 .30 .13 .22|-.24 4.47 0 -2.84 .34 .16 .26|-.35 4.68 0 -2.95 .40 .20 .31
crystal pl-w3 lower-west V |-6.82 .54 13.94 16.40 -.66 4.34 .75 .14|-6.89 .62 13.88 16.49 -.74 4.42 .84 .17|-6.98 .73 13.80 16.61 -.85 4.53 .94 .20|-7.10 .87 13.69 16.77 -.99 4.67 1.08 .23
crystal pl-e3 lower-east V |-.38 7.12 14.49 16.80 -4.64 .21 .78 .14|-.46 7.17 14.43 16.89 -4.72 .29 .86 .17|-.57 7.23 14.35 17.01 -4.83 .40 .97 .20|-.71 7.30 14.24 17.17 -4.97 .54 1.11 .23
crystal pl-w1 west-canopy O |-7.15 .68 15.62 18.59 -5.32 .90 .93 .15|-7.16 .76 15.56 18.68 -5.32 .98 1.02 .17|-7.15 .87 15.48 18.80 -5.32 1.09 1.14 .20|-7.15 1.01 15.37 18.96 -5.32 1.23 1.29 .23
crystal pl-e1 east-canopy O |-.48 7.33 16.15 18.96 -.42 5.31 .91 .15|-.56 7.32 16.09 19.05 -.50 5.31 1.00 .17|-.67 7.33 16.01 19.17 -.61 5.31 1.12 .20|-.81 7.33 15.90 19.33 -.75 5.29 1.27 .23
turn pl-top umbrella-cap O@stone-pine-needles-sun |.77 -.51 3.70 .14 4.14 1.38 3.40 2.38 1.15|.79 -.57 3.80 .12 4.24 1.40 3.50 2.38 1.23|.81 -.65 3.94 .09 4.38 1.44 3.64 2.38 1.34|.84 -.76 4.12 .05 4.56 1.49 3.82 2.34 1.48
""")
s.finish(["An umbrella-shaped stone pine bears a nearly continuous luminous canopy atop a long bare column.","Eine schirmförmige Pinie trägt ein fast geschlossenes leuchtendes Kronendach auf einer langen kahlen Säule.","The lower needle shelves begin around fourteen metres beneath a fourteen-metre-wide canopy.","Die unteren Nadelplatten beginnen bei etwa vierzehn Metern unter einer vierzehn Meter breiten Krone."],[["Two lower flanks and two upper leaves join the domed cap.","Zwei untere Flanken und zwei Oberplatten tragen die gewölbte Kappe.","Individual needles.","Einzelne Nadeln."],["The two broad lower boughs form the umbrella hub.","Zwei breite Unteräste bilden den Schirmansatz.","Bark fissures.","Borkenrisse."],["Overlapping outer plates retain the flat underside.","Überlappende Außenplatten erhalten die flache Unterseite.","Fine branches.","Feine Äste."],["An uninterrupted domed roof over the tall shaft.","Ein geschlossenes gewölbtes Dach über dem hohen Schaft.","Needle clusters.","Nadelbüschel."]])
