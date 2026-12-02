"""🖋️ A cutaway cabinet exposes wettable corrugated media above its sump."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['galvanised-steel', 'cellulose', 'pp-plastic', 'water']
NOTES=text(*["A cutaway cabinet exposes wettable corrugated media above its sump.","Ein aufgeschnittenes Gehäuse zeigt das Rieselpaket über der Wanne."])
DECISIONS=bilingual_decisions([["Folded media lines and trough lip","Faltenzüge und Rinnenrand"],["Fluted pad with header trough","Rieselpaket mit Verteilrinne"],["Pad and basin cutaway","Schnitt durch Paket und Becken"],["Housing and pad volume","Gehäuse und Paketkörper"]],["A cutaway cabinet exposes wettable corrugated media above its sump.","Ein aufgeschnittenes Gehäuse zeigt das Rieselpaket über der Wanne."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all base casing L y/12 0 0,0,0,250,200 0,18,0,250,200
all roof casing W y/12 0 0,583,0,250,200 0,600,0,250,200
all frame-0-0 casing W y/12 0 -246,18,-196,4,4 -246,583,-196,4,4
all frame-0-392 casing W y/12 0 -246,18,196,4,4 -246,583,196,4,4
all frame-492-0 casing W y/12 0 246,18,-196,4,4 246,583,-196,4,4
all frame-492-392 casing W y/12 0 246,18,196,4,4 246,583,196,4,4
all sump water L y/12 3 0,18,0,238,194 0,55,0,238,194
all pad pad L y/12 1 0,82,0,99,187 0,475,0,99,187
all flute-0 pad D x/2 1 -96,103,-189,3,3 98,134,-189,3,3
100 reverse-0 pad D x/2 1 -96,133,189,3,3 98,103,189,3,3
50 flute-1 pad D x/2 1 -96,133,-189,3,3 98,164,-189,3,3
100 reverse-1 pad D x/2 1 -96,163,189,3,3 98,133,189,3,3
all flute-2 pad D x/2 1 -96,163,-189,3,3 98,194,-189,3,3
100 reverse-2 pad D x/2 1 -96,193,189,3,3 98,163,189,3,3
50 flute-3 pad D x/2 1 -96,193,-189,3,3 98,224,-189,3,3
100 reverse-3 pad D x/2 1 -96,223,189,3,3 98,193,189,3,3
all flute-4 pad D x/2 1 -96,223,-189,3,3 98,254,-189,3,3
100 reverse-4 pad D x/2 1 -96,253,189,3,3 98,223,189,3,3
50 flute-5 pad D x/2 1 -96,253,-189,3,3 98,284,-189,3,3
100 reverse-5 pad D x/2 1 -96,283,189,3,3 98,253,189,3,3
all flute-6 pad D x/2 1 -96,283,-189,3,3 98,314,-189,3,3
100 reverse-6 pad D x/2 1 -96,313,189,3,3 98,283,189,3,3
50 flute-7 pad D x/2 1 -96,313,-189,3,3 98,344,-189,3,3
100 reverse-7 pad D x/2 1 -96,343,189,3,3 98,313,189,3,3
all flute-8 pad D x/2 1 -96,343,-189,3,3 98,374,-189,3,3
100 reverse-8 pad D x/2 1 -96,373,189,3,3 98,343,189,3,3
50 flute-9 pad D x/2 1 -96,373,-189,3,3 98,404,-189,3,3
100 reverse-9 pad D x/2 1 -96,403,189,3,3 98,373,189,3,3
all flute-10 pad D x/2 1 -96,403,-189,3,3 98,434,-189,3,3
100 reverse-10 pad D x/2 1 -96,433,189,3,3 98,403,189,3,3
50 flute-11 pad D x/2 1 -96,433,-189,3,3 98,464,-189,3,3
100 reverse-11 pad D x/2 1 -96,463,189,3,3 98,433,189,3,3
all trough trough W y/12 2 0.5,479,0,121.5,204 0.5,506,0,121.5,204
50 drip-0 drip L y/2 3 -74,451,-182,2,2 -74,476,-182,2,2
50 drip-1 drip L y/2 3 -3,451,-182,2,2 -3,476,-182,2,2
50 drip-2 drip L y/2 3 68,451,-182,2,2 68,476,-182,2,2
"""
def draw(a,s):
    plates(Kit("evaporative-humidifier",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("evaporative-humidifier",None,m),s,M,PLATES)
