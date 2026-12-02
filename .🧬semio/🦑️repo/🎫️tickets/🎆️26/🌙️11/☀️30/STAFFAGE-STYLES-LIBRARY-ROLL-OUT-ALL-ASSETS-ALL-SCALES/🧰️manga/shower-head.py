"""🖋️ A riser rail and drop hose support a hand shower on an angled cradle."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['chrome', 'abs-chrome', 'epdm-hose', 'rubber-nozzle', 'water']
NOTES=text(*["A riser rail and drop hose support a hand shower on an angled cradle.","Steigrohr und Schlauchbogen tragen eine Handbrause auf schrägem Halter."])
DECISIONS=bilingual_decisions([["Nozzles, wall brackets and hose unions.","Düsen, Wandhalter und Schlauchmuttern."],["The hanging hose remains open.","Der hängende Schlauch bleibt offen."],["Tilted head and upright rail.","Geneigter Kopf und senkrechte Stange."],["Rail and deep hose bight.","Stange und tiefer Schlauchbogen."]],["A riser rail and drop hose support a hand shower on an angled cradle.","Steigrohr und Schlauchbogen tragen eine Handbrause auf schrägem Halter."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all rail rail W y/2 0 30,0,0,11,11 30,700,0,11,11
all bracket26 rail L x/2 0 0,26,0,17,17 30,26,0,14,14
all bracket674 rail L x/2 0 0,674,0,17,17 30,674,0,14,14
all elbow elbow W x/2 0 0,40,-101,31,34 49,40,-101,23,26
all lever lever K z/2 1 54,59,-119,7,7 38,43,-100,7,7
all cradle holder L x/2 1 32,620,0,17,17 104,627,0,17,17
all grip shower W y/2 1 94,586,0,17,17 165,760,0,17,17
all head head W y/2 1 162,746,0,21,30 181,776,0,35,51 185,813,0,32,55 174,840,0,19,37
50/100 nozzle0 head K y/2 3 206,781,-25,3,3 209,789,-25,3,3
50/100 nozzle25 head K y/2 3 206,781,0,3,3 209,789,0,3,3
50/100 nozzle50 head K y/2 3 206,781,25,3,3 209,789,25,3,3
all hose1 hose K y/2 2 106,330,-6,5.5,5.5 94,586,0,5.5,5.5
all hose2 hose K y/2 2 113,40,-19,5.5,5.5 106,330,-6,5.5,5.5
all hose3 hose K y/2 2 101,-205,-35,5.5,5.5 113,40,-19,5.5,5.5
all hose4 hose K y/2 2 83,-274,-53,5.5,5.5 101,-205,-35,5.5,5.5
all hose5 hose K x/2 2 63,-291,-70,5.5,5.5 83,-274,-53,5.5,5.5
all hose6 hose K y/2 2 63,-291,-70,5.5,5.5 45,-269,-85,5.5,5.5
all hose7 hose K y/2 2 45,-269,-85,5.5,5.5 38,-165,-96,5.5,5.5
all hose8 hose K y/2 2 38,-165,-96,5.5,5.5 47,34,-101,5.5,5.5
"""
def draw(a,s):
    plates(Kit("shower-head",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("shower-head",None,m),s,M,PLATES)
