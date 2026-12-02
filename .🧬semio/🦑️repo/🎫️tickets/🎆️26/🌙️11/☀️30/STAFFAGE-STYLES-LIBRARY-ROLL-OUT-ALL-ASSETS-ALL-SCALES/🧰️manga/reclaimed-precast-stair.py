"""🖋️ A flight stored flat on its waist exposes nine inclined tread faces and two chipped bearing ends."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['reinforced-concrete', 'terrazzo', 'softwood', 'cement-mortar', 'steel']
NOTES=text(*["A flight stored flat on its waist exposes nine inclined tread faces and two chipped bearing ends.","Ein auf der Laufplatte gelagerter Lauf zeigt neun geneigte Tritte und zwei beschädigte Auflagerenden."])
DECISIONS=bilingual_decisions([["Terrazzo noses, broken nib and cut bars.","Terrazzokanten, gebrochene Konsole und Schnittstäbe."],["Nine distinct tread noses on the inclined waist.","Neun deutliche Stufenkanten auf der Laufplatte."],["The slung flight rotates away from bearers.","Der angeschlagene Lauf dreht von den Hölzern weg."],["Stepped flight and two separate bearers.","Gezahnter Lauf und zwei getrennte Lagerhölzer."]],["A flight stored flat on its waist exposes nine inclined tread faces and two chipped bearing ends.","Ein auf der Laufplatte gelagerter Lauf zeigt neun geneigte Tritte und zwei beschädigte Auflagerenden."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all waist flight W x/12 0 -167,183,0,61,543 -15,204,0,82,550 2849,204,0,82,550 3039,193,0,70,540
all wedge0 flight W x/15 0 -39,279,0,5,550 52,342,0,62,550 287,277,0,4,550
all tread0 flight L x/12 1 48,414,0,14,549 59,412,0,14,549 286,273,0,13,549
all wedge1 flight W x/15 0 291.2,279,0,5,550 382.2,342,0,62,550 617.2,277,0,4,550
all tread1 flight L x/12 1 378.2,414,0,14,549 389.2,412,0,14,549 616.2,273,0,13,549
all wedge2 flight W x/15 0 621.4,279,0,5,550 712.4,342,0,62,550 947.4,277,0,4,550
all tread2 flight L x/12 1 708.4,414,0,14,549 719.4,412,0,14,549 946.4,273,0,13,549
all wedge3 flight W x/15 0 951.6,279,0,5,550 1042.6,342,0,62,550 1277.6,277,0,4,550
all tread3 flight L x/12 1 1038.6,414,0,14,549 1049.6,412,0,14,549 1276.6,273,0,13,549
all wedge4 flight W x/15 0 1281.8,279,0,5,550 1372.8,342,0,62,550 1607.8,277,0,4,550
all tread4 flight L x/12 1 1368.8,414,0,14,549 1379.8,412,0,14,549 1606.8,273,0,13,549
all wedge5 flight W x/15 0 1612,279,0,5,550 1703,342,0,62,550 1938,277,0,4,550
all tread5 flight L x/12 1 1699,414,0,14,549 1710,412,0,14,549 1937,273,0,13,549
all wedge6 flight W x/15 0 1942.2,279,0,5,550 2033.2,342,0,62,550 2268.2,277,0,4,550
all tread6 flight L x/12 1 2029.2,414,0,14,549 2040.2,412,0,14,549 2267.2,273,0,13,549
all wedge7 flight W x/15 0 2272.4,279,0,5,550 2363.4,342,0,62,550 2598.4,277,0,4,550
all tread7 flight L x/12 1 2359.4,414,0,14,549 2370.4,412,0,14,549 2597.4,273,0,13,549
all wedge8 flight W x/15 0 2602.6,279,0,5,550 2693.6,342,0,62,550 2928.6,277,0,4,550
all tread8 flight L x/12 1 2689.6,414,0,14,549 2700.6,412,0,14,549 2927.6,273,0,13,549
50/100 cut0 flight K x/2 4 3016,207,-442,6,6 3088,207,-442,6,6
50/100 cut1 flight K x/2 4 3016,207,-297,6,6 3088,207,-297,6,6
50/100 cut2 flight K x/2 4 3016,207,-152,6,6 3088,207,-152,6,6
50/100 cut3 flight K x/2 4 3016,207,-7,6,6 3088,207,-7,6,6
50/100 cut4 flight K x/2 4 3016,207,138,6,6 3088,207,138,6,6
50/100 cut5 flight K x/2 4 3016,207,283,6,6 3088,207,283,6,6
50/100 cut6 flight K x/2 4 3016,207,428,6,6 3088,207,428,6,6
all stub4 flight K x/2 4 -202,176,-381,5,5 -159,198,-381,5,5
all stub295 flight K x/2 4 -202,176,-90,5,5 -159,198,-90,5,5
all stub684 flight K x/2 4 -202,176,299,5,5 -159,198,299,5,5
all seat-lower bearer-lower L y/12 2 159,0,0,60,700 159,120,0,60,700
all seat-upper bearer-upper L y/12 2 2417,0,0,60,700 2417,120,0,60,700
all mortar flight D y/12 3 -93,115,18,68,342 -93,126,18,68,342
50/100 chip flight K x/2 0 686,395,548,5,5 744,373,548,5,5
"""
def draw(a,s):
    plates(Kit("reclaimed-precast-stair",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("reclaimed-precast-stair",None,m),s,M,PLATES)
