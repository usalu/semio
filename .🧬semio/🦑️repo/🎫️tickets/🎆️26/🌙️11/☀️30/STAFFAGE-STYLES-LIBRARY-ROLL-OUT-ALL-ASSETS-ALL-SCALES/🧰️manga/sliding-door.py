"""🖋️ A framed glass leaf hangs from two trolleys inside the long slotted head track."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['steel', 'glass', 'frame-cavity', 'seal']
NOTES=text(*["A framed glass leaf hangs from two trolleys inside the long slotted head track.","Ein gerahmter Glasflügel hängt an zwei Wagen in der langen, geschlitzten Laufschiene."])
DECISIONS=bilingual_decisions([["Trolley wheels, hanger rods and floor guide.","Laufrollen, Hängestäbe und Bodenführung."],["Window frame rides below the track.","Glasrahmen läuft unter der Schiene."],["A single glass leaf spans the clear opening.","Ein einzelner Glasflügel überspannt die Öffnung."],["Long guide over a moving leaf.","Lange Führung über beweglichem Flügel."]],["A framed glass leaf hangs from two trolleys inside the long slotted head track.","Ein gerahmter Glasflügel hängt an zwei Wagen in der langen, geschlitzten Laufschiene."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all jamb0 track W y/12 0 0,0,0,50,50 0,2100,0,50,50
all jamb3000 track W y/12 0 3000,0,0,50,50 3000,2100,0,50,50
all header track L y/12 0 1500,2090,0,1550,50 1500,2150,0,1550,50
all edge1020 leaf W y/12 0 1020,29,0,20,22 1020,2019,0,20,22
all edge1980 leaf W y/12 0 1980,29,0,20,22 1980,2019,0,20,22
all cross27 leaf W y/12 0 1500,27,0,500,22 1500,69,0,500,22
all cross1977 leaf W y/12 0 1500,1977,0,500,22 1500,2019,0,500,22
all pane leaf L y/12 1 1500,67,0,461,5 1500,1980,0,461,5
all hanger1115 leaf K y/2 0 1115,2017,0,9,9 1115,2103,0,9,9
50/100 trolley1115 leaf D z/2 0 1115,2106,-18,23,23 1115,2106,18,23,23
all hanger1885 leaf K y/2 0 1885,2017,0,9,9 1885,2103,0,9,9
50/100 trolley1885 leaf D z/2 0 1885,2106,-18,23,23 1885,2106,18,23,23
all guide track K y/12 0 1931,0,-0.5,24,29.5 1931,38,-0.5,24,29.5
all pull leaf K y/2 0 1919,814,27,10,10 1919,1140,27,10,10
50/100 glint leaf W y/2 1 1147,928,7,5,5 1395,1386,7,5,5
"""
def draw(a,s):
    plates(Kit("sliding-door",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("sliding-door",None,m),s,M,PLATES)
