"""🌿 A radial nest of angular leaf blades frames a single luminous spear."""
from plant_studio import Plant
s=Plant("agave","agave-caudex","agave-leaf")
s.cut("""
turn caudex socket D |1 0 .11 .08 .13 .25 .10 .30 .055|1 0 .113 .09 .13 .30 .058|1 0 .116 .11 .13 .30 .061|1 0 .12 .13 .13 .30 .065
turn spear beacon C |.78 0 .068 .24 .074 .89 .037 1.145 .008|.80 0 .069 .29 .075 .91 .035 1.145 .009|.83 0 .071 .34 .076 1.145 .011|.86 0 .074 .41 .078 1.145 .013
blade leaf-01-a floor-east O |-.008 .067 .23 .119 .632 .086 .033|-.008 .069 .25 .12 .633 .088 .035|-.009 .071 .28 .12 .634 .09 .038|-.01 .073 .30 .121 .635 .092 .041
blade leaf-01-b point-east V |-.043 .089 .12 .104 .626 .005 .022|-.044 .091 .14 .105 .627 .006 .024|-.045 .093 .16 .106 .628 .007 .026|-.046 .095 .19 .107 .629 .009 .029
blade leaf-02-a west-fan H |-.006 .066 .25 .118 .628 .085 .034|-.007 .068 .27 .119 .629 .087 .036|-.008 .07 .30 .12 .63 .09 .039|-.009 .072 .32 .121 .632 .092 .042
blade leaf-02-b west-tip O |-.044 .086 .16 .102 .624 .005 .025|-.045 .088 .18 .103 .625 .006 .027|-.046 .09 .20 .104 .626 .007 .030|-.047 .092 .22 .105 .628 .009 .033
blade leaf-03-a north H |-.006 .065 .22 .116 .604 .083 .032|-.007 .067 .24 .117 .605 .085 .034|-.008 .069 .27 .118 .606 .087 .037|-.009 .071 .29 .12 .607 .089 .04
blade leaf-03-b north-point O |-.041 .087 .15 .10 .607 .005 .023|-.042 .089 .17 .101 .609 .006 .025|-.043 .091 .19 .103 .612 .007 .027|-.044 .093 .21 .105 .616 .009 .030
blade leaf-04-a south V |-.007 .064 .24 .118 .617 .083 .032|-.008 .066 .26 .119 .618 .085 .034|-.009 .068 .28 .12 .619 .088 .037|-.01 .07 .31 .121 .62 .091 .04
blade leaf-04-b south-point H |-.043 .085 .16 .102 .616 .005 .022|-.044 .087 .18 .103 .618 .006 .024|-.045 .089 .20 .104 .620 .007 .027|-.046 .091 .22 .105 .622 .009 .030
blade leaf-05-a lateral-west O |-.008 .063 .24 .116 .634 .081 .031|-.009 .065 .26 .117 .635 .083 .033|-.01 .067 .29 .118 .636 .085 .036|-.011 .069 .31 .119 .637 .087 .039
blade leaf-05-b outer-west V |-.044 .085 .15 .101 .632 .005 .023|-.045 .087 .17 .102 .634 .006 .025|-.046 .089 .19 .103 .636 .007 .027|-.047 .091 .21 .104 .638 .009 .030
blade leaf-07-a low-south H |-.006 .061 .25 .114 .618 .078 .030|-.007 .063 .27 .115 .619 .08 .032|-.008 .065 .29 .116 .62 .082 .035|-.009 .067 .31 .118 .621 .084 .038
blade leaf-07-b far-south O |-.043 .082 .16 .099 .615 .005 .022|-.044 .084 .18 .10 .617 .006 .024|-.045 .086 .20 .101 .619 .007 .026|-.046 .088 .22 .102 .621 .009 .029
blade leaf-08-a high-north V |-.006 .06 .24 .113 .619 .076 .029|-.007 .062 .26 .114 .620 .078 .031|-.008 .064 .28 .115 .621 .08 .034|-.009 .066 .30 .116 .622 .082 .037
blade leaf-08-b far-north O |-.044 .080 .16 .098 .616 .005 .021|-.045 .082 .18 .099 .618 .006 .023|-.046 .084 .20 .10 .620 .007 .026|-.047 .086 .22 .101 .622 .009 .029
blade leaf-10-a inner-west H |0 .057 .22 .106 .614 .074 .027|0 .059 .24 .107 .615 .076 .029|0 .061 .26 .108 .616 .078 .032|0 .063 .28 .109 .618 .08 .035
blade leaf-10-b inner-west-tip V |-.040 .075 .14 .095 .614 .005 .020|-.041 .077 .16 .096 .616 .006 .022|-.042 .079 .18 .097 .618 .007 .024|-.043 .081 .20 .098 .62 .009 .027
blade leaf-12-a folded-high O |0 .052 .22 .101 .625 .068 .026|0 .054 .25 .103 .626 .07 .028|0 .056 .28 .105 .627 .072 .03|-
blade leaf-12-b folded-point O |-.035 .070 .15 .092 .619 .005 .018|-.037 .072 .17 .093 .621 .006 .020|-.039 .074 .19 .094 .623 .007 .023|-
blade leaf-16-a inner-arrow V |0 .045 .21 .097 .587 .063 .024|0 .047 .24 .099 .589 .066 .026|-|-
blade leaf-16-b inner-arrow-tip O |-.032 .065 .13 .086 .584 .004 .016|-.034 .067 .15 .087 .586 .006 .018|-|-
blade leaf-23-a inner-back H |0 .04 .20 .083 .544 .058 .021|-|-|-
blade leaf-23-b inner-back-tip O |-.030 .06 .12 .075 .549 .003 .014|-|-|-
""")
s.finish(["A radial nest of angular leaf blades frames a single luminous spear.","Ein radialer Kranz kantiger Blattklingen rahmt einen einzelnen Leuchtspeer.","The outer blades nearly touch the soil, and the tallest central spear rises above the ring.","Die äußeren Klingen liegen fast auf dem Boden, der höchste Mittelspeer überragt den Kranz."],[["Separate blades fold at mid-leaf joints.","Einzelne Klingen knicken an den Blattgelenken.","Fine marginal teeth.","Feine Randzähne."],["Two-part leaf blades surround the central spear.","Zweiteilige Blattklingen umgeben den Mittelspeer.","Innermost back blade.","Innerstes Hinterblatt."],["The outer ring and high inner blade frame the core.","Außenkranz und hohes Innenblatt rahmen den Kern.","Small inner arrows.","Kleine Innenklingen."],["Eight radiating blades surround the upright beacon.","Acht Strahlenblätter umgeben die aufrechte Leuchte.","Inner blade cluster.","Inneres Blattbüschel."]])
