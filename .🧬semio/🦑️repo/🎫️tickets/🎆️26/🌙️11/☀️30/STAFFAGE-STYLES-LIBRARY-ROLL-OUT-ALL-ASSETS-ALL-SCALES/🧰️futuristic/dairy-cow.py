"""🌿 A broad piebald dairy cow has a low udder, split-colour legs and a dark tail switch."""
from plant_studio import Plant
s=Plant("dairy-cow","white-hair","black-hair", folder="🐕️animals")
s.cut("""
crystal lumbar barrel L |-.30 1.35 -.56 .29 -.362 .362 .18 .16|-.31 1.36 -.55 .29 -.362 .362 .19 .18|-.32 1.38 -.55 .29 -.36 .36 .20 .21|-.33 1.40 -.54 .28 -.36 .36 .21 .24
crystal thorax brisket H |.77 1.50 -.51 .25 -.34 .34 .15 .15|.75 1.51 -.52 .25 -.34 .34 .16 .18|.72 1.52 -.53 .26 -.35 .35 .17 .20|.68 1.53 -.54 .27 -.35 .35 .18 .23
sail lumbar piebald V |-.365 -.32 -.20 .13 .13 .26 .41 .13 .31 -.09 .12 -.23 -.16 -.14|-.365 -.31 -.22 .14 .13 .27 .43 .14 .33 -.10 .12 -.25 -.18 -.15|-.364 -.30 -.24 .15 .13 .28 .46 .15 .36 -.12 .12 -.28 -.21 -.17|-.363 -.28 -.27 .17 .13 .28 .50 .17 .40 -.15 .12 -.32 -.25 -.20
sail neck neck L |-.15 .15 1.17 .22 1.90 .21 1.99 .09 1.82 -.15 1.29 -.34|-.154 .154 1.15 .23 1.91 .22 2 .09 1.82 -.17 1.27 -.35|-.16 .16 1.12 .24 1.92 .23 2.01 .09 1.82 -.19 1.24 -.37|-.17 .17 1.09 .26 1.94 .24 2.03 .09 1.82 -.22 1.20 -.40
sail head muzzle H@bare-skin |-.115 .115 1.84 .17 1.98 .21 2.14 -.08 2.18 -.30 2.08 -.36 1.94 -.21|-.12 .12 1.83 .17 1.99 .21 2.15 -.08 2.18 -.30 2.07 -.36 1.93 -.21|-.13 .13 1.82 .18 2 .22 2.16 -.08 2.19 -.30 2.06 -.37 1.92 -.21|-.14 .14 1.80 .19 2.02 .23 2.17 -.08 2.18 -.31 2.04 -.37 1.90 -.21
crystal udder udder M@bare-skin |-.05 .50 -.68 -.31 -.164 .164 .08 .15|-.06 .51 -.68 -.30 -.17 .17 .09 .18|-.07 .52 -.69 -.29 -.18 .18 .10 .20|-.09 .54 -.70 -.27 -.19 .19 .11 .23
turn tail-1 tail-root H |1 -.04 .052 .33 .031|1 -.05 .057 .34 .035|1 -.06 .064 .36 .04|1 -.08 .072 .38 .047
turn tail-2 tail-cord H |1 -.03 .029 .47 .023|1 -.04 .034 .48 .027|1 -.05 .04 .50 .032|1 -.07 .049 .52 .039
turn tail-3 switch V |1 -.02 .032 .20 .041 .34 .027|1 -.03 .036 .20 .044 .35 .031|1 -.04 .04 .20 .047 .36 .035|1 -.06 .046 .20 .052 .38 .04
turn thigh-hn thigh-n L |.80 -.04 .16 .25 .14 .46 .085|.82 -.05 .166 .25 .146 .47 .09|.84 -.06 .174 .25 .154 .48 .097|.87 -.08 .185 .25 .165 .50 .105
turn thigh-hf thigh-f L |.80 -.04 .16 .25 .14 .46 .085|.82 -.05 .166 .25 .146 .47 .09|.84 -.06 .174 .25 .154 .48 .097|.87 -.08 .185 .25 .165 .50 .105
turn shank-hn hock-n H |.90 -.04 .082 .40 .054|.92 -.05 .088 .41 .060|.94 -.06 .095 .43 .067|.97 -.08 .105 .45 .076
turn shank-hf hock-f H |.90 -.04 .082 .40 .054|.92 -.05 .088 .41 .060|.94 -.06 .095 .43 .067|.97 -.08 .105 .45 .076
turn metatarsus-hn rear-cannon-n L |.91 -.04 .055 .40 .043|.93 -.05 .060 .41 .048|.95 -.06 .067 .43 .054|.98 -.08 .075 .45 .062
turn metatarsus-hf rear-cannon-f L |.91 -.04 .055 .40 .043|.93 -.05 .060 .41 .048|.95 -.06 .067 .43 .054|.98 -.08 .075 .45 .062
turn hoof-hn rear-claw-n V@claw-horn |1 -.11 .048 .045 .06|1 -.12 .052 .045 .062|1 -.13 .058 .045 .066|1 -.15 .066 .054 .073
turn hoof-hf rear-claw-f V@claw-horn |1 -.11 .048 .045 .06|1 -.12 .052 .045 .062|1 -.13 .058 .045 .066|1 -.15 .066 .054 .073
turn humerus-fn upper-arm-n H |.86 -.17 .13 .36 .081|.88 -.19 .137 .38 .087|.90 -.22 .146 .40 .095|.94 -.26 .157 .43 .105
turn humerus-ff upper-arm-f H |.86 -.17 .13 .36 .081|.88 -.19 .137 .38 .087|.90 -.22 .146 .40 .095|.94 -.26 .157 .43 .105
turn forearm-fn forearm-n L |.88 -.05 .091 .42 .054|.90 -.06 .097 .43 .060|.93 -.07 .104 .45 .067|.96 -.09 .114 .48 .076
turn forearm-ff forearm-f L |.88 -.05 .091 .42 .054|.90 -.06 .097 .43 .060|.93 -.07 .104 .45 .067|.96 -.09 .114 .48 .076
turn cannon-fn fore-cannon-n H |.90 -.04 .053 .32 .042|.92 -.05 .059 .33 .047|.95 -.06 .066 .35 .053|.98 -.08 .074 .37 .061
turn cannon-ff fore-cannon-f H |.90 -.04 .053 .32 .042|.92 -.05 .059 .33 .047|.95 -.06 .066 .35 .053|.98 -.08 .074 .37 .061
turn hoof-fn fore-claw-n V@claw-horn |1 -.12 .049 .045 .063|1 -.13 .054 .045 .065|1 -.14 .060 .045 .068|1 -.16 .068 .053 .075
turn hoof-ff fore-claw-f V@claw-horn |1 -.12 .049 .045 .063|1 -.13 .054 .045 .065|1 -.14 .060 .045 .068|1 -.16 .068 .053 .075
sail ear-n near-ear O |-.276 -.09 1.88 .11 1.94 .18 1.98 .15 1.94 .08|-.28 -.08 1.87 .11 1.94 .19 1.99 .15 1.94 .07|-.29 -.07 1.86 .11 1.94 .20 2 .15 1.94 .06|-.30 -.06 1.84 .11 1.94 .22 2.02 .15 1.94 .05
sail ear-f far-ear O |.09 .276 1.88 .11 1.94 .18 1.98 .15 1.94 .08|.08 .28 1.87 .11 1.94 .19 1.99 .15 1.94 .07|.07 .29 1.86 .11 1.94 .20 2 .15 1.94 .06|.06 .30 1.84 .11 1.94 .22 2.02 .15 1.94 .05
""")
s.finish(["A broad piebald dairy cow has a low udder, split-colour legs and a dark tail switch.","Eine breite gescheckte Milchkuh hat ein tiefes Euter, zweifarbige Beine und eine dunkle Schwanzquaste.","The deep barrel extends between the hips and a short neck ending in a squared muzzle.","Der tiefe Rumpf reicht zwischen Hüfte und kurzem Hals bis zu einem kantigen Maul."],[["Hide plate and articulated hoof joints.","Fellplatte und bewegliche Klauengelenke.","Separate hairs.","Einzelne Haare."],["Faceted brisket and udder.","Kantige Brust und Euter.","Teat tips.","Zitzenspitzen."],["Broad muzzle and dark switch.","Breites Maul und dunkle Quaste.","Small coat marks.","Kleine Fellflecken."],["Four jointed legs below the deep body.","Vier gegliederte Beine unter dem tiefen Rumpf.","Fine claw grooves.","Feine Klauenrillen."]])
