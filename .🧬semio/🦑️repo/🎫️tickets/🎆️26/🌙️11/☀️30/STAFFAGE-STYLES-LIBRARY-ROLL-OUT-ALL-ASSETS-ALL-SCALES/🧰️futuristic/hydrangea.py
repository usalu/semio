"""🌿 A hydrangea raises round segmented flower lanterns above an angular blue leaf cushion."""
from plant_studio import Plant
s=Plant("hydrangea","hydrangea-bark","hydrangea-leaf-shade")
s.cut("""
turn root-plate stool D |1 0 .23 .07 .21 .11 .14|1 0 .24 .08 .22 .12 .15|1 0 .25 .09 .23 .14 .16|1 0 .27 .11 .24 .16 .18
turn c0-a support H |1 0 .04 .80 .031|1 0 .046 .83 .035|1 0 .053 .86 .040|1 0 .062 .90 .048
turn c0-b high-support L |1 0 .032 .52 .019|1 0 .037 .55 .022|1 0 .044 .59 .027|1 0 .052 .64 .032
turn c3-a forward-support H |1 0 .029 .76 .020|1 0 .035 .80 .023|1 0 .042 .84 .028|-
turn c5-a west-support H |1 0 .030 .76 .020|1 0 .036 .80 .024|1 0 .043 .84 .029|-
crystal f-core basal-leaves V |-.56 .56 .17 1.08 -.53 .53 .23 .19|-.58 .58 .15 1.10 -.55 .55 .25 .21|-.61 .61 .12 1.13 -.58 .58 .28 .23|-.66 .66 .09 1.18 -.62 .62 .31 .26
turn f-c1-top east-bloom O@hydrangea-sepal |1.03 -.28 .14 -.14 .28 .14 .33 .32 .25 .397 .09|1.04 -.30 .15 -.14 .29 .14 .34 .32 .26 .397 .10|1.06 -.32 .17 -.15 .30 .14 .35 .32 .27 .395 .12|1.08 -.35 .19 -.16 .32 .14 .36 .32 .29 .397 .14
turn f-c3-top front-bloom M@hydrangea-sepal |1.25 -.32 .14 -.16 .26 .05 .317 .24 .27 .35 .10|1.21 -.34 .16 -.16 .28 .05 .328 .25 .28 .37 .11|1.17 -.36 .18 -.17 .30 .05 .339 .26 .30 .39 .13|1.13 -.39 .20 -.18 .32 .05 .35 .27 .31 .42 .15
turn f-c5-top west-bloom O@hydrangea-sepal |1.02 -.28 .14 -.13 .27 .12 .32 .31 .24 .402 .09|1.04 -.30 .16 -.14 .29 .12 .33 .31 .25 .402 .10|1.06 -.32 .18 -.15 .30 .12 .34 .31 .27 .402 .12|1.08 -.35 .20 -.16 .32 .12 .35 .31 .29 .402 .14
turn f-c7-top back-bloom M@hydrangea-sepal |1.31 -.29 .14 -.13 .27 .09 .32 .27 .25 .36 .10|1.27 -.31 .16 -.14 .29 .09 .33 .28 .26 .38 .11|1.23 -.33 .18 -.15 .30 .09 .34 .29 .28 .40 .13|1.20 -.36 .20 -.16 .32 .09 .35 .30 .30 .43 .15
turn f-c2-top near-east O@hydrangea-sepal |1.02 -.27 .12 -.11 .27 .12 .32 .29 .24 .37 .08|1.04 -.29 .14 -.12 .28 .12 .33 .30 .25 .39 .10|1.06 -.31 .16 -.13 .30 .12 .34 .31 .27 .41 .12|-
turn f-c4-top near-west V@hydrangea-sepal |1.01 -.27 .13 -.11 .27 .12 .32 .29 .24 .37 .09|1.03 -.29 .15 -.12 .28 .12 .33 .30 .25 .39 .11|1.05 -.31 .17 -.13 .30 .12 .34 .31 .27 .41 .13|-
turn f-c6-top rear-west O@hydrangea-sepal |1.02 -.26 .13 -.11 .27 .12 .32 .29 .24 .37 .08|1.04 -.28 .15 -.12 .28 .12 .33 .30 .25 .39 .10|1.06 -.30 .17 -.13 .30 .12 .34 .31 .27 .41 .12|-
turn f-c9-top rear-east V@hydrangea-sepal |1.02 -.27 .13 -.11 .27 .12 .32 .29 .24 .37 .09|1.04 -.29 .15 -.12 .28 .12 .33 .30 .25 .39 .11|1.06 -.31 .17 -.13 .30 .12 .34 .31 .27 .41 .13|-
turn f-c0-top lantern M@hydrangea-sepal |1.14 -.35 .14 -.21 .29 .04 .348 .28 .28 .41 .09|1.16 -.36 .16 -.22 .30 .04 .348 .29 .29 .42 .11|1.18 -.38 .18 -.23 .31 .04 .348 .30 .30 .44 .13|1.20 -.41 .20 -.24 .32 .04 .348 .31 .31 .47 .15
""")
s.finish(["A hydrangea raises round segmented flower lanterns above an angular blue leaf cushion.","Eine Hortensie trägt runde segmentierte Blütenlaternen über einem kantigen blauen Blattpolster.","A broad ring of flower heads sits below the bright central mophead and above a short leafy base.","Ein breiter Ring von Blütenköpfen liegt unter dem hellen mittleren Kopf und über einer kurzen belaubten Basis."],[["Separate outer mopheads and two short side canes.","Einzelne äußere Blütenköpfe und zwei kurze Seitenruten.","Individual sepals.","Einzelne Kelchblätter."],["The front and rear blossoms are magenta.","Vordere und hintere Blüten sind magentafarben.","Fine sepal folds.","Feine Kelchfalten."],["Enlarged flower sections remain above the leaves.","Vergrößerte Blütenabschnitte bleiben über dem Laub.","Small leaf ribs.","Kleine Blattrippen."],["Four outer heads encircle one high central lantern.","Vier Außenköpfe umgeben eine hohe Mittellaterne.","Four smaller flower heads and side canes.","Vier kleine Blütenköpfe und Seitenruten."]])
