"""🖋️ A rounded fascia curls over a narrow swing flap below a row of top intake slots."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['abs-white', 'abs-grey', 'display', 'aluminium-fin', 'san-gf', 'galvanised-steel']
NOTES=text(*["A rounded fascia curls over a narrow swing flap below a row of top intake slots.","Eine gerundete Blende wölbt sich über die Schwenkklappe unter den oberen Ansaugschlitzen."])
DECISIONS=bilingual_decisions([["Intake slats, status window and vane.","Ansaugschlitze, Anzeige und Klappe."],["The flap sits below the fascia.","Die Klappe sitzt unter der Blende."],["Dark outlet under white casing.","Dunkler Auslass unter hellem Gehäuse."],["Rounded casing and broad discharge vane.","Gerundetes Gehäuse und breite Ausblasklappe."]],["A rounded fascia curls over a narrow swing flap below a row of top intake slots.","Eine gerundete Blende wölbt sich über die Schwenkklappe unter den oberen Ansaugschlitzen."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all mount unit L y/12 5 9,23,0,9,382 9,267,0,9,382
all case unit W y/8 0 84,0,0,69,393 103,38,0,98,419 110,167,0,101,425 103,252,0,97,420 91,290,0,81,397
all outlet unit K y/12 1 164,17,0,33,368 164,42,0,33,368
all flap vane W x/8 0 109,8,0,5,367 153,10,0,5,375 202,32,0,5,368
50/100 intake38 unit K y/12 1 40.5,288,0,2.5,337 40.5,290,0,2.5,337
50/100 intake62 unit K y/12 1 64.5,288,0,2.5,337 64.5,290,0,2.5,337
50/100 intake86 unit K y/12 1 88.5,288,0,2.5,337 88.5,290,0,2.5,337
50/100 intake110 unit K y/12 1 112.5,288,0,2.5,337 112.5,290,0,2.5,337
50/100 intake134 unit K y/12 1 136.5,288,0,2.5,337 136.5,290,0,2.5,337
50/100/200 status unit D y/12 2 204.5,99,258.5,3.5,32.5 204.5,124,258.5,3.5,32.5
"""
def draw(a,s):
    plates(Kit("split-ac-indoor-unit",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("split-ac-indoor-unit",None,m),s,M,PLATES)
