"""🖋️ Three tall tip-out flaps turn on low pivots in a shallow hallway carcass."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['chipboard-foil', 'hdf-back', 'aluminium-handle', 'brushed-steel', 'zinc-plated-steel', 'polyester-nonwoven']
NOTES=text(*["Three tall tip-out flaps turn on low pivots in a shallow hallway carcass.","Drei hohe Schuhklappen drehen sich um tiefe Achsen in einem schmalen Flurkorpus."])
DECISIONS=bilingual_decisions([["Lower replacement handle, worn edges and inner trays.","Ersatzgriff unten, abgenutzte Kanten und Innenschalen."],["Flaps and recessed handles.","Klappen und zurückgesetzte Griffe."],["Three separated tilt-out panels.","Drei getrennte Kippfelder."],["Narrow case, bracket and three flaps.","Schmaler Korpus, Winkel und drei Klappen."]],["Three tall tip-out flaps turn on low pivots in a shallow hallway carcass.","Drei hohe Schuhklappen drehen sich um tiefe Achsen in einem schmalen Flurkorpus."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all blanket blanket W y/12 5 270,0,0,300,450 270,15,0,300,450
all side-0 carcass W y/12 0 85,15,-392,85,8 85,1465,-392,85,8
all side-1 carcass W y/12 0 85,15,392,85,8 85,1465,392,85,8
all back carcass K y/12 1 3,40,0,3,385 3,1458,0,3,385
all cap carcass W y/12 0 86.5,1449,0,86.5,400 86.5,1465,0,86.5,400
all foot carcass K y/12 0 85,15,0,75,389 85,68,0,75,389
all fixing carcass K y/12 4 23,1465,291,23,19 23,1490,291,23,19
all front-0 flap-1 W y/12 0 170.5,77,0,8.5,382 170.5,526,0,8.5,382
all tray-0 flap-1 W y/10 0 103,88,0,54,362 78,247,0,24,360
all handle-0 flap-1 K y/12 3 189,459,0,10,92 189,471,0,10,92
50/100/200 edge-0 flap-1 K y/12 0 179,81,0.5,1,359.5 179,86,0.5,1,359.5
50/100 ends-0 flap-1 K y/12 4 157,83,385,7,6 157,97,385,7,6
all front-1 flap-2 W y/12 0 170.5,535,0,8.5,382 170.5,984,0,8.5,382
all tray-1 flap-2 W y/10 0 103,546,0,54,362 78,705,0,24,360
all handle-1 flap-2 K y/12 2 189,917,0,10,92 189,929,0,10,92
50/100/200 edge-1 flap-2 K y/12 0 179,539,0.5,1,359.5 179,544,0.5,1,359.5
50/100 ends-1 flap-2 K y/12 4 157,541,385,7,6 157,555,385,7,6
all front-2 flap-3 W y/12 0 170.5,993,0,8.5,382 170.5,1442,0,8.5,382
all tray-2 flap-3 W y/10 0 103,1004,0,54,362 78,1163,0,24,360
all handle-2 flap-3 K y/12 2 189,1375,0,10,92 189,1387,0,10,92
50/100/200 edge-2 flap-3 K y/12 0 179,997,0.5,1,359.5 179,1002,0.5,1,359.5
50/100 ends-2 flap-3 K y/12 4 157,999,385,7,6 157,1013,385,7,6
50 scuff flap-1 K y/12 0 179,105,278.5,1,45.5 179,110,278.5,1,45.5
"""
def draw(a,s):
    plates(Kit("used-shoe-cabinet",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-shoe-cabinet",None,m),s,M,PLATES)
