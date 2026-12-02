"""🖋️ A hand lever drives the fluted pump above a granite trough filled to the overflow."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['cast-iron-painted', 'cast-iron-rusted', 'cast-iron-polished', 'steel-rod-greased', 'galvanised-pipe', 'piston-brass-leather', 'granite-weathered', 'algae-biofilm', 'water', 'concrete-weathered']
NOTES=text(*["A hand lever drives the fluted pump above a granite trough filled to the overflow.","Ein Handhebel treibt die kannelierte Pumpe über dem bis zum Überlauf gefüllten Granittrog."])
DECISIONS=bilingual_decisions([["Fluting, lever bracket, jet and overflow lip.","Kannelierung, Hebelgabel, Strahl und Überlaufkante."],["Lever linkage, fluted stand and basin.","Hebelgestänge, gerillter Ständer und Becken."],["Spout, handle and open trough.","Auslauf, Griff und offener Trog."],["Hand pump and full granite trough.","Handpumpe und gefüllter Granittrog."]],["A hand lever drives the fluted pump above a granite trough filled to the overflow.","Ein Handhebel treibt die kannelierte Pumpe über dem bis zum Überlauf gefüllten Granittrog."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all slab footing W y/12 9 420,-250,0,680,360 420,0,0,680,360
all column column W y/2 0 0,0,0,145,145 0,62,0,146,146 0,107,0,95,95 0,172,0,83,83 0,567,0,59,59 0,614,0,81,81 0,680,0,75,75
all head head W y/2 0 0,650,0,83,83 0,710,0,98,98 0,1086,0,77,77 0,1132,0,88,88 0,1181,0,54,54 0,1207,0,21,21
all spout head W x/2 0 62,795,0,40,40 129,794,0,35,35 236,768,0,31,31 293,731,0,32,31
all lip head K y/2 1 300,700,0,38,38 297,725,0,36,36 284,744,0,31,31
all fork-29 head K y/2 0 -57,1000,-29,15,15 -104,1106,-29,15,15
all fork29 head K y/2 0 -57,1000,29,15,15 -104,1106,29,15,15
all lever lever W x/2 2 -713,926,0,15,16 -642,951,0,21,19 -520,1049,0,15,15 -329,1214,0,15,14 -247,1263,0,15,14 -179,1221,0,15,14 -100,1100,0,17,17 -12,1072,0,12,12
all rod rod K y/2 3 -10,772,0,8,8 -10,1080,0,8,8
all basin-floor trough W y/12 6 600,0,0,450,315 600,98,0,450,315
all front-wall trough L y/12 6 1005,80,0,45,315 1005,430,0,45,315
all rear-wall trough W y/12 6 190,80,0,40,315 190,500,0,40,315
all side-277 trough W y/12 6 602.5,80,-277,389.5,38 602.5,500,-277,389.5,38
all side277 trough W y/12 6 602.5,80,277,389.5,38 602.5,500,277,389.5,38
all surface water L y/12 8 595.5,99,0,367.5,240 595.5,420,0,367.5,240
all stream1 jet-1 W y/2 8 300,320,0,6,6 300,416,0,6,6
all stream2 jet-2 W y/2 8 300,225,0,6,6 300,321,0,6,6
all stream3 jet-3 W y/2 8 300,130,0,6,6 300,226,0,6,6
50/100 flute-2 column K y/2 0 32.347,158,-74.261,3,3 24.36,566,-55.925,3,3
50/100 flute-1 column K y/2 0 67.753,158,-44.39,3,3 51.024,566,-33.429,3,3
50/100 flute0 column K y/2 0 81,158,0,3,3 61,566,0,3,3
50/100 flute1 column K y/2 0 67.753,158,44.39,3,3 51.024,566,33.429,3,3
50/100 flute2 column K y/2 0 32.347,158,74.261,3,3 24.36,566,55.925,3,3
50 scale head W y/12 1 317,700,2,2,16 317,726,2,2,16
all overflow-left trough L y/10 6 1005,429,-174,45,140 1005,500,-174,45,140
all overflow-right trough L y/10 6 1005,429,174,45,140 1005,500,174,45,140
"""
def draw(a,s):
    plates(Kit("used-pump-drinking-fountain",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-pump-drinking-fountain",None,m),s,M,PLATES)
