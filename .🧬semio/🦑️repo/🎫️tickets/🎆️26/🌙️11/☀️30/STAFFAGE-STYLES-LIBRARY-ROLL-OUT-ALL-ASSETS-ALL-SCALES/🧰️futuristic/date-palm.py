"""🌿 A ring of articulated foil fronds arches from a slender date palm over two hanging fruit bunches."""
from plant_studio import Plant
s=Plant("date-palm","palm-stem-bark","palm-frond")
s.cut("""
turn stem-1 scored-foot D |.97 -.30 .36 .38 .30 3.08 .25|.97 -.30 .37 .51 .29 3.11 .25|.98 -.30 .38 .60 .28 3.12 .26|1 -.30 .39 .80 .27 3.15 .27
turn stem-2 midshaft H |.96 -.07 .252 2.77 .226|.97 -.08 .256 2.80 .231|.98 -.10 .262 2.83 .236|1 -.14 .27 2.86 .242
turn stem-3 neck L |.98 -.08 .24 2.23 .21|.99 -.10 .246 2.28 .216|1 -.12 .25 2.32 .22|1 -.16 .26 2.36 .226
turn crown socket H |.95 -.90 .22 -.30 .34 .66 .27|.97 -.93 .23 -.28 .35 .69 .28|.99 -.96 .24 -.26 .36 .73 .29|1 -1 .25 -.24 .37 .78 .30
turn bunch-l dates-l M@date-fruit |.82 .06 .056 .56 .12 1.17 .23 1.64 .035|.85 .04 .064 .53 .13 1.14 .24 1.65 .042|.89 .02 .072 .50 .14 1.10 .25 1.66 .05|.94 .00 .081 .46 .15 1.05 .26 1.67 .06
turn bunch-r dates-r V@date-fruit |.85 .08 .05 .62 .13 1.11 .21 1.60 .04|.88 .06 .06 .59 .14 1.08 .22 1.61 .05|.91 .04 .07 .56 .15 1.05 .23 1.62 .06|.96 .01 .08 .52 .16 1.00 .25 1.64 .07
blade fr-l1a east-base L@palm-frond |-.10 .06 .96 .222 1.70 .066 .060|-.11 .07 .94 .226 1.70 .072 .066|-.12 .08 .91 .23 1.71 .080 .071|-.14 .09 .89 .235 1.72 .089 .079
blade fr-l1b east-tip O@palm-frond |-.05 .069 .72 .221 1.65 .014 .052|-.06 .076 .69 .225 1.65 .018 .058|-.07 .084 .67 .23 1.65 .023 .064|-.08 .094 .63 .234 1.66 .03 .071
blade fr-r1a west-base H@palm-frond |-.11 .065 1.04 .242 1.87 .071 .064|-.12 .073 1.01 .245 1.87 .079 .069|-.13 .082 .99 .249 1.87 .088 .075|-.15 .093 .95 .254 1.88 .098 .081
blade fr-r1b west-tip V@palm-frond |-.05 .072 .78 .24 1.80 .012 .059|-.06 .08 .75 .244 1.80 .017 .065|-.07 .089 .73 .248 1.80 .022 .070|-.08 .10 .70 .253 1.81 .029 .077
blade fr-l2a rising-base V@palm-frond |-.11 .058 1.09 .268 1.94 .074 .063|-.12 .067 1.05 .269 1.94 .082 .068|-.13 .076 1.02 .265 1.95 .090 .073|-.15 .086 .98 .26 1.96 .10 .081
blade fr-l2b rising-tip O@palm-frond |-.05 .076 .80 .27 1.87 .016 .058|-.06 .084 .77 .269 1.87 .02 .063|-.07 .092 .74 .265 1.87 .025 .069|-.08 .102 .71 .26 1.88 .031 .075
blade fr-r2a trailing-base L@palm-frond |-.11 .067 1.03 .245 1.85 .07 .063|-.12 .075 1.00 .247 1.85 .078 .069|-.13 .083 .97 .25 1.86 .087 .074|-.15 .094 .94 .253 1.86 .097 .080
blade fr-r2b trailing-tip O@palm-frond |-.05 .071 .78 .244 1.78 .014 .056|-.06 .079 .75 .246 1.78 .019 .062|-.07 .088 .72 .25 1.79 .024 .067|-.08 .098 .69 .253 1.79 .030 .074
blade fr-l3a cross-base V@palm-frond |-.09 .06 .93 .22 1.70 .066 .059|-.10 .07 .89 .226 1.70 .074 .065|-.12 .08 .86 .23 1.71 .082 .071|-.13 .09 .83 .235 1.71 .092 .078
blade fr-l3b cross-tip O@palm-frond |-.05 .068 .70 .22 1.64 .013 .051|-.06 .076 .66 .226 1.64 .018 .057|-.07 .084 .63 .23 1.65 .023 .063|-.08 .094 .60 .235 1.65 .030 .070
blade fr-l4a lateral-base H@palm-frond |-.10 .063 .94 .226 1.70 .065 .055|-.11 .07 .91 .23 1.70 .072 .06|-.12 .08 .88 .235 1.71 .08 .066|-.14 .09 .85 .24 1.71 .09 .073
blade fr-l4b lateral-tip V@palm-frond |-.05 .067 .69 .224 1.60 .014 .047|-.06 .075 .66 .23 1.61 .019 .053|-.07 .083 .62 .235 1.61 .024 .059|-.08 .093 .59 .24 1.62 .030 .066
blade fr-r3a high-back L@palm-frond |-.11 .065 1.02 .27 1.84 .070 .057|-.12 .073 .99 .26 1.84 .078 .063|-.14 .082 .95 .247 1.85 .087 .069|-.15 .093 .92 .24 1.85 .096 .076
blade fr-r3b high-back-tip O@palm-frond |-.05 .072 .75 .267 1.73 .013 .047|-.06 .081 .72 .257 1.73 .018 .053|-.07 .089 .69 .247 1.74 .023 .059|-.08 .099 .66 .24 1.74 .029 .066
blade fr-l5a tilted-base H@palm-frond |-.09 .06 .98 .23 1.77 .067 .05|-.10 .07 .95 .234 1.77 .075 .055|-.12 .08 .92 .238 1.78 .083 .061|-
blade fr-l5b tilted-tip O@palm-frond |-.04 .068 .71 .23 1.66 .012 .043|-.05 .076 .68 .234 1.66 .017 .049|-.06 .085 .65 .238 1.67 .022 .055|-
blade fr-r4a side-return L@palm-frond |-.10 .058 .90 .215 1.65 .064 .052|-.11 .067 .87 .22 1.65 .072 .058|-|-
blade fr-r4b side-return-tip O@palm-frond |-.05 .066 .66 .215 1.55 .012 .043|-.06 .074 .63 .22 1.56 .017 .048|-|-
blade fr-r5a west-return H@palm-frond |-.10 .059 .91 .217 1.66 .065 .055|-.11 .067 .88 .222 1.66 .073 .061|-.12 .075 .84 .227 1.67 .082 .067|-
blade fr-r5b west-return-tip V@palm-frond |-.05 .067 .67 .217 1.56 .012 .046|-.06 .075 .64 .222 1.56 .017 .051|-.07 .084 .61 .227 1.57 .022 .057|-
blade fr-l6a upper-east H@palm-frond |-.10 .064 1.02 .243 1.88 .069 .049|-.11 .073 .99 .247 1.88 .077 .054|-.12 .081 .96 .25 1.89 .086 .060|-
blade fr-l6b upper-east-tip O@palm-frond |-.05 .071 .76 .241 1.74 .013 .043|-.06 .08 .73 .246 1.74 .018 .048|-.07 .088 .69 .25 1.75 .023 .054|-
blade fr-r6a upper-rear H@palm-frond |-.10 .065 1.02 .244 1.88 .07 .05|-.11 .073 .99 .248 1.88 .078 .055|-|-
blade fr-r6b upper-rear-tip V@palm-frond |-.05 .072 .75 .242 1.74 .013 .041|-.06 .080 .72 .247 1.74 .018 .048|-|-
blade fr-l7a upper-west L@palm-frond |-.11 .064 1.04 .242 1.88 .07 .047|-.12 .072 1.01 .246 1.88 .078 .053|-|-
blade fr-l7b upper-west-tip O@palm-frond |-.05 .073 .77 .24 1.74 .012 .040|-.06 .08 .73 .244 1.74 .017 .046|-|-
blade fr-l8a outer-high V@palm-frond |-.10 .064 1.04 .243 1.88 .069 .048|-.11 .072 1.01 .247 1.88 .077 .054|-|-
blade fr-l8b outer-high-tip O@palm-frond |-.05 .07 .76 .241 1.74 .013 .040|-.06 .079 .72 .246 1.74 .018 .046|-|-
blade fr-r7a high-fork H@palm-frond |-.10 .065 1.05 .25 1.91 .072 .047|-.11 .073 1.02 .253 1.91 .08 .053|-.12 .081 .99 .257 1.92 .088 .059|-.14 .092 .95 .26 1.93 .098 .066
blade fr-r7b high-fork-tip V@palm-frond |-.05 .074 .78 .249 1.79 .011 .039|-.06 .082 .75 .252 1.79 .016 .045|-.07 .09 .72 .256 1.80 .021 .05|-.08 .10 .69 .26 1.80 .028 .057
blade fr-l9a spear L@palm-frond |-.11 .067 1.05 .251 1.91 .074 .048|-.12 .076 1.02 .254 1.91 .082 .054|-.14 .084 .99 .258 1.92 .091 .059|-.16 .095 .96 .26 1.93 .101 .065
blade fr-l9b spear-tip C@palm-frond |-.05 .076 .78 .25 1.80 .012 .039|-.06 .084 .75 .253 1.80 .017 .045|-.07 .092 .72 .257 1.80 .022 .051|-.08 .102 .68 .26 1.81 .029 .058
""")
s.finish(["A ring of articulated foil fronds arches from a slender date palm over two hanging fruit bunches.","Ein Kranz gegliederter Folienwedel wölbt sich an einer schlanken Dattelpalme über zwei hängenden Fruchtständen.","The exposed three-part trunk rises to a fan of jointed outer blades and an upright cyan spear.","Der freie dreiteilige Stamm trägt einen Fächer gegliederter Außenwedel und eine aufrechte cyanfarbene Spitze."],[["Separate blade joints follow the arch around the fruit clusters.","Einzelne Blattgelenke folgen dem Bogen um die Fruchtstände.","Individual dates and leaflets.","Einzelne Datteln und Fiederblättchen."],["The outer fronds still divide at their elbows.","Die Außenwedel bleiben am Knick geteilt.","Small leaflet serrations.","Kleine Fiederzähne."],["The main fronds span the fruit socket.","Die Hauptwedel überspannen den Fruchtansatz.","Four interior pairs of blades.","Vier innere Blattpaare."],["Outer arches, dates and the spear define the crown.","Außenbögen, Datteln und Spitze bestimmen die Krone.","Interior frond pairs.","Innere Wedelpaare."]])
