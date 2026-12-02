"""🖋️ A timber lining encloses a bottom-hinged sash and insulating glass."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['timber', 'glass', 'glass-unit-cavity', 'edge-zone', 'steel', 'epdm']
NOTES=text(*["A timber lining encloses a bottom-hinged sash and insulating glass.","Eine Holzzarge umschließt den Kippflügel mit Isolierglas."])
DECISIONS=bilingual_decisions([["Hinge barrels and a quadrant stay.","Bandrollen und Ausstellschere."],["Glass cavity and sash rails.","Scheibenzwischenraum und Flügelriegel."],["Lining and tilt joint.","Zarge und Kippfuge."],["A glazed volume within its lining.","Verglaster Körper in der Zarge."]],["A timber lining encloses a bottom-hinged sash and insulating glass.","Eine Holzzarge umschließt den Kippflügel mit Isolierglas."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all sill sill L y/12 0 0,0,0,150,450 0,58,0,150,450
all lintel sill W y/12 0 0,1266,0,150,450 0,1324,0,150,450
all jamb-0 sill W y/12 0 0,58,-419,150,31 0,1266,-419,150,31
all stile-0 sash L y/12 0 -51,58,-359,36,29 -51,1258,-359,36,29
100 hinge-0 sash K y/3 4 -92,54,-294,12,28 -92,78,-294,12,28
50 stay-0 sash D y/2 4 -101,1150,-378,5,5 -27,1230,-378,5,5
all jamb-2 sill W y/12 0 0,58,419,150,31 0,1266,419,150,31
all stile-2 sash L y/12 0 -51,58,359,36,29 -51,1258,359,36,29
100 hinge-2 sash K y/3 4 -92,54,294,12,28 -92,78,294,12,28
50 stay-2 sash D y/2 4 -101,1150,378,5,5 -27,1230,378,5,5
all low-rail sash W y/12 0 -51,58,0,36,386 -51,116,0,36,386
all high-rail sash W y/12 0 -51,1200,0,36,386 -51,1258,0,36,386
all pane sash W y/12 1 -46,116,0,2,330 -46,1200,0,2,330
100 inner-pane sash L y/12 1 -66,116,0,2,330 -66,1200,0,2,330
"""
def draw(a,s):
    plates(Kit("tilt-window",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("tilt-window",None,m),s,M,PLATES)
