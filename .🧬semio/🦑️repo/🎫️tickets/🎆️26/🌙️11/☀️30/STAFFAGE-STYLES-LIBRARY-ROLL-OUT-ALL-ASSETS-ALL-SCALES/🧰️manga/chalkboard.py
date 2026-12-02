"""🖋️ A dark sliding chalk leaf travels across two fixed boards below a bright header rail."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['enamel-board', 'mdf-core', 'aluminium-frame', 'chalk', 'sponge', 'polyamide', 'beech-wood']
NOTES=text(*["A dark sliding chalk leaf travels across two fixed boards below a bright header rail.","Eine dunkle Schiebetafel läuft vor zwei festen Tafeln unter einer hellen Kopfschiene."])
DECISIONS=bilingual_decisions([["Chalk marks, eraser and trolley blocks.","Kreidespuren, Schwamm und Laufwagen."],["Sliding border and chalk tray.","Schieberahmen und Kreideleiste."],["Sliding dark rectangle with pale edges.","Dunkles Schiebefeld mit hellen Kanten."],["Two broad writing fields and a header.","Zwei breite Schreibfelder und Kopfschiene."]],["A dark sliding chalk leaf travels across two fixed boards below a bright header rail.","Eine dunkle Schiebetafel läuft vor zwei festen Tafeln unter einer hellen Kopfschiene."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all rear frame W y/12 2 0,32,-29,2000,11 0,1240,-29,2000,11
all fixed-0 frame K y/12 0 -998,64,-14,990,6 -998,1200,-14,990,6
all fixed-1 frame K y/12 0 998,64,-14,990,6 998,1200,-14,990,6
all header frame W y/12 2 0,1203,-4,2000,35 0,1260,-4,2000,35
all tray tray W y/12 2 0,0,7.5,2000,32.5 0,31,7.5,2000,32.5
all leaf-edge leaf W y/12 2 -998,65,8,998,11 -998,1207,8,998,11
all slate leaf K y/12 0 -998,85,21,980,3 -998,1187,21,980,3
50/100 eraser tray W y/12 4 1185,29,22,75,14 1185,60,22,75,14
50 chalk tray W y/12 3 727.5,30,32,41.5,3 727.5,39,32,41.5,3
50/100/200 car-0 leaf K y/12 5 -1865,1197,15,31,11 -1865,1227,15,31,11
50/100/200 car-1 leaf K y/12 5 -94,1197,15,31,11 -94,1227,15,31,11
50 chalk-line leaf W x/2 3 -1380,622,25,3,1 -1222,650,25,4,1 -1163,645,25,2,1
"""
def draw(a,s):
    plates(Kit("chalkboard",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("chalkboard",None,m),s,M,PLATES)
