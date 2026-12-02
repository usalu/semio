"""🖋️ A bent galvanised hoop sweeps over a welded cross rail."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['galv-steel']
NOTES=text(*["A bent galvanised hoop sweeps over a welded cross rail.","Ein gebogener verzinkter Bügel spannt sich über einen eingeschweißten Querriegel."])
DECISIONS=bilingual_decisions([["Weld collars and a narrow steel glint.","Schweißringe und schmaler Stahlreflex."],["Swept bends above the crossbar.","Geschwungene Bögen über dem Querriegel."],["One glint defines the galvanized tube.","Ein Reflex kennzeichnet das verzinkte Rohr."],["A single broad hoop and rail.","Ein breiter Bügel mit Querriegel."]],["A bent galvanised hoop sweeps over a welded cross rail.","Ein gebogener verzinkter Bügel spannt sich über einen eingeschweißten Querriegel."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50/100/200 leg-left leg-left W y/2 0 -351,0,0,24,24.15 -351,598,0,24,24.15
500 leg-left leg-left W y/2 0 -351,0,0,24,31.5 -351,598,0,24,31.5
50/100/200 bend-left bend-left W y/2 0 -351,595,0,24,24.15 -342,651,0,25,24.15 -308,719,0,28,24.15 -252,759,0,33,24.15 -188,776,0,23,24.15
500 bend-left bend-left W y/2 0 -351,595,0,24,31.5 -342,651,0,25,31.5 -308,719,0,28,31.5 -252,759,0,33,31.5 -188,776,0,23,31.5
50/100 weld-left crossbar K x/2 0 -332,400,0,19,19 -325,400,0,20,20
50/100/200 leg-right leg-right W y/2 0 351,0,0,24,24.15 351,598,0,24,24.15
500 leg-right leg-right W y/2 0 351,0,0,24,31.5 351,598,0,24,31.5
50/100/200 bend-right bend-right W y/2 0 351,595,0,24,24.15 342,651,0,25,24.15 308,719,0,28,24.15 252,759,0,33,24.15 188,776,0,23,24.15
500 bend-right bend-right W y/2 0 351,595,0,24,31.5 342,651,0,25,31.5 308,719,0,28,31.5 252,759,0,33,31.5 188,776,0,23,31.5
50/100 weld-right crossbar K x/2 0 332,400,0,19,19 325,400,0,20,20
50/100/200 crown top-rail W x/2 0 -195,776,0,24,24.15 195,776,0,24,24.15
500 crown top-rail W x/2 0 -195,776,0,24,31.5 195,776,0,24,31.5
all rail crossbar K x/2 0 -350,400,0,17,17 350,400,0,17,17
50/100/200 light leg-left W y/2 0 -355,75,22,3,2 -355,536,22,2,2
50 heel leg-right K y/2 0 351,1,0,24,24 351,15,0,24,24
"""
def draw(a,s):
    plates(Kit("bicycle-stand",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("bicycle-stand",None,m),s,M,PLATES)
