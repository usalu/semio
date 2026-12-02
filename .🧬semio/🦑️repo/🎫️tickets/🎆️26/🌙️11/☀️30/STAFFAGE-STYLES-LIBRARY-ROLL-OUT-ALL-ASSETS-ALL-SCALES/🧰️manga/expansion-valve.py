"""🖋️ A brass elbow valve carries its diaphragm and remote capillary bulb."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['brass', 'copper', 'stainless-steel']
NOTES=text(*["A brass elbow valve carries its diaphragm and remote capillary bulb.","Ein Messing-Eckventil trägt Membrandose und Kapillarfühler."])
DECISIONS=bilingual_decisions([["Flare nuts, bulb clamp and capillary","Bördelmuttern, Schelle und Kapillare"],["Diaphragm head and curved capillary","Membrandose und Kapillarbogen"],["Valve and separate sensing bulb","Ventil und separater Fühler"],["Connected valve and pipe volume","Ventil und Rohrkörper"]],["A brass elbow valve carries its diaphragm and remote capillary bulb.","Ein Messing-Eckventil trägt Membrandose und Kapillarfühler."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all inlet body L y/2 1 0,0,0,7,7 0,62,0,7,7
all nut body W y/4 0 0,34,0,13,13 0,54,0,13,13
all body body L y/4 0 0,52,0,13,13 0,63,0,18,16 0,84,0,17,16 0,90,0,12,12
all dome head W y/2 2 0,86,0,14,14 0,94,0,29,29 0,103,0,29,29 0,118,0,14,14 0,120,0,6,6
all outlet body L x/2 1 10,68,0,7,7 82,68,0,7,7
all outlet-nut body W x/4 0 20,68,0,13,13 38,68,0,13,13
all suction body W x/2 1 -114,58,18,10,10 -34,58,18,10,10
all bulb bulb L x/2 1 -97,71,24,7,7 -58,71,24,7,7
all capillary head D x/2 1 -60,97,26,2,2 -17,102,0,2,2
all tail bulb D y/2 1 -70,75,25,2,2 -60,97,26,2,2
50 clamp-0 bulb K x/2 2 -87,67,22,10,9 -84,67,22,10,9
50 clamp-1 bulb K x/2 2 -68,67,22,10,9 -65,67,22,10,9
"""
def draw(a,s):
    plates(Kit("expansion-valve",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("expansion-valve",None,m),s,M,PLATES)
