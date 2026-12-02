"""🖋️ A ribbed handwheel caps the angled valve between a rising pipe and radiator union."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['brass', 'abs-plastic']
NOTES=text(*["A ribbed handwheel caps the angled valve between a rising pipe and radiator union.","Ein geripptes Handrad sitzt auf dem Eckventil zwischen Steigrohr und Heizkörperanschluss."])
DECISIONS=bilingual_decisions([["Wheel ribs, index and union flats.","Rippen, Marke und Schlüsselflächen."],["Distinct handwheel and nut.","Getrenntes Handrad und Mutter."],["Open pipe angle and wheel.","Rohrwinkel und Handrad."],["Valve body and short stem.","Ventilkörper und kurzer Schaft."]],["A ribbed handwheel caps the angled valve between a rising pipe and radiator union.","Ein geripptes Handrad sitzt auf dem Eckventil zwischen Steigrohr und Heizkörperanschluss."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all riser body L y/2 0 0,-80,0,9,9 0,-25,0,9,9
all valve body W y/3 0 0,-28,0,16,15 0,6,0,17,17 0,15,0,13,13
all tail body L x/2 0 8,0,0,9,9 58,0,0,9,9
all union body W x/5 0 21,0,0,16,16 36,0,0,16,16
all neck head K z/2 0 0,0,-36,16,16 0,0,-9,16,16
all wheel knob W z/2 1 0,0,-93,22,22 0,0,-83,26.5,26.5 0,0,-41,25,25 0,0,-33,17,17
50/100 flute0 knob K z/2 1 25.1,0,-80,1,1 24.6,0,-51,1,1
50/100 flute1 knob K z/2 1 20.306,14.753,-80,1,1 19.902,14.46,-51,1,1
50/100 flute2 knob K z/2 1 7.756,23.872,-80,1,1 7.602,23.396,-51,1,1
50/100 flute3 knob K z/2 1 -7.756,23.872,-80,1,1 -7.602,23.396,-51,1,1
50/100 flute4 knob K z/2 1 -20.306,14.753,-80,1,1 -19.902,14.46,-51,1,1
50/100 flute5 knob K z/2 1 -25.1,0,-80,1,1 -24.6,0,-51,1,1
50/100 flute6 knob K z/2 1 -20.306,-14.753,-80,1,1 -19.902,-14.46,-51,1,1
50/100 flute7 knob K z/2 1 -7.756,-23.872,-80,1,1 -7.602,-23.396,-51,1,1
50/100 flute8 knob K z/2 1 7.756,-23.872,-80,1,1 7.602,-23.396,-51,1,1
50/100 flute9 knob K z/2 1 20.306,-14.753,-80,1,1 19.902,-14.46,-51,1,1
all index knob K y/2 1 0,14,-93,1.2,1.2 0,20,-93,1.2,1.2
"""
def draw(a,s):
    plates(Kit("thermostatic-radiator-valve",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("thermostatic-radiator-valve",None,m),s,M,PLATES)
