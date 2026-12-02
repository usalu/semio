"""🖋️ Twin union nuts top a seamed bellows case with a projecting counter head."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['sheet-steel', 'abs-plastic', 'steel-pipe', 'polyester-gf']
NOTES=text(*["Twin union nuts top a seamed bellows case with a projecting counter head.","Zwei Überwurfmuttern sitzen auf dem gefalzten Balggehäuse mit vorstehendem Zählkopf."])
DECISIONS=bilingual_decisions([["Eight counter drums and moving index.","Acht Zählrollen und beweglicher Zeiger."],["Counter, seam and unions.","Zähler, Falz und Verschraubungen."],["Twin pipe stubs stand apart.","Zwei Rohrstutzen stehen getrennt."],["Domed meter and index box.","Gewölbter Zähler mit Anzeigekasten."]],["Twin union nuts top a seamed bellows case with a projecting counter head.","Zwei Überwurfmuttern sitzen auf dem gefalzten Balggehäuse mit vorstehendem Zählkopf."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all shell body W y/5 0 0,-100,0,66,44 0,-78,0,88,60 0,62,0,92,65 0,91,0,76,51
all fold body K y/5 0 0,-16,0.5,96.5,66.5 0,-11,0.5,96.5,66.5
all pipe5 body L y/2 2 -55,75,0,14,14 -55,145,0,14,14
all union5 body W y/5 2 -55,108,0,23,23 -55,129,0,22,22
all pipe115 body L y/2 2 55,75,0,14,14 55,145,0,14,14
all union115 body W y/5 2 55,108,0,23,23 55,129,0,22,22
all index body W y/7 1 0,9,-65.5,59,23.5 0,65,-65.5,59,23.5
all count body K y/12 1 0,39,-88.5,46,1.5 0,55,-88.5,46,1.5
50/100 digit5 body W y/12 1 -33.5,43,-89.55,1.5,0.55 -33.5,51,-89.55,1.5,0.55
50/100 digit15 body W y/12 1 -23.5,43,-89.55,1.5,0.55 -23.5,51,-89.55,1.5,0.55
50/100 digit25 body W y/12 1 -13.5,43,-89.55,1.5,0.55 -13.5,51,-89.55,1.5,0.55
50/100 digit35 body W y/12 1 -3.5,43,-89.55,1.5,0.55 -3.5,51,-89.55,1.5,0.55
50/100 digit45 body W y/12 1 6.5,43,-89.55,1.5,0.55 6.5,51,-89.55,1.5,0.55
50/100 digit55 body W y/12 1 16.5,43,-89.55,1.5,0.55 16.5,51,-89.55,1.5,0.55
50/100 digit65 body W y/12 1 26.5,43,-89.55,1.5,0.55 26.5,51,-89.55,1.5,0.55
50/100 digit75 body W y/12 1 36.5,43,-89.55,1.5,0.55 36.5,51,-89.55,1.5,0.55
all pointer pointer K x/2 3 -5,24,-90,2,2 6,33,-90,2,2
"""
def draw(a,s):
    plates(Kit("gas-meter",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("gas-meter",None,m),s,M,PLATES)
