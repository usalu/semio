"""🌿 Flattened luminous pads grow joint to joint from a corky stock and carry small magenta pears."""
from plant_studio import Plant
s=Plant("prickly-pear","opuntia-wood","opuntia-cladode")
s.cut("""
turn trunk cork H |1 0 .115 .22 .122 .78 .083|1 0 .121 .24 .129 .80 .090|1 0 .13 .27 .138 .83 .100|1 0 .142 .31 .150 .87 .113
turn stem-1 east-fork L |1 -.04 .097 .59 .073|1 -.05 .105 .60 .081|1 -.07 .115 .62 .091|1 -.09 .127 .65 .104
turn stem-2 front-fork H |1 -.04 .09 .57 .07|1 -.05 .098 .59 .078|1 -.07 .108 .61 .088|1 -.09 .12 .64 .10
turn stem-3 west-fork L |1 -.04 .10 .60 .07|1 -.05 .108 .62 .078|1 -.07 .118 .64 .088|1 -.09 .13 .67 .101
turn stem-4 centre-fork H |1 -.04 .08 .62 .064|1 -.05 .088 .64 .072|1 -.07 .098 .66 .082|1 -.09 .11 .69 .094
blade pad-a1 east-base O |-.045 .064 .27 .17 .54 .06 .047|-.055 .071 .27 .178 .55 .067 .054|-.067 .08 .27 .188 .56 .076 .062|-.082 .091 .27 .20 .58 .087 .071
blade pad-a11 east-mid V |-.043 .059 .23 .15 .46 .053 .044|-.054 .066 .23 .158 .47 .060 .051|-.066 .075 .23 .168 .48 .069 .059|-.081 .086 .23 .18 .50 .080 .068
blade pad-a111 east-tip O |-.042 .051 .19 .136 .40 .043 .039|-.053 .058 .19 .144 .41 .050 .046|-.065 .067 .19 .154 .42 .059 .054|-.080 .078 .19 .166 .44 .070 .063
blade pad-a2 rear-base V |-.043 .057 .24 .15 .49 .054 .043|-.054 .064 .24 .158 .50 .061 .050|-.066 .073 .24 .168 .51 .070 .058|-.081 .084 .24 .18 .53 .081 .067
blade pad-a21 rear-mid O |-.042 .050 .21 .136 .43 .046 .036|-.053 .057 .21 .144 .44 .053 .043|-.065 .066 .21 .154 .45 .062 .051|-.080 .077 .21 .166 .47 .073 .060
blade pad-a211 rear-tip V |-.040 .042 .17 .117 .36 .039 .030|-.051 .049 .17 .125 .37 .046 .037|-.063 .058 .17 .135 .38 .055 .045|-.078 .069 .17 .147 .40 .066 .054
blade pad-c1 west-base V |-.04 .060 .27 .161 .52 .057 .046|-.052 .067 .27 .169 .53 .064 .053|-.065 .076 .27 .179 .54 .073 .061|-.080 .087 .27 .191 .56 .084 .070
blade pad-c11 west-mid O |-.041 .052 .22 .145 .45 .052 .038|-.052 .059 .22 .153 .46 .059 .045|-.064 .068 .22 .163 .47 .068 .053|-.079 .079 .22 .175 .49 .079 .062
blade pad-c111 west-tip V |-.039 .045 .18 .13 .38 .044 .034|-.050 .052 .18 .138 .39 .051 .041|-.062 .061 .18 .148 .40 .060 .049|-.077 .072 .18 .16 .42 .071 .058
blade pad-b1 front-base O |-.045 .06 .27 .155 .53 .057 .045|-.056 .067 .27 .163 .54 .064 .052|-.068 .076 .27 .173 .55 .073 .060|-.083 .087 .27 .185 .57 .084 .069
blade pad-b11 front-mid V |-.043 .053 .21 .139 .45 .05 .037|-.054 .060 .21 .147 .46 .057 .044|-.066 .069 .21 .157 .47 .066 .052|-.081 .080 .21 .169 .49 .077 .061
blade pad-b111 front-tip O |-.041 .046 .18 .123 .38 .042 .031|-.052 .053 .18 .131 .39 .049 .038|-.064 .062 .18 .141 .40 .058 .046|-.079 .073 .18 .153 .42 .069 .055
blade pad-d1 central-pad O |-.04 .064 .26 .148 .52 .057 .044|-.052 .071 .26 .156 .53 .064 .051|-.065 .080 .26 .166 .54 .073 .059|-.080 .091 .26 .178 .56 .084 .068
blade pad-d11 upper-pad V |-.04 .055 .21 .13 .45 .05 .037|-.052 .062 .21 .138 .46 .057 .044|-.065 .071 .21 .148 .47 .066 .052|-.080 .082 .21 .16 .49 .077 .061
blade pad-d111 high-pad O |-.04 .049 .18 .115 .38 .044 .031|-.052 .056 .18 .123 .39 .051 .038|-.065 .065 .18 .133 .40 .060 .046|-.080 .076 .18 .145 .42 .071 .055
blade pad-d1111 top-bud V |-.03 .034 .12 .071 .24 .025 .022|-.04 .040 .12 .078 .24 .03 .028|-.05 .047 .12 .086 .24 .036 .034|-.06 .056 .12 .096 .24 .043 .041
turn fruit-c111-3 west-pear M@opuntia-fruit |.88 -.013 .025 .04 .042 .08 .022|.90 -.019 .030 .04 .048 .08 .027|.92 -.026 .036 .04 .055 .08 .033|.95 -.035 .043 .04 .063 .09 .040
turn fruit-a111-1 east-pear M@opuntia-fruit |.9 -.014 .024 .04 .040 .08 .021|.92 -.020 .029 .04 .046 .08 .026|.94 -.027 .035 .04 .053 .08 .032|.97 -.036 .042 .04 .061 .09 .039
turn fruit-b111-3 front-pear M@opuntia-fruit |.9 -.012 .023 .04 .038 .08 .020|.92 -.018 .028 .04 .044 .08 .025|.94 -.025 .034 .04 .051 .08 .031|.97 -.034 .041 .04 .059 .09 .038
""")
s.finish(["Flattened luminous pads grow joint to joint from a corky stock and carry small magenta pears.","Flache leuchtende Glieder wachsen Gelenk an Gelenk aus einem korkigen Stamm und tragen kleine magentafarbene Früchte.","Four low branches spread under a taller central chain of upright pads.","Vier niedrige Äste breiten sich unter einer höheren mittleren Kette aufrechter Glieder aus."],[["Jointed pads and three fruit lights.","Gegliederte Sprosse und drei Fruchtlichter.","Spine clusters.","Stachelbüschel."],["Five visible pad chains cross in plan.","Fünf sichtbare Gliederketten kreuzen sich im Grundriss.","Areole dots.","Areolenpunkte."],["Broader pads surround the high central shoot.","Breitere Glieder umgeben den hohen Mitteltrieb.","Small secondary pads.","Kleine Nebenglieder."],["The upright centre and fruit-tipped arms remain distinct.","Aufrechte Mitte und fruchtbesetzte Arme bleiben erkennbar.","Individual spines.","Einzelne Stacheln."]])
