"""🪑 Two parallel mattresses sit above the stacked headboard and footboard of a dismantled bed."""
from plant_studio import Plant
s=Plant("used-double-bed","pine-aged","ticking-faded","🛋️furniture")
s.cut("""
crystal blanket pad V@moving-blanket|-.020 2.38 0 .008 -.90 .90 .019 .13|-.020 2.38 0 .012 -.90 .90 .025 .16|-.020 2.38 0 .017 -.90 .90 .032 .19|-.020 2.38 0 .025 -.90 .90 .041 .23
crystal rail-l rail-l H|.10 2.105 .006 .206 .781 .835 .016 .14|.10 2.105 .006 .206 .777 .835 .020 .17|.10 2.105 .006 .206 .771 .835 .026 .20|.10 2.105 .006 .206 .761 .835 .031 .23
crystal rail-r rail-r H|.10 2.105 .006 .206 -.835 -.781 .016 .14|.10 2.105 .006 .206 -.835 -.777 .020 .17|.10 2.105 .006 .206 -.835 -.771 .026 .20|.10 2.105 .006 .206 -.835 -.761 .031 .23
crystal beam spine D|.078 2.128 .006 .081 -.020 .020 .008 .14|.078 2.128 .006 .081 -.023 .023 .011 .17|.078 2.128 .006 .081 -.029 .029 .015 .20|.078 2.128 .006 .081 -.036 .036 .018 .23
crystal base-l left-deck L@birch-slat|.102 2.103 .081 .151 .003 .802 .017 .13|.102 2.103 .078 .151 .003 .802 .022 .16|.102 2.103 .072 .151 .003 .802 .028 .19|.102 2.103 .064 .151 .003 .802 .036 .23
crystal base-r right-deck L@birch-slat|.102 2.103 .081 .151 -.802 -.003 .017 .13|.102 2.103 .078 .151 -.802 -.003 .022 .16|.102 2.103 .072 .151 -.802 -.003 .028 .19|.102 2.103 .064 .151 -.802 -.003 .036 .23
crystal headboard head H|.10 1.02 .206 .276 -.835 .835 .022 .14|.10 1.02 .203 .276 -.835 .835 .028 .17|.10 1.02 .198 .276 -.835 .835 .035 .20|.10 1.02 .19 .276 -.835 .835 .044 .23
crystal footboard foot H|1.685 2.105 .206 .276 -.835 .835 .022 .14|1.685 2.105 .203 .276 -.835 .835 .028 .17|1.685 2.105 .198 .276 -.835 .835 .035 .20|1.685 2.105 .19 .276 -.835 .835 .044 .23
crystal mattress-l left-pad O|.102 2.103 .276 .476 .003 .8 .057 .14|.102 2.103 .273 .476 .003 .8 .067 .17|.102 2.103 .268 .476 .003 .8 .08 .20|.102 2.103 .261 .476 .003 .8 .097 .23
crystal mattress-r right-pad C|.103 2.103 .276 .476 -.8 -.003 .057 .14|.103 2.103 .273 .476 -.8 -.003 .067 .17|.103 2.103 .268 .476 -.8 -.003 .08 .20|.103 2.103 .261 .476 -.8 -.003 .097 .23
""")
s.finish(["Two parallel mattresses sit above the stacked headboard and footboard of a dismantled bed.","Zwei parallele Matratzen liegen über dem gestapelten Kopf- und Fußteil eines zerlegten Betts.","The paired narrow mattresses share a low rectangular transport footprint.","Die beiden schmalen Matratzen bilden gemeinsam eine flache rechteckige Transportfläche."],[["Separate rails and stacked boards","Getrennte Zargen und gestapelte Bretter","Hardware bag","Beschlagbeutel"],["Two mattress halves","Zwei Matratzenhälften","Spring pattern","Federmuster"],["Divided deck on wide blanket","Geteilter Rost auf breiter Decke","Slat joints","Lattenfugen"],["Twin low pads in transport position","Zwei niedrige Polster in Transportlage","Ticking stripe","Bezugsstreifen"]])
