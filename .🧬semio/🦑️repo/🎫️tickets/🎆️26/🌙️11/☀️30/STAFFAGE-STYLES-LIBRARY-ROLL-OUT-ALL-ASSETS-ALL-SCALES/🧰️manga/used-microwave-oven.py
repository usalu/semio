"""🖋️ A scratched side-hinged window covers the turntable beside two mismatched control dials."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['painted-steel', 'galv-steel', 'cavity-paint', 'abs-aged', 'abs-black', 'door-glass', 'borosilicate', 'pp-plastic', 'pvc-cord', 'corrugated-board', 'electrical-iron']
NOTES=text(*["A scratched side-hinged window covers the turntable beside two mismatched control dials.","Eine angeschlagene Seitentür verschließt den Drehteller neben zwei ungleichen Drehknöpfen."])
DECISIONS=bilingual_decisions([["Turntable, release button, dials and vents.","Drehteller, Öffner, Drehknöpfe und Lüftung."],["Cavity remains open behind hinged door.","Offener Garraum hinter der Klapptür."],["Dark window and side dial pair.","Dunkles Fenster und zwei seitliche Knöpfe."],["Low oven over a flattened carton.","Flaches Gerät auf Karton."]],["A scratched side-hinged window covers the turntable beside two mismatched control dials.","Eine angeschlagene Seitentür verschließt den Drehteller neben zwei ungleichen Drehknöpfen."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all carton pad L y/12 9 220,0,7.5,240,197.5 220,8,7.5,240,197.5
all floor base D y/12 1 220,13,17,220,163 220,35,17,220,163
all left side-l W y/12 0 6.5,19,14.5,6.5,164.5 6.5,262,14.5,6.5,164.5
all right side-r W y/12 0 434.5,19,14.5,5.5,164.5 434.5,262,14.5,5.5,164.5
all roof top W y/12 0 220,253,13.5,220,165.5 220,266,13.5,220,165.5
all back cavity L y/12 2 219.5,35,173,205.5,6 219.5,253,173,205.5,6
all fascia panel W y/12 3 383.5,20,-152,55.5,13 383.5,251,-152,55.5,13
all leaf door W y/12 3 163,23,-152,163,14 163,250,-152,163,14
all window door D y/6 5 162.5,59,-165.5,138.5,2.5 162.5,222,-165.5,138.5,2.5
all knob-power knob-power K z/2 4 381,203,-174,23,23 381,203,-162,23,23
all knob-timer knob-timer W z/2 4 381,128,-174,23,23 381,128,-162,23,23
all release panel L y/12 3 381.5,47,-167,32.5,6 381.5,75,-167,32.5,6
all turntable turntable W y/2 6 168,38,12,122.5,122.5 168,46,12,121,121
all bundle cord K y/12 8 133.5,30,185,50.5,10 133.5,61,185,50.5,10
50/100 slot49 top K y/12 0 51.5,265,109.5,2.5,28.5 51.5,266.4,109.5,2.5,28.5
50/100 slot67 top K y/12 0 69.5,265,109.5,2.5,28.5 69.5,266.4,109.5,2.5,28.5
50/100 slot85 top K y/12 0 87.5,265,109.5,2.5,28.5 87.5,266.4,109.5,2.5,28.5
50/100 slot103 top K y/12 0 105.5,265,109.5,2.5,28.5 105.5,266.4,109.5,2.5,28.5
50/100 slot121 top K y/12 0 123.5,265,109.5,2.5,28.5 123.5,266.4,109.5,2.5,28.5
50 scratch door W x/2 5 77,105,-168,1.7,1.7 144,139,-168,1.7,1.7
"""
def draw(a,s):
    plates(Kit("used-microwave-oven",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-microwave-oven",None,m),s,M,PLATES)
