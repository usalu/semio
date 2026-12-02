"""🪑 Two stone stools face a square chessboard on a common foundation."""
from plant_studio import Plant
s=Plant("used-chess-table","granite-grey","granite-light","🛋️furniture")
s.cut("""
crystal footing plinth D@concrete-weathered|-1 1 -.16 .040 -.45 .45 .047 .14|-1 1 -.16 .040 -.45 .45 .055 .17|-1 1 -.16 .040 -.45 .45 .068 .20|-1 1 -.16 .040 -.45 .45 .085 .23
crystal column pillar H|-.15 .15 .04 .668 -.15 .15 .034 .15|-.15 .15 .04 .67 -.15 .15 .041 .17|-.15 .15 .04 .674 -.15 .15 .05 .20|-.15 .15 .04 .68 -.15 .15 .062 .23
crystal top board C|-.35 .35 .66 .740 -.35 .35 .028 .15|-.35 .35 .653 .740 -.35 .35 .034 .17|-.35 .35 .646 .740 -.35 .35 .042 .20|-.35 .35 .635 .740 -.35 .35 .053 .23
crystal stool-white white-stool L|-.858 -.501 .04 .45 -.178 .18 .077 .16|-.858 -.501 .04 .45 -.178 .18 .082 .18|-.858 -.501 .04 .45 -.178 .18 .087 .20|-.858 -.501 .04 .45 -.178 .18 .094 .23
crystal stool-black black-stool D@granite-dark|.501 .858 .04 .45 -.178 .18 .077 .16|.501 .858 .04 .45 -.178 .18 .082 .18|.501 .858 .04 .45 -.178 .18 .087 .20|.501 .858 .04 .45 -.178 .18 .094 .23
crystal top square-0-0 H@granite-dark|-0.280 -0.211 .736 .743 -0.280 -0.211 .004 .12|-0.280 -0.211 .734 .74 -0.280 -0.211 .006 .16|-|-
crystal top square-0-2 H@granite-dark|-0.280 -0.211 .736 .743 -0.140 -0.071 .004 .12|-0.280 -0.211 .734 .74 -0.140 -0.071 .006 .16|-|-
crystal top square-0-4 H@granite-dark|-0.280 -0.211 .736 .743 0.000 0.069 .004 .12|-0.280 -0.211 .734 .74 0.000 0.069 .006 .16|-|-
crystal top square-0-6 H@granite-dark|-0.280 -0.211 .736 .743 0.140 0.209 .004 .12|-0.280 -0.211 .734 .74 0.140 0.209 .006 .16|-|-
crystal top square-1-1 H@granite-dark|-0.210 -0.141 .736 .743 -0.210 -0.141 .004 .12|-0.210 -0.141 .734 .74 -0.210 -0.141 .006 .16|-|-
crystal top square-1-3 H@granite-dark|-0.210 -0.141 .736 .743 -0.070 -0.001 .004 .12|-0.210 -0.141 .734 .74 -0.070 -0.001 .006 .16|-|-
crystal top square-1-5 H@granite-dark|-0.210 -0.141 .736 .743 0.070 0.139 .004 .12|-0.210 -0.141 .734 .74 0.070 0.139 .006 .16|-|-
crystal top square-1-7 H@granite-dark|-0.210 -0.141 .736 .743 0.210 0.279 .004 .12|-0.210 -0.141 .734 .74 0.210 0.279 .006 .16|-|-
crystal top square-2-0 H@granite-dark|-0.140 -0.071 .736 .743 -0.280 -0.211 .004 .12|-0.140 -0.071 .734 .74 -0.280 -0.211 .006 .16|-|-
crystal top square-2-2 H@granite-dark|-0.140 -0.071 .736 .743 -0.140 -0.071 .004 .12|-0.140 -0.071 .734 .74 -0.140 -0.071 .006 .16|-|-
crystal top square-2-4 H@granite-dark|-0.140 -0.071 .736 .743 0.000 0.069 .004 .12|-0.140 -0.071 .734 .74 0.000 0.069 .006 .16|-|-
crystal top square-2-6 H@granite-dark|-0.140 -0.071 .736 .743 0.140 0.209 .004 .12|-0.140 -0.071 .734 .74 0.140 0.209 .006 .16|-|-
crystal top square-3-1 H@granite-dark|-0.070 -0.001 .736 .743 -0.210 -0.141 .004 .12|-0.070 -0.001 .734 .74 -0.210 -0.141 .006 .16|-|-
crystal top square-3-3 H@granite-dark|-0.070 -0.001 .736 .743 -0.070 -0.001 .004 .12|-0.070 -0.001 .734 .74 -0.070 -0.001 .006 .16|-|-
crystal top square-3-5 H@granite-dark|-0.070 -0.001 .736 .743 0.070 0.139 .004 .12|-0.070 -0.001 .734 .74 0.070 0.139 .006 .16|-|-
crystal top square-3-7 H@granite-dark|-0.070 -0.001 .736 .743 0.210 0.279 .004 .12|-0.070 -0.001 .734 .74 0.210 0.279 .006 .16|-|-
crystal top square-4-0 H@granite-dark|0.000 0.069 .736 .743 -0.280 -0.211 .004 .12|0.000 0.069 .734 .74 -0.280 -0.211 .006 .16|-|-
crystal top square-4-2 H@granite-dark|0.000 0.069 .736 .743 -0.140 -0.071 .004 .12|0.000 0.069 .734 .74 -0.140 -0.071 .006 .16|-|-
crystal top square-4-4 H@granite-dark|0.000 0.069 .736 .743 0.000 0.069 .004 .12|0.000 0.069 .734 .74 0.000 0.069 .006 .16|-|-
crystal top square-4-6 H@granite-dark|0.000 0.069 .736 .743 0.140 0.209 .004 .12|0.000 0.069 .734 .74 0.140 0.209 .006 .16|-|-
crystal top square-5-1 H@granite-dark|0.070 0.139 .736 .743 -0.210 -0.141 .004 .12|0.070 0.139 .734 .74 -0.210 -0.141 .006 .16|-|-
crystal top square-5-3 H@granite-dark|0.070 0.139 .736 .743 -0.070 -0.001 .004 .12|0.070 0.139 .734 .74 -0.070 -0.001 .006 .16|-|-
crystal top square-5-5 H@granite-dark|0.070 0.139 .736 .743 0.070 0.139 .004 .12|0.070 0.139 .734 .74 0.070 0.139 .006 .16|-|-
crystal top square-5-7 H@granite-dark|0.070 0.139 .736 .743 0.210 0.279 .004 .12|0.070 0.139 .734 .74 0.210 0.279 .006 .16|-|-
crystal top square-6-0 H@granite-dark|0.140 0.209 .736 .743 -0.280 -0.211 .004 .12|0.140 0.209 .734 .74 -0.280 -0.211 .006 .16|-|-
crystal top square-6-2 H@granite-dark|0.140 0.209 .736 .743 -0.140 -0.071 .004 .12|0.140 0.209 .734 .74 -0.140 -0.071 .006 .16|-|-
crystal top square-6-4 H@granite-dark|0.140 0.209 .736 .743 0.000 0.069 .004 .12|0.140 0.209 .734 .74 0.000 0.069 .006 .16|-|-
crystal top square-6-6 H@granite-dark|0.140 0.209 .736 .743 0.140 0.209 .004 .12|0.140 0.209 .734 .74 0.140 0.209 .006 .16|-|-
crystal top square-7-1 H@granite-dark|0.210 0.279 .736 .743 -0.210 -0.141 .004 .12|0.210 0.279 .734 .74 -0.210 -0.141 .006 .16|-|-
crystal top square-7-3 H@granite-dark|0.210 0.279 .736 .743 -0.070 -0.001 .004 .12|0.210 0.279 .734 .74 -0.070 -0.001 .006 .16|-|-
crystal top square-7-5 H@granite-dark|0.210 0.279 .736 .743 0.070 0.139 .004 .12|0.210 0.279 .734 .74 0.070 0.139 .006 .16|-|-
crystal top square-7-7 H@granite-dark|0.210 0.279 .736 .743 0.210 0.279 .004 .12|0.210 0.279 .734 .74 0.210 0.279 .006 .16|-|-
crystal top coarse-inlay O|-|-|-.258 .258 .735 .744 -.258 .258 .018 .19|-.23 .258 .735 .744 -.23 .258 .031 .23
""")
s.finish(["Two stone stools face a square chessboard on a common foundation.","Zwei Steinhocker stehen einander an einem quadratischen Schachbrett auf gemeinsamer Gründung gegenüber.","A square pedestal and board rise between two lower polygonal seats.","Zwischen zwei niedrigen polygonalen Sitzen erheben sich ein quadratischer Sockel und das Brett."],[["Alternating inlaid squares","Wechselnde Einlegefelder","Surface stains","Oberflächenflecken"],["Two stone seats and checkered top","Zwei Steinsitze und kariertes Brett","Mortar joints","Mörtelfugen"],["Luminous board insert","Leuchtender Bretteinsatz","Individual squares","Einzelfelder"],["Board, pillar and opposing stools","Brett, Pfeiler und gegenüberliegende Sitze","Stone grain","Steinkorn"]])
