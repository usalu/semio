"""🖋️ A short pouring lip opposes the open handle on a tapered steel jug."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['stainless', 'pp-plastic', 'water']
NOTES=text(*["A short pouring lip opposes the open handle on a tapered steel jug.","Ein kurzer Ausguss liegt dem offenen Griff der konischen Stahlkanne gegenüber."])
DECISIONS=bilingual_decisions([["Lid knob, rocker and grip.","Deckelknopf, Wippe und Griff."],["A clear handle opening.","Freier Griffdurchbruch."],["Lip contrasts with the handle loop.","Tülle und Bügel bilden Gegengewichte."],["Tapered jug on black base.","Konische Kanne auf schwarzem Sockel."]],["A short pouring lip opposes the open handle on a tapered steel jug.","Ein kurzer Ausguss liegt dem offenen Griff der konischen Stahlkanne gegenüber."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all power-foot base K y/2 1 0,0,0,82,85 0,16,0,88,90 0,25,0,84,86
all jug body W y/2 0 0,25,0,72,74 -1,40,0,85,87 -3,140,0,82,85 -3,200,0,68,72
50/100/200 spout body W y/3 0 -64,157,0,11,26 -75,181,0,15,28 -86,211,0,11,27
500 spout body W y/3 0 -64,157,0,11,26 -75,181,0,15,28 -96,211,0,11,27
all cover lid L y/2 1 -1,199,0,68,72 -1,209,0,65,68 -2,217,0,39,42
all tab lid K y/3 1 29,213,0,16,17 29,223,0,12,15
all grip handle K y/4 1 66,46,0,12,15 104,63,0,11,16 119,94,0,12,17 117,167,0,12,17 96,191,0,13,16 61,194,0,14,16
all rocker switch W y/12 1 123.5,88,0,9.5,13 123.5,99,0,9.5,13
50/100 shine body L y/2 0 -37,68,74,2,2 -39,166,68,2,2
all water water L y/2 2 0,41,0,60,64 0,105,0,72,76
"""
def draw(a,s):
    plates(Kit("electric-kettle",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("electric-kettle",None,m),s,M,PLATES)
