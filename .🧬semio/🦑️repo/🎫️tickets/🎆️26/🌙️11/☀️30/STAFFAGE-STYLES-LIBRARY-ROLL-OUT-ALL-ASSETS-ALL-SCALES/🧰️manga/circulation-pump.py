"""🖋️ A cast volute joins two copper tails below a terminal box and a windowed motor cap."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['cast-iron', 'aluminium', 'polyamide', 'window-glass', 'copper', 'brass', 'steel', 'shaft-ceramic', 'rotor-stainless', 'thrust-carbon']
NOTES=text(*["A cast volute joins two copper tails below a terminal box and a windowed motor cap.","Eine Gussschnecke verbindet zwei Kupferenden unter Klemmkasten und Motordeckel mit Sichtglas."])
DECISIONS=bilingual_decisions([["Union flats, four bolts and indicator.","Verschraubungen, vier Bolzen und Anzeiger."],["Unions and sight glass.","Verschraubungen und Schauglas."],["Motor cap and junction box.","Motordeckel und Anschlusskasten."],["Round volute and pipe ends.","Runde Schnecke und Rohrenden."]],["A cast volute joins two copper tails below a terminal box and a windowed motor cap.","Eine Gussschnecke verbindet zwei Kupferenden unter Klemmkasten und Motordeckel mit Sichtglas."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all tails housing L x/2 4 -110,51,0,13,13 110,51,0,13,13
all union18 housing W x/5 5 -91,51,0,22,22 -73,51,0,22,22
all union182 housing W x/5 5 73,51,0,22,22 91,51,0,22,22
all volute housing K z/2 0 -5,51,-67,44,47 -4,51,-22,58,51 1,51,0,48,48
all motor motor W z/2 1 0,51,-3,44,44 0,51,45,46,46 0,51,59,39,39
all sight motor D z/2 3 0,51,59,22,22 0,51,66,21,21
all pointer rotor W x/2 6 -9,47,67,2,2 10,56,67,2,2
all junction terminal K y/12 2 3.5,89,-2.5,33.5,23.5 3.5,126,-2.5,33.5,23.5
50/100 bolt0-26 motor K z/5 6 -25,26,55,3,3 -25,26,61,3,3
50/100 bolt0-76 motor K z/5 6 -25,76,55,3,3 -25,76,61,3,3
50/100 bolt50-26 motor K z/5 6 25,26,55,3,3 25,26,61,3,3
50/100 bolt50-76 motor K z/5 6 25,76,55,3,3 25,76,61,3,3
"""
def draw(a,s):
    plates(Kit("circulation-pump",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("circulation-pump",None,m),s,M,PLATES)
