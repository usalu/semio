"""🖋️ Two bread slices rise from separate slots in a rounded chrome shell."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['chrome-steel', 'mica-steel', 'bread-crust', 'pp-black', 'rubber-foot']
NOTES=text(*["Two bread slices rise from separate slots in a rounded chrome shell.","Zwei Brotscheiben ragen aus getrennten Schlitzen im gerundeten Chromgehäuse."])
DECISIONS=bilingual_decisions([["Crust, slot rims and pop-up lever.","Kruste, Schlitzränder und Auswurfhebel."],["Separate bread and carriage.","Getrenntes Brot und Schlitten."],["Pair of open slots.","Zwei freie Schlitze."],["Bread tops above a rounded box.","Brotkanten über gerundetem Gehäuse."]],["Two bread slices rise from separate slots in a rounded chrome shell.","Zwei Brotscheiben ragen aus getrennten Schlitzen im gerundeten Chromgehäuse."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot base K y/5 4 0,0,0,114,65 0,13,0,129,75
all wall base W y/5 0 -3,13,0,133,78 -3,45,0,137,85 -4,135,0,135,82 -7,166,0,125,69
all slot5 base K y/6 1 -3,163.5,-35,108,15 -3,168,-35,108,15
all bread5 slices L y/4 2 -7,93,-35,96,10 -7,185,-35,96,10 -7,200,-35,85,9
all slot75 base K y/6 1 -3,163.5,35,108,15 -3,168,35,108,15
all bread75 slices L y/4 2 -7,93,35,96,10 -7,185,35,96,10 -7,200,35,85,9
all lever lever K y/12 3 138,129,0,12,27 138,143,0,12,27
all wheel dial K x/2 3 123,56,0,21,21 141,56,0,19,19
50/100 marker dial W y/2 3 141,56,0,2,2 141,69,5,2,2
50 shine base L y/2 0 -83,49,82,2,2 -49,106,82,2,2
"""
def draw(a,s):
    plates(Kit("toaster",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("toaster",None,m),s,M,PLATES)
