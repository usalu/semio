"""🌿 Four branching stems hold sharp, radial blade clusters over a flared yucca foot."""
from plant_studio import Plant
s=Plant("yucca","yucca-stem","yucca-leaf")
s.cut("""
turn foot basal-flare D |1 0 .253 .18 .216 .50 .13|1 0 .26 .20 .222 .52 .141|1 0 .27 .23 .23 .55 .154|1 0 .285 .27 .242 .59 .172
turn trunk stock H |1 -.04 .13 .74 .105|1 -.06 .14 .77 .114|1 -.09 .152 .81 .127|1 -.13 .169 .87 .144
turn stem-a right-fork L |1 -.06 .09 1.03 .065|1 -.08 .1 1.07 .075|1 -.11 .115 1.12 .088|1 -.15 .135 1.19 .105
turn stem-b left-fork H |1 -.05 .083 .84 .059|1 -.07 .093 .87 .068|1 -.10 .106 .92 .080|1 -.14 .124 .98 .096
turn stem-c rear-fork L |1 -.05 .085 .64 .06|1 -.07 .095 .67 .069|1 -.10 .108 .72 .081|1 -.14 .126 .78 .097
turn stem-d axial-fork H |1 -.06 .097 1.19 .063|1 -.08 .106 1.22 .072|1 -.11 .119 1.27 .084|1 -.15 .137 1.33 .10
blade leaf-a-06 east-sword O |-.045 .045 .35 .095 .70 .012 .022|-.055 .052 .34 .104 .70 .015 .026|-.07 .061 .32 .116 .7 .020 .031|-.09 .074 .30 .132 .71 .026 .038
blade leaf-a-07 fore-sword V |-.043 .04 .33 .088 .70 .01 .02|-.054 .048 .32 .097 .70 .014 .024|-.069 .058 .30 .11 .70 .019 .029|-.089 .071 .28 .125 .71 .025 .036
blade leaf-b-07 west-sword O |-.045 .044 .34 .093 .72 .011 .021|-.056 .051 .33 .103 .72 .015 .025|-.071 .060 .31 .115 .72 .020 .030|-.091 .073 .29 .131 .73 .026 .037
blade leaf-c-07 rear-sword V |-.042 .04 .34 .09 .71 .012 .021|-.053 .048 .33 .10 .71 .016 .025|-.068 .058 .31 .112 .71 .021 .030|-.088 .071 .29 .128 .72 .027 .037
blade leaf-d-16 terminal O |-.039 .039 .30 .08 .66 .011 .018|-.05 .046 .29 .089 .66 .015 .022|-.065 .055 .27 .101 .66 .02 .027|-.085 .068 .25 .116 .68 .026 .034
blade leaf-d-14 angled-tip C |-.04 .036 .32 .083 .69 .01 .017|-.05 .044 .31 .092 .69 .014 .021|-.065 .054 .29 .104 .69 .019 .026|-.085 .067 .27 .119 .70 .025 .033
blade leaf-b-12 lower-west V |-.04 .034 .28 .078 .68 .011 .019|-.05 .042 .27 .087 .68 .015 .023|-.065 .052 .25 .099 .68 .020 .028|-.085 .065 .23 .114 .69 .026 .035
blade leaf-c-01 lower-spike O |-.038 .034 .29 .076 .64 .010 .018|-.049 .041 .28 .085 .64 .014 .022|-.064 .050 .26 .097 .64 .019 .027|-.084 .063 .24 .111 .65 .025 .034
""")
s.finish(["Four branching stems hold sharp, radial blade clusters over a flared yucca foot.","Vier verzweigte Stämme tragen scharfe radiale Blattgruppen über einem verbreiterten Yuccafuß.","A two-metre spread of swords surrounds the highest tip near three metres.","Eine zwei Meter breite Blattkrone umgibt die knapp drei Meter hohe Spitze."],[["Eight spear leaves radiate from four junctions.","Acht Lanzettblätter strahlen aus vier Knoten.","Individual leaf fibres.","Einzelne Blattfasern."],["Oblique swords frame the upright centre.","Schräge Schwerter rahmen die aufrechte Mitte.","Fine blade ribs.","Feine Spreitenrippen."],["A flared trunk separates four crowns.","Ein verbreiterter Stamm trennt vier Kronen.","Small basal leaves.","Kleine Grundblätter."],["The tall tip and outstretched lateral blades remain distinct.","Die hohe Spitze und seitlich gestreckten Blätter bleiben erkennbar.","Fibrous leaf edges.","Faserige Blattränder."]])
