"""🖋️ Fifteen longitudinal lamellae span between steel bearings; finger joints break the grain in staggered positions."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['glulam', 'steel']
NOTES=text(*["Fifteen longitudinal lamellae span between steel bearings; finger joints break the grain in staggered positions.","Fünfzehn Längslamellen überspannen Stahllager; versetzte Keilzinken unterbrechen die Maserung."])
DECISIONS=bilingual_decisions([["Fifteen laminations and staggered finger joints.","Fünfzehn Lamellen und versetzte Keilzinken."],["The bearings flank the regular lamination lines.","Die Lager fassen den regelmäßigen Lamellenstrich."],["Grouped laminations preserve the depth.","Gebündelte Lamellen zeigen die Trägerhöhe."],["Long timber member on two steel seats.","Langer Holzträger auf zwei Stahllagern."]],["Fifteen longitudinal lamellae span between steel bearings; finger joints break the grain in staggered positions.","Fünfzehn Längslamellen überspannen Stahllager; versetzte Keilzinken unterbrechen die Maserung."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all timber beam W y/12 0 4000,20,0,4000,80 4000,620,0,4000,80
50/100 bond1 beam L x/2 0 0,60,80,2.2,2.2 8000,60,80,2.2,2.2
50/100 joint1 beam K x/2 0 1437,26,80,3,3 1475,56,80,3,3
50/100 bond2 beam L x/2 0 0,100,80,2.2,2.2 8000,100,80,2.2,2.2
50/100 joint2 beam K x/2 0 2014,66,80,3,3 2052,96,80,3,3
50/100/200/500 bond3 beam L x/2 0 0,140,80,2.2,2.2 8000,140,80,2.2,2.2
50/100 joint3 beam K x/2 0 2591,106,80,3,3 2629,136,80,3,3
50/100 bond4 beam L x/2 0 0,180,80,2.2,2.2 8000,180,80,2.2,2.2
50/100 joint4 beam K x/2 0 3168,146,80,3,3 3206,176,80,3,3
50/100 bond5 beam L x/2 0 0,220,80,2.2,2.2 8000,220,80,2.2,2.2
50/100 joint5 beam K x/2 0 3745,186,80,3,3 3783,216,80,3,3
50/100/200/500 bond6 beam L x/2 0 0,260,80,2.2,2.2 8000,260,80,2.2,2.2
50/100 joint6 beam K x/2 0 4322,226,80,3,3 4360,256,80,3,3
50/100 bond7 beam L x/2 0 0,300,80,2.2,2.2 8000,300,80,2.2,2.2
50/100 joint7 beam K x/2 0 4899,266,80,3,3 4937,296,80,3,3
50/100 bond8 beam L x/2 0 0,340,80,2.2,2.2 8000,340,80,2.2,2.2
50/100 joint8 beam K x/2 0 5476,306,80,3,3 5514,336,80,3,3
50/100/200/500 bond9 beam L x/2 0 0,380,80,2.2,2.2 8000,380,80,2.2,2.2
50/100 joint9 beam K x/2 0 6053,346,80,3,3 6091,376,80,3,3
50/100 bond10 beam L x/2 0 0,420,80,2.2,2.2 8000,420,80,2.2,2.2
50/100 joint10 beam K x/2 0 6630,386,80,3,3 6668,416,80,3,3
50/100 bond11 beam L x/2 0 0,460,80,2.2,2.2 8000,460,80,2.2,2.2
50/100 joint11 beam K x/2 0 1157,426,80,3,3 1195,456,80,3,3
50/100/200/500 bond12 beam L x/2 0 0,500,80,2.2,2.2 8000,500,80,2.2,2.2
50/100 joint12 beam K x/2 0 1734,466,80,3,3 1772,496,80,3,3
50/100 bond13 beam L x/2 0 0,540,80,2.2,2.2 8000,540,80,2.2,2.2
50/100 joint13 beam K x/2 0 2311,506,80,3,3 2349,536,80,3,3
50/100 bond14 beam L x/2 0 0,580,80,2.2,2.2 8000,580,80,2.2,2.2
50/100 joint14 beam K x/2 0 2888,546,80,3,3 2926,576,80,3,3
all sole51 beam K y/12 1 200,0,0,149,79 200,20,0,149,79
all sole7651 beam K y/12 1 7800,0,0,149,79 7800,20,0,149,79
50 grain315 beam L x/2 0 315,132,80,1,1 440,136,80,3,1 606,133,80,1,1
50 grain3240 beam L x/2 0 3240,414,80,1,1 3365,418,80,3,1 3531,415,80,1,1
50 grain4860 beam L x/2 0 4860,247,80,1,1 4985,251,80,3,1 5151,248,80,1,1
50 grain6710 beam L x/2 0 6710,583,80,1,1 6835,587,80,3,1 7001,584,80,1,1
"""
def draw(a,s):
    plates(Kit("glulam-beam",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("glulam-beam",None,m),s,M,PLATES)
