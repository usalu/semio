"""🖋️ Eight ribbed panels stand edgewise with the front radiator free of the straps."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['painted-steel', 'rack-steel', 'steel', 'brass', 'abs-plastic', 'polyester', 'softwood']
NOTES=text(*["Eight ribbed panels stand edgewise with the front radiator free of the straps.","Acht Rippenplatten stehen hochkant, der vordere Heizkörper ist frei."])
DECISIONS=bilingual_decisions([["Panel flutes and bottom valves","Profilrippen und Bodenventile"],["Ratchet straps and individual panels","Zurrgurte und einzelne Platten"],["Separate loose radiator and rack","Loser Heizkörper und Gestell"],["Stored panel stack on pallet","Plattenstapel auf Palette"]],["Eight ribbed panels stand edgewise with the front radiator free of the straps.","Acht Rippenplatten stehen hochkant, der vordere Heizkörper ist frei."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all runner-0 pallet L y/12 6 600,0,-337.5,600,40.5 600,90,-337.5,600,40.5
all runner-1 pallet L y/12 6 600,0,2.5,600,40.5 600,90,2.5,600,40.5
all runner-2 pallet L y/12 6 600,0,342.5,600,40.5 600,90,342.5,600,40.5
all deck-0 pallet W y/12 6 94.5,90,0,94.5,400 94.5,144,0,94.5,400
all deck-1 pallet W y/12 6 340.5,90,0,94.5,400 340.5,144,0,94.5,400
all deck-2 pallet W y/12 6 586.5,90,0,94.5,400 586.5,144,0,94.5,400
all deck-3 pallet W y/12 6 832.5,90,0,94.5,400 832.5,144,0,94.5,400
all deck-4 pallet W y/12 6 1078.5,90,0,94.5,400 1078.5,144,0,94.5,400
all rail-0 pallet D y/12 1 177,144,-1,40,402 177,224,-1,40,402
all rail-1 pallet D y/12 1 947,144,-1,40,402 947,224,-1,40,402
all radiator-0 radiator W y/9 0 560,224,-352,500,48 560,824,-352,500,48
100 grille-0 radiator D y/12 2 560,819,-352,480,34 560,825,-352,480,34
50 flute-0 radiator L y/4 0 94,259,-402,6,2 94,790,-402,6,2
50 flute-1 radiator L y/4 0 147,259,-402,6,2 147,790,-402,6,2
50 flute-2 radiator L y/4 0 200,259,-402,6,2 200,790,-402,6,2
50 flute-3 radiator L y/4 0 253,259,-402,6,2 253,790,-402,6,2
50 flute-4 radiator L y/4 0 306,259,-402,6,2 306,790,-402,6,2
50 flute-5 radiator L y/4 0 359,259,-402,6,2 359,790,-402,6,2
50 flute-6 radiator L y/4 0 412,259,-402,6,2 412,790,-402,6,2
50 flute-7 radiator L y/4 0 465,259,-402,6,2 465,790,-402,6,2
50 flute-8 radiator L y/4 0 518,259,-402,6,2 518,790,-402,6,2
50 flute-9 radiator L y/4 0 571,259,-402,6,2 571,790,-402,6,2
50 flute-10 radiator L y/4 0 624,259,-402,6,2 624,790,-402,6,2
50 flute-11 radiator L y/4 0 677,259,-402,6,2 677,790,-402,6,2
50 flute-12 radiator L y/4 0 730,259,-402,6,2 730,790,-402,6,2
50 flute-13 radiator L y/4 0 783,259,-402,6,2 783,790,-402,6,2
50 flute-14 radiator L y/4 0 836,259,-402,6,2 836,790,-402,6,2
50 flute-15 radiator L y/4 0 889,259,-402,6,2 889,790,-402,6,2
50 flute-16 radiator L y/4 0 942,259,-402,6,2 942,790,-402,6,2
50 flute-17 radiator L y/4 0 995,259,-402,6,2 995,790,-402,6,2
all valve-0 radiator D y/12 3 973,218,-418,7,18 973,243,-418,7,18
all valve-1 radiator D y/12 3 1023,218,-418,7,18 1023,243,-418,7,18
all radiator-1 stack W y/9 0 560,224,-253,500,48 560,824,-253,500,48
100 grille-1 stack D y/12 2 560,819,-253,480,34 560,825,-253,480,34
all radiator-2 stack W y/9 0 560,224,-154,500,48 560,824,-154,500,48
100 grille-2 stack D y/12 2 560,819,-154,480,34 560,825,-154,480,34
all radiator-3 stack W y/9 0 560,224,-55,500,48 560,824,-55,500,48
100 grille-3 stack D y/12 2 560,819,-55,480,34 560,825,-55,480,34
all radiator-4 stack W y/9 0 560,224,44,500,48 560,824,44,500,48
100 grille-4 stack D y/12 2 560,819,44,480,34 560,825,44,480,34
all radiator-5 stack W y/9 0 560,224,143,500,48 560,824,143,500,48
100 grille-5 stack D y/12 2 560,819,143,480,34 560,825,143,480,34
all radiator-6 stack W y/9 0 560,224,242,500,48 560,824,242,500,48
100 grille-6 stack D y/12 2 560,819,242,480,34 560,825,242,480,34
all radiator-7 stack W y/9 0 560,224,341,500,48 560,824,341,500,48
100 grille-7 stack D y/12 2 560,819,341,480,34 560,825,341,480,34
all webbing-0 stack D y/12 5 252.5,822,49,17.5,344 252.5,825,49,17.5,344
all return-0 stack D y/12 5 252.5,228,-300.5,17.5,2.5 252.5,824,-300.5,17.5,2.5
all webbing-1 stack D y/12 5 827.5,822,49,17.5,344 827.5,825,49,17.5,344
all return-1 stack D y/12 5 827.5,228,-300.5,17.5,2.5 827.5,824,-300.5,17.5,2.5
"""
def draw(a,s):
    plates(Kit("used-panel-radiator-pallet",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-panel-radiator-pallet",None,m),s,M,PLATES)
