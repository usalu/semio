"""🖋️ A shallow front bezel and removable side cover enclose the tower chassis."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['chassis-steel', 'bezel-abs', 'rubber-foot']
NOTES=text(*["A shallow front bezel and removable side cover enclose the tower chassis.","Eine flache Frontblende und ein abnehmbarer Seitendeckel fassen das Towergehäuse."])
DECISIONS=bilingual_decisions([["Drive bays, power button and side vents.","Laufwerksschächte, Taster und Seitenlüftung."],["Drive stripes above the intake.","Laufwerksstreifen über dem Einlass."],["Removable side panel remains distinct.","Der abnehmbare Seitendeckel bleibt abgesetzt."],["Upright tower with a dark bezel.","Stehender Tower mit dunkler Front."]],["A shallow front bezel and removable side cover enclose the tower chassis.","Eine flache Frontblende und ein abnehmbarer Seitendeckel fassen das Towergehäuse."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all chassis case W y/12 0 -4,12,0,211,97 -4,450,0,211,97
all side cover W y/12 0 -5,23,-98,206,2 -5,438,-98,206,2
all bezel case D y/6 1 214.5,12,0,10.5,100 214.5,446,0,10.5,100
all intake45 case K y/12 1 224.65,45,0,0.65,73 224.65,86,0,0.65,73
all intake119 case K y/12 1 224.65,119,0,0.65,73 224.65,160,0,0.65,73
all intake193 case K y/12 1 224.65,193,0,0.65,73 224.65,234,0,0.65,73
all bay296 case W y/12 1 223.7,296,0,1.7,81 223.7,334,0,1.7,81
all bay347 case W y/12 1 223.7,347,0,1.7,81 223.7,385,0,1.7,81
all button case W x/2 1 224,409,52,9,9 225.5,409,52,9,9
all rear case D y/12 0 -220,14,0,5,96 -220,444,0,5,96
all foot10-6 case K y/12 2 -160,0,-74,21,13 -160,14,-74,21,13
all foot10-154 case K y/12 2 -160,0,74,21,13 -160,14,74,21,13
all foot332-6 case K y/12 2 162,0,-74,21,13 162,14,-74,21,13
all foot332-154 case K y/12 2 162,0,74,21,13 162,14,74,21,13
50/100 slit5 cover K y/12 0 -122.5,267,-99.75,2.5,0.75 -122.5,331,-99.75,2.5,0.75
50/100 slit35 cover K y/12 0 -92.5,267,-99.75,2.5,0.75 -92.5,331,-99.75,2.5,0.75
50/100 slit65 cover K y/12 0 -62.5,267,-99.75,2.5,0.75 -62.5,331,-99.75,2.5,0.75
50/100 slit95 cover K y/12 0 -32.5,267,-99.75,2.5,0.75 -32.5,331,-99.75,2.5,0.75
50/100 slit125 cover K y/12 0 -2.5,267,-99.75,2.5,0.75 -2.5,331,-99.75,2.5,0.75
"""
def draw(a,s):
    plates(Kit("tower-server",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("tower-server",None,m),s,M,PLATES)
