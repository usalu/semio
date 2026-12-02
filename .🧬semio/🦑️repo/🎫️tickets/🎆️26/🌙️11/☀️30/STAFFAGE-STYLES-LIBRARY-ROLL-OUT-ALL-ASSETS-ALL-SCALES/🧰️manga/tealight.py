"""🖋️ A tapered flame rises from a dark wick above the shallow aluminium wax cup."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['aluminium-cup', 'paraffin', 'wick-cotton', 'flame']
NOTES=text(*["A tapered flame rises from a dark wick above the shallow aluminium wax cup.","Eine schmale Flamme steigt aus einem dunklen Docht über der flachen Aluminiumschale."])
DECISIONS=bilingual_decisions([["Rolled lip, wick and two flame lobes.","Rollrand, Docht und zwei Flammenformen."],["Two-part flame and wax pool.","Zweiteilige Flamme und Wachsspiegel."],["A single wick sits below the flame.","Ein einzelner Docht unter der Flamme."],["Digital cup, wax and articulated flame.","Digitales Schälchen, Wachs und gegliederte Flamme."]],["A tapered flame rises from a dark wick above the shallow aluminium wax cup.","Eine schmale Flamme steigt aus einem dunklen Docht über der flachen Aluminiumschale."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all cup cup W y/2 0 0,0,0,17.6,17.6 0,1.8,0,18.3,18.3 0,15.7,0,19,19 0,16,0,18.9,18.9
all wax wax W y/2 1 0,15.6,0,17.9,17.9 0,16.1,0,18.2,18.2
all wick wick K y/2 2 0,15.1,0,0.85,0.85 0.2,19.1,0,0.7,0.7
all flame-base flame-body W y/2 3 0,18.5,0,0.6,0.7 -0.45,22.7,0,3.8,3.2 -0.2,26.8,0,3.5,2.4 0.65,32,0,2.1,1.8
all tip flame-tip W y/2 3 0.45,28.2,0,2.9,2.2 1.35,34.3,0,1.7,1.1 2.35,40.5,0,0.22,0.21
50/100 lip cup K y/2 0 0,14.4,0,18.92,18.92 0,14.9,0,18.94,18.94
50 heart flame-body K y/2 3 0,19.6,2,0.75,0.7 0,23.2,2,0.8,0.6 0.5,25,2,0.22,0.2
"""
def draw(a,s):
    plates(Kit("tealight",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("tealight",None,m),s,M,PLATES)
