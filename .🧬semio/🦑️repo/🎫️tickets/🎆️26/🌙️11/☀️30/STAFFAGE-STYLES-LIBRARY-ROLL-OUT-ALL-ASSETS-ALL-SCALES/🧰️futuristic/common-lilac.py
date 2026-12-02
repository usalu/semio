"""🌿 Seven lilac flower heads rise from a dark coppice stool around a magenta panicle."""
from plant_studio import Plant
s=Plant("common-lilac","lilac-bark","lilac-leaf-sun")
s.cut("""
turn root-plate stool D |1 0 .30 .26 .20|1 0 .32 .29 .19|1 0 .34 .33 .18|1 0 .37 .37 .17
turn s1-a cane-east H |1 0 .080 1.15 .056|1 0 .084 1.32 .051|1 0 .097 2.65 .041|-
turn s3-a cane-rear H |1 0 .074 1.19 .052|1 0 .080 1.40 .048|1 0 .090 2.70 .035|-
turn s5-a/root-plate cane-center L |1 0 .091 2.18 .057|1 0 .095 2.28 .055|1 0 .102 2.92 .040|1 .34 .17 2.54 .070
turn s7-a cane-west H |1 0 .068 1.18 .046|1 0 .074 1.37 .040|1 0 .084 2.46 .030|-
crystal f-suckers suckers V@lilac-leaf-shade |-.63 .62 .06 .84 -.57 .56 .17 .20|-.65 .63 .05 .86 -.57 .57 .20 .21|-.68 .66 .05 .90 -.58 .58 .23 .23|-.73 .71 .04 .98 -.59 .60 .26 .25
crystal f-core-low core H@lilac-leaf-shade |-.96 .96 1.59 3.01 -.91 .91 .32 .18|-.98 .99 1.53 3.03 -.92 .93 .36 .20|-1.02 1.01 1.47 3.07 -.95 .95 .40 .22|-1.07 1.05 1.37 3.12 -.98 .99 .44 .25
crystal f-s1-top east O |.43 1.75 2.57 3.80 .09 1.26 .32 .19|.39 1.75 2.55 3.81 .07 1.28 .36 .21|.34 1.74 2.52 3.83 .04 1.29 .38 .24|.27 1.74 2.46 3.85 .00 1.31 .42 .26
crystal f-s2-top north V |-1.44 -.15 2.53 3.74 .55 1.77 .31 .17|-1.45 -.11 2.51 3.75 .53 1.77 .34 .19|-1.47 -.07 2.46 3.77 .49 1.76 .38 .21|-1.49 -.02 2.40 3.79 .45 1.75 .43 .24
crystal f-s3-top southwest O |-1.77 -.42 2.61 3.85 -1.68 -.51 .34 .19|-1.77 -.38 2.57 3.86 -1.68 -.48 .37 .20|-1.76 -.32 2.54 3.88 -1.68 -.45 .41 .22|-1.76 -.26 2.48 3.91 -1.67 -.42 .46 .25
crystal f-s4-top southeast V |.17 1.46 2.56 3.75 -1.40 -.23 .30 .18|.13 1.49 2.53 3.77 -1.41 -.19 .34 .19|.09 1.52 2.46 3.80 -1.42 -.14 .39 .22|.03 1.55 2.39 3.83 -1.44 -.10 .44 .24
crystal f-s6-top outward O |.55 1.79 2.35 3.53 -.21 .89 .28 .17|.51 1.79 2.32 3.55 -.24 .91 .32 .19|.45 1.78 2.27 3.59 -.27 .93 .36 .22|.38 1.77 2.19 3.63 -.31 .96 .41 .25
crystal f-s7-top west V@lilac-leaf-shade |-1.82 -.57 2.33 3.51 -.93 .17 .29 .18|-1.82 -.53 2.30 3.54 -.96 .19 .32 .20|-1.81 -.48 2.26 3.57 -.98 .22 .36 .22|-1.80 -.41 2.18 3.61 -1.01 .26 .41 .25
sail f-s5-top flower-spire M@lilac-flower |-.32 .36 -.57 3.13 -.48 3.53 .09 4.09 .52 3.49 .61 3.16 .04 2.92|-.36 .39 -.59 3.10 -.48 3.54 .08 4.09 .56 3.47 .62 3.12 .03 2.89|-.40 .44 -.61 3.07 -.48 3.52 .08 4.09 .62 3.45 .64 3.08 .02 2.86|-.46 .50 -.65 3.01 -.48 3.51 .07 4.09 .64 3.44 .68 3.03 .02 2.80
sail f-s3-top rear-blossom M@lilac-flower |-1.26 -1.05 -1.34 3.32 -1.12 3.85 -.81 3.43 -1.04 3.28|-1.30 -1.01 -1.38 3.30 -1.12 3.86 -.79 3.42 -1.04 3.25|-|-
turn s5-a graft C |1 .85 .102 .91 .103|1 .81 .11 .89 .11|1 .75 .12 .86 .12|-
""")
s.finish(["Seven lilac flower heads rise from a dark coppice stool around a magenta panicle.","Sieben Fliederköpfe wachsen um eine magentafarbene Rispe aus einem dunklen Stock.","The broad low shoots stop below the outer heads and the central inflorescence rises above them.","Die breiten Bodentriebe enden unter den äußeren Köpfen und die mittlere Rispe überragt sie."],[["Separate outer flower and narrow graft collar.","Äußere Rispe und schmaler Veredelungsring.","Individual florets.","Einzelblüten."],["The rear blossom and central spire are distinct.","Hintere Blüte und mittlere Spitze sind getrennt.","Small twig ends.","Kleine Zweigenden."],["Four canes support the wider heads.","Vier Ruten tragen breitere Köpfe.","Rear blossom and outer twig detail.","Hintere Rispe und äußere Zweigdetails."],["The low stool and seven heads surround one spire.","Der niedrige Stock und sieben Köpfe umgeben eine Spitze.","Separate canes and graft marker.","Einzelruten und Veredelungsmarke."]])
