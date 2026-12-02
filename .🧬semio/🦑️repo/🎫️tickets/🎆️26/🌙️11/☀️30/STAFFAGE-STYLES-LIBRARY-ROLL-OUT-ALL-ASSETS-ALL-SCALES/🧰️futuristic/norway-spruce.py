"""🌿 Hanging needle whorls become stepped octagonal eaves on a narrow thirty-metre spire."""
from plant_studio import Plant
s=Plant("norway-spruce","spruce-bark","spruce-needles-shade")
s.cut("""
turn root-plate skirt D |1 0 .58 .62 .34|1 0 .62 .67 .36|1 0 .66 .72 .40|1 0 .72 .80 .45
turn trunk-1 mast H |1 -.04 .35 6.96 .24|1 -.08 .37 7.04 .26|1 -.13 .41 7.14 .29|1 -.20 .47 7.29 .34
turn whorl-01 basal-eaves V |.88 -2.40 4.23 -2.07 4.14 1.12 1.18 2.67 .31|.88 -2.41 4.24 -2.01 4.12 1.17 1.23 2.74 .36|.88 -2.42 4.24 -1.92 4.08 1.24 1.30 2.83 .42|.88 -2.44 4.24 -1.8 4.04 1.35 1.40 2.95 .50
turn whorl-03 lower-tier O |.94 -2.29 3.64 -1.99 3.52 2.45 .46|.94 -2.33 3.70 -1.94 3.55 2.52 .50|.94 -2.39 3.77 -1.87 3.58 2.62 .56|.94 -2.47 3.86 -1.79 3.61 2.76 .64
turn whorl-05 dark-eaves V |.91 -2.20 3.27 -1.94 3.15 2.37 .39|.92 -2.24 3.32 -1.89 3.18 2.45 .43|.93 -2.30 3.39 -1.82 3.22 2.55 .50|.94 -2.38 3.47 -1.73 3.26 2.68 .58
turn whorl-07 mid-eaves O |.95 -2.08 2.64 -1.80 2.52 2.30 .34|.95 -2.12 2.70 -1.76 2.55 2.38 .39|.96 -2.18 2.77 -1.69 2.59 2.49 .45|.97 -2.26 2.86 -1.61 2.63 2.62 .53
turn whorl-09 high-eaves V |.93 -1.90 2.11 -1.61 1.98 2.24 .28|.94 -1.95 2.16 -1.56 2.01 2.32 .32|.95 -2.02 2.22 -1.49 2.04 2.43 .38|.96 -2.11 2.30 -1.40 2.08 2.56 .45
turn whorl-11 spire O |.94 -1.81 1.63 -1.53 1.51 2.11 .20|.94 -1.86 1.68 -1.48 1.54 2.20 .24|.95 -1.93 1.75 -1.41 1.58 2.31 .30|.96 -2.02 1.83 -1.32 1.62 2.44 .37
turn whorl-13 spire-collar V |.96 -1.56 1.15 -1.33 1.06 1.98 .14|.96 -1.61 1.20 -1.28 1.09 2.06 .18|.97 -1.68 1.26 -1.21 1.12 2.17 .23|.98 -1.77 1.34 -1.12 1.15 2.30 .29
turn leader terminal O |.99 1.38 .68 1.61 .61 4.50 .027|1 1.32 .73 1.68 .64 4.50 .035|1 1.24 .80 1.76 .68 4.50 .05|1 1.14 .89 1.86 .72 4.50 .07
turn whorl-02 lower-filament C |.97 -1.15 3.04 -.99 2.89|.97 -1.20 3.10 -.94 2.89|-|-
""")
s.finish(["Hanging needle whorls become stepped octagonal eaves on a narrow thirty-metre spire.","Hängende Nadelquirle bilden gestufte achteckige Traufen an einer schmalen dreißig Meter hohen Spitze.","The lowest tier spreads eight metres under a long, continuously narrowing crown.","Der unterste Kranz spannt acht Meter unter einer langen, stetig schmaler werdenden Krone."],[["Stepped skirt, rim and pointed leader.","Gestufter Saum, Rand und Spitzentrieb.","Separate needles.","Einzelne Nadeln."],["Alternating dark and light whorls.","Abwechselnd dunkle und helle Quirle.","Fine twigs.","Feine Zweige."],["Seven principal eaves remain.","Sieben Haupttraufen bleiben.","Lower light filament.","Unterer Lichtfaden."],["Short mast below the tiered cone.","Kurzer Mast unter dem Stufenkegel.","Peripheral sprays.","Äußere Zweige."]])
