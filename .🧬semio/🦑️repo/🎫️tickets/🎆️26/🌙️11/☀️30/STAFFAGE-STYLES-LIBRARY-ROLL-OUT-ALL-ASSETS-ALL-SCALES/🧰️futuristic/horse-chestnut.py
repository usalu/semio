"""🌿 A broad horse chestnut carries hanging glass skirts under a domed canopy dotted with upright flower candles."""
from plant_studio import Plant
s=Plant("horse-chestnut","chestnut-bark","chestnut-leaf-sun")
s.cut("""
turn root-plate flare D |1 0 .85 .43 .59|1 0 .89 .48 .62|1 0 .94 .54 .65|1 0 1.01 .61 .69
turn trunk central-stock H |1 -.18 .66 3.04 .43|1 -.21 .69 3.10 .46|1 -.25 .73 3.17 .49|1 -.30 .78 3.27 .53
turn s1 lower-core L |1 -.12 .43 4.35 .31|1 -.16 .46 4.42 .33|1 -.21 .49 4.50 .36|1 -.28 .54 4.61 .40
turn s2 lower-dome V |.94 -4.43 3.7 -1.32 6.29 3.32 7.68 6.87 6.65|.96 -4.54 3.86 -1.39 6.42 3.43 7.79 7.02 6.80|.98 -4.68 4.05 -1.49 6.59 3.55 7.93 7.21 6.98|1 -4.88 4.31 -1.65 6.82 3.74 8.11 7.47 7.20
turn s3 upper-dome O |.91 .43 6.05 2.92 7.46 5.85 6.98 9.02 4.72|.93 .31 6.21 2.85 7.58 5.96 7.08 9.16 4.87|.96 .15 6.41 2.73 7.74 6.11 7.21 9.36 5.06|.99 -.07 6.67 2.56 7.93 6.31 7.38 9.62 5.32
turn leader top-cap V |.94 3.11 4.68 4.72 5.40 6.63 3.96 7.67 .53|.96 3.00 4.84 4.62 5.52 6.56 4.12 7.67 .62|.98 2.85 5.05 4.49 5.68 6.47 4.32 7.67 .73|1 2.64 5.33 4.31 5.88 6.35 4.58 7.68 .89
crystal t1-1-b drooping-east O |1.59 9.97 1.79 11.06 -4.47 4.48 2.30 .18|1.43 9.97 1.74 11.23 -4.60 4.62 2.56 .20|1.22 9.95 1.63 11.46 -4.77 4.80 2.83 .22|.91 9.99 1.48 11.79 -5.01 5.04 3.12 .25
crystal t1-3-b drooping-west V |-9.07 -2.32 2.06 10.94 -5.20 3.48 1.96 .17|-9.06 -2.17 1.97 11.12 -5.33 3.63 2.19 .19|-9.07 -1.98 1.85 11.36 -5.5 3.83 2.45 .22|-9.09 -1.72 1.67 11.69 -5.73 4.09 2.73 .25
crystal t1-2-b drooping-front O |-4.23 4.25 2.39 10.91 2.29 8.91 2.05 .17|-4.36 4.39 2.31 11.08 2.15 8.90 2.28 .19|-4.53 4.57 2.19 11.31 1.96 8.90 2.54 .22|-4.76 4.82 2.02 11.64 1.71 8.93 2.82 .25
crystal t1-4-b drooping-back V |-3.01 4.18 2.04 11.10 -9.16 -2.35 2.01 .18|-3.14 4.33 1.95 11.27 -9.16 -2.21 2.24 .20|-3.32 4.52 1.83 11.50 -9.14 -2.03 2.50 .22|-3.56 4.78 1.65 11.83 -9.15 -1.78 2.78 .25
crystal flowers-t3-2-b forward-candle M@chestnut-candle |1.94 2.78 13.41 16.61 7.29 7.94 .34 .18|1.86 2.86 13.28 16.77 7.24 8.00 .40 .20|1.75 2.97 13.09 16.99 7.16 8.09 .47 .23|1.61 3.12 12.85 17.30 7.05 8.21 .55 .26
crystal flowers-t4-3 west-candle M@chestnut-candle |-6.37 -5.60 17.22 20.34 -4.85 -4.23 .30 .18|-6.44 -5.53 17.08 20.50 -4.91 -4.17 .36 .20|-6.53 -5.43 16.89 20.72 -4.99 -4.08 .43 .23|-
crystal flowers-t5-3 upper-candle M@chestnut-candle |.48 1.18 20.90 23.70 -5.05 -4.47 .28 .17|.42 1.25 20.77 23.82 -5.11 -4.41 .34 .19|.33 1.34 20.59 23.95 -5.19 -4.33 .41 .22|.21 1.48 20.34 24.10 -5.29 -4.22 .49 .25
turn trunk instrument C |1 .85 .59 1.01 .58|1 .77 .63 1.01 .62|1 .68 .68 1.03 .67|-
""")
s.finish(["A broad horse chestnut carries hanging glass skirts under a domed canopy dotted with upright flower candles.","Eine breite Rosskastanie trägt hängende Glasschürzen unter einer gewölbten Krone mit aufrechten Blütenkerzen.","The four drooping lower boughs approach the ground under a high rounded crest.","Die vier hängenden unteren Äste reichen unter einem hohen runden Scheitel fast bis zum Boden."],[["Separate upright flowering candles, basal plates and an instrument collar.","Einzelne aufrechte Blütenkerzen, Basalplatten und Instrumentenring.","Individual leaflets.","Einzelne Fiederblättchen."],["Three magenta panicles emerge from the curved upper crown.","Drei magentafarbene Rispen ragen aus der gewölbten Oberkrone.","Small flower buds.","Kleine Blütenknospen."],["The crowned dome sits above four hanging skirt panels.","Die bekrönte Kuppel liegt über vier hängenden Saumplatten.","Bark fissures.","Borkenrisse."],["Two enlarged candles mark the domed crown.","Zwei vergrößerte Kerzen markieren die gewölbte Krone.","Side candle and stem collar.","Seitliche Kerze und Stammring."]])
