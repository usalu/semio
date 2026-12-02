"""🌿 Four feather-shaped light heads rise on slender stalks above a fountain of grass blades."""
from plant_studio import Plant
s=Plant("pampas-grass","pampas-culm-mat","pampas-blade")
s.cut("""
turn root-plate cushion V |.91 .004 .72 .12 1.075 .28 .70 .49 .25|.91 .004 .75 .14 1.08 .30 .73 .52 .27|.91 .004 .79 .17 1.078 .33 .76 .56 .30|.91 .004 .84 .21 1.10 .37 .80 .61 .34
beam bl-l1a left-ribbon O |0 1.16 0 .11 .09 .018 .065|-.02 1.17 0 .13 .10 .022 .074|-.04 1.17 0 .15 .12 .028 .084|-.07 1.18 0 .18 .14 .034 .096
beam bl-r1a right-ribbon O |0 1.16 0 -.12 .09 .017 .064|-.02 1.17 0 -.14 .10 .022 .073|-.04 1.17 0 -.16 .12 .027 .083|-.07 1.18 0 -.19 .14 .034 .095
beam bl-l3a front-ribbon V |0 1.16 0 .83 .09 .017 .062|-.02 1.17 0 .83 .10 .021 .071|-.04 1.19 0 .82 .12 .027 .081|-.07 1.22 0 .84 .14 .034 .094
beam bl-r3a back-ribbon O |0 1.20 0 -.83 .085 .017 .060|-.02 1.21 0 -.83 .10 .021 .069|-.04 1.23 0 -.82 .12 .027 .079|-.07 1.26 0 -.84 .14 .034 .092
beam culm-1a stalk-one L |0 1.83 0 .22 .023 .015 .017|-.02 1.85 0 .23 .028 .018 .021|-.04 1.87 0 .24 .034 .022 .026|-.07 1.89 0 .25 .042 .028 .032
beam culm-2a stalk-two H |0 1.94 0 -.18 .022 .015 .016|-.02 1.96 0 -.19 .027 .018 .020|-.04 1.99 0 -.20 .033 .022 .025|-.07 2.02 0 -.21 .041 .028 .032
beam culm-3a stalk-three L |0 1.94 0 .18 .022 .014 .016|-.02 1.96 0 .19 .027 .018 .020|-.04 1.99 0 .20 .033 .022 .025|-.07 2.02 0 .21 .041 .028 .032
beam culm-4a stalk-four H |0 1.85 0 -.22 .024 .015 .017|-.02 1.87 0 -.23 .029 .019 .021|-.04 1.89 0 -.24 .035 .024 .026|-.07 1.92 0 -.25 .043 .030 .033
turn plume-1 east-plume O@pampas-plume |.88 -.02 .024 .19 .080 .37 .102 .58 .016|.90 -.04 .032 .17 .091 .36 .112 .58 .022|.92 -.07 .042 .15 .104 .35 .125 .58 .030|.95 -.11 .055 .12 .119 .34 .140 .58 .040
turn plume-2 tall-plume C@pampas-plume |.92 -.02 .020 .16 .070 .30 .085 .48 .012|.94 -.04 .027 .14 .079 .29 .095 .48 .018|.96 -.07 .036 .12 .090 .28 .107 .48 .025|.98 -.11 .048 .10 .104 .27 .121 .48 .034
turn plume-3 inner-plume O@pampas-plume |.93 -.02 .020 .15 .067 .29 .082 .48 .013|.94 -.04 .027 .13 .076 .28 .092 .48 .019|.96 -.07 .036 .11 .087 .27 .104 .48 .026|.98 -.11 .048 .09 .101 .26 .118 .48 .035
turn plume-4 west-plume V@pampas-plume |.87 -.02 .024 .18 .077 .36 .097 .57 .015|.89 -.04 .031 .16 .087 .35 .107 .57 .021|.92 -.07 .041 .14 .099 .34 .119 .57 .029|.95 -.11 .054 .11 .114 .33 .134 .57 .039
""")
s.finish(["Four feather-shaped light heads rise on slender stalks above a fountain of grass blades.","Vier federförmige Lichtköpfe steigen an schlanken Halmen über einem Springbrunnen aus Grasblättern auf.","The plumes reach two and a half metres above a two-metre tuft.","Die Federstände ragen zweieinhalb Meter über einem zwei Meter breiten Horst auf."],[["Four spindle plumes over crossing leaves.","Vier Spindelrispen über gekreuzten Blättern.","Fine plume hairs.","Feine Rispenhaare."],["Tall paired centre and leaning outer stalks.","Hohes inneres Paar und geneigte Außenhalme.","Leaf ribs.","Blattrippen."],["Four thickened stalks above the basal tuft.","Vier verstärkte Halme über dem Grundhorst.","Leaf fibres.","Blattfasern."],["The outer plumes flank a brighter middle pair.","Die Außenrispen rahmen ein helleres Mittelpaar.","Individual spikelets.","Einzelne Ährchen."]])
