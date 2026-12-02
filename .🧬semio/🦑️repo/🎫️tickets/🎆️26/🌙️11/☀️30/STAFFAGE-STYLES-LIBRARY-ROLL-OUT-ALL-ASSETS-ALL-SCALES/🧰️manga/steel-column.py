"""🖋️ A white flange lip borders a dark recessed H-section."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['steel']
NOTES=text(*["A white flange lip borders a dark recessed H-section.","Helle Flanschkanten fassen den dunklen Steg ein."])
DECISIONS=bilingual_decisions([["Plate anchors and gusset fins.","Plattenanker und Stegbleche."],["Bolted base and capped flanges.","Verschraubter Fuß und Kopfplatte."],["Recessed web and flange pair.","Zurückliegender Steg und Flanschpaar."],["Continuous column and bearing plates.","Durchlaufende Stütze und Lagerplatten."]],["A white flange lip borders a dark recessed H-section.","Helle Flanschkanten fassen den dunklen Steg ein."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all base column L y/12 0 0,0,0,150,130 0,23,0,150,130
all cap column W y/12 0 0,2982,0,122,114 0,3000,0,122,114
all web column D y/12 0 0,23,0,92,6 0,2982,0,92,6
all flange-0 column W y/12 0 -93,23,0,7,100 -93,2982,0,7,100
100 nut-00 column K y/3 0 -123,23,-101,10,10 -123,45,-101,10,10
50 rib-00 column L y/8 0 -125,24,-57,8,8 -89,130,-57,8,8
100 nut-02 column K y/3 0 -123,23,101,10,10 -123,45,101,10,10
50 rib-02 column L y/8 0 -125,24,57,8,8 -89,130,57,8,8
all flange-2 column W y/12 0 93,23,0,7,100 93,2982,0,7,100
100 nut-20 column K y/3 0 123,23,-101,10,10 123,45,-101,10,10
50 rib-20 column L y/8 0 125,24,-57,8,8 89,130,-57,8,8
100 nut-22 column K y/3 0 123,23,101,10,10 123,45,101,10,10
50 rib-22 column L y/8 0 125,24,57,8,8 89,130,57,8,8
"""
def draw(a,s):
    plates(Kit("steel-column",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("steel-column",None,m),s,M,PLATES)
