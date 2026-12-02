"""🌿 Three inclined light discs rise over a triangular planting of sunflower stalks."""
from plant_studio import Plant
s=Plant("sunflower","sunflower-stem","sunflower-leaf")
s.cut("""
turn root-plate bed D@sunflower-soil |1 .003 .30 .075 .31|1 .004 .31 .085 .32|1 .004 .32 .098 .33|1 .004 .33 .115 .35
beam stem-1a tall-stalk L |-.02 2.30 0 .06 .026 .018 .022|-.03 2.31 0 .061 .031 .022 .026|-.04 2.33 0 .063 .037 .027 .031|-.05 2.35 0 .065 .045 .033 .038
beam stem-2a left-stalk H |-.02 2.13 0 -.05 .025 .017 .021|-.03 2.14 0 -.052 .030 .021 .025|-.04 2.16 0 -.054 .036 .026 .030|-.05 2.18 0 -.057 .044 .032 .037
beam stem-3a rear-stalk L |-.02 2.00 0 -.08 .024 .016 .020|-.03 2.01 0 -.082 .029 .020 .024|-.04 2.03 0 -.085 .035 .025 .029|-.05 2.05 0 -.088 .043 .031 .036
sail stem-1a right-leaf O |.17 .565 .14 .77 .36 .81 .570 1.16 .38 1.23 .16 .93|.16 .565 .13 .74 .37 .79 .570 1.17 .38 1.25 .15 .93|.14 .565 .12 .70 .38 .76 .570 1.18 .38 1.28 .14 .93|.12 .565 .10 .65 .40 .72 .570 1.20 .38 1.32 .12 .93
sail stem-2a left-leaf V |-.31 -.045 -.19 .63 -.40 .71 -.596 1.08 -.43 1.18 -.21 .84|-.32 -.035 -.18 .61 -.41 .69 -.596 1.09 -.43 1.20 -.20 .84|-.34 -.02 -.17 .58 -.42 .66 -.596 1.10 -.43 1.23 -.19 .84|-.36 0 -.15 .54 -.44 .62 -.596 1.12 -.43 1.27 -.17 .84
beam stem-3a rear-leaf O |.68 1.23 0 -.32 .03 .028 .13|.65 1.26 0 -.32 .036 .032 .14|.61 1.30 0 -.32 .043 .036 .15|.56 1.35 0 -.31 .052 .039 .16
turn head-1 large-rays C@sunflower-ray |1 -.018 .058 .010 .159 .034 .162 .057 .112|1 -.024 .063 .009 .16 .038 .163 .064 .116|1 -.032 .07 .007 .165 .043 .167 .073 .122|1 -.042 .079 .004 .16 .049 .162 .084 .13
turn head-1 seed-disc V@sunflower-disc |1 .045 .10 .071 .106 .087 .071|1 .049 .104 .078 .111 .096 .076|1 .054 .109 .087 .117 .108 .083|1 .06 .115 .099 .125 .124 .092
turn head-2 side-rays O@sunflower-ray |1 -.017 .051 .008 .144 .030 .147 .052 .103|1 -.023 .057 .007 .146 .034 .149 .058 .107|1 -.030 .064 .005 .149 .039 .152 .066 .113|1 -.040 .073 .002 .153 .045 .156 .077 .121
turn head-2 side-disc V@sunflower-disc |1 .04 .09 .064 .096 .08 .064|1 .044 .095 .071 .10 .088 .069|1 .05 .101 .080 .106 .099 .075|1 .057 .109 .092 .114 .113 .084
turn head-3 low-rays M@sunflower-ray |1 -.015 .047 .007 .132 .028 .136 .047 .094|1 -.020 .052 .006 .134 .032 .138 .053 .098|1 -.027 .059 .004 .137 .037 .141 .061 .104|1 -.036 .068 .001 .141 .043 .145 .072 .112
turn head-3 low-disc V@sunflower-disc |1 .037 .08 .059 .087 .073 .058|1 .041 .084 .065 .091 .080 .063|1 .046 .090 .073 .097 .090 .069|1 .053 .097 .084 .104 .104 .077
""")
s.finish(["Three inclined light discs rise over a triangular planting of sunflower stalks.","Drei geneigte Lichtscheiben stehen über einer dreieckigen Pflanzung aus Sonnenblumenstängeln.","The tallest head reaches nearly two and a half metres, with two lower discs and leaves reaching sideways.","Die höchste Blüte erreicht fast zweieinhalb Meter, flankiert von zwei niedrigeren Scheiben und seitlichen Blättern."],[["Three ray rings with recessed dark discs.","Drei Strahlenringe mit dunklen Scheiben.","Individual florets.","Einzelne Röhrenblüten."],["The flower faces tilt forward on different levels.","Die Blütenflächen neigen sich auf unterschiedlichen Höhen vor.","Seed spirals.","Samenspiralen."],["Three thick stalks carry broad ray rings.","Drei kräftige Stängel tragen breite Strahlenringe.","Fine leaf ribs.","Feine Blattrippen."],["Three distinct heads above the triangular bed.","Drei unterscheidbare Köpfe über dem dreieckigen Beet.","Individual ray petals.","Einzelne Zungenblüten."]])
