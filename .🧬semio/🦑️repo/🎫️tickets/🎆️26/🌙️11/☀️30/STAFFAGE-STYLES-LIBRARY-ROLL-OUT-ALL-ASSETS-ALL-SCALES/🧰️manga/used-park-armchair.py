"""🖋️ Bent steel side frames support a raked perforated seat and back."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['painted-steel', 'perforated-sheet', 'rusted-steel', 'bare-steel', 'sticker-paper']
NOTES=text(*["Bent steel side frames support a raked perforated seat and back.","Gebogene Stahlrahmen tragen eine geneigte Sitzschale und gelochte Lehne."])
DECISIONS=bilingual_decisions([["Perforations, exposed steel grips and rusty feet.","Lochung, blanke Griffe und rostige Füße."],["Sparse perforations describe the metal shell.","Einzelne Löcher kennzeichnen die Blechschale."],["Curved tubes and two pale panels.","Gebogene Rohre und zwei helle Flächen."],["Open steel frame and angled back.","Offenes Stahlgestell und schräge Lehne."]],["Bent steel side frames support a raked perforated seat and back.","Gebogene Stahlrahmen tragen eine geneigte Sitzschale und gelochte Lehne."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all rear-0 leg-rear W y/2 0 30,0,-290,12,15 47,385,-276.95,13,13 60,597,-275.5,13,13
all front-0 leg-front W y/2 0 600,0,-290,15,14 562,388,-278.4,13,13 540,593,-275.5,13,13
all arm-0 armrest W x/2 0 60,599,-275.5,13,13 86,608,-275.5,12,12 514,610,-275.5,12,12 540,597,-275.5,13,13
all carrier-0 seat K x/4 0 105,363,-232,8,7 564,393,-232,8,7
50/100 worn-0 armrest K y/12 3 486.5,616,-275.5,30.5,6 486.5,622,-275.5,30.5,6
all rear-1 leg-rear W y/2 0 30,0,290,12,15 47,385,276.95,13,13 60,597,275.5,13,13
all front-1 leg-front W y/2 0 600,0,290,15,14 562,388,278.4,13,13 540,593,275.5,13,13
all arm-1 armrest W x/2 0 60,599,275.5,13,13 86,608,275.5,12,12 514,610,275.5,12,12 540,597,275.5,13,13
all carrier-1 seat K x/4 0 105,363,232,8,7 564,393,232,8,7
50/100 worn-1 armrest K y/12 3 486.5,616,275.5,30.5,6 486.5,622,275.5,30.5,6
all seat seat W x/10 1 105,370,0,6,226 165,373,0,6,245 470,393,0,6,245 559,401,0,8,229
all back back W y/7 1 96,421,0,6,228 83,489,0,8,243 16,765,0,8,245 3,800,0,9,231
50/100/200 pierce-00 back K x/2 1 80.772,508,-144,6,7 84.772,508,-144,6,7
50 pierce-10 back K x/2 1 61.496,587,-144,6,7 65.496,587,-144,6,7
50 pierce-20 back K x/2 1 42.22,666,-144,6,7 46.22,666,-144,6,7
50/100/200 pierce-30 back K x/2 1 23.676,742,-144,6,7 27.676,742,-144,6,7
50 pierce-01 back K x/2 1 80.772,508,-72,6,7 84.772,508,-72,6,7
50 pierce-11 back K x/2 1 61.496,587,-72,6,7 65.496,587,-72,6,7
50/100/200 pierce-21 back K x/2 1 42.22,666,-72,6,7 46.22,666,-72,6,7
50 pierce-31 back K x/2 1 23.676,742,-72,6,7 27.676,742,-72,6,7
50 pierce-02 back K x/2 1 80.772,508,0,6,7 84.772,508,0,6,7
50/100/200 pierce-12 back K x/2 1 61.496,587,0,6,7 65.496,587,0,6,7
50 pierce-22 back K x/2 1 42.22,666,0,6,7 46.22,666,0,6,7
50 pierce-32 back K x/2 1 23.676,742,0,6,7 27.676,742,0,6,7
50/100/200 pierce-03 back K x/2 1 80.772,508,72,6,7 84.772,508,72,6,7
50 pierce-13 back K x/2 1 61.496,587,72,6,7 65.496,587,72,6,7
50 pierce-23 back K x/2 1 42.22,666,72,6,7 46.22,666,72,6,7
50/100/200 pierce-33 back K x/2 1 23.676,742,72,6,7 27.676,742,72,6,7
50 pierce-04 back K x/2 1 80.772,508,144,6,7 84.772,508,144,6,7
50 pierce-14 back K x/2 1 61.496,587,144,6,7 65.496,587,144,6,7
50/100/200 pierce-24 back K x/2 1 42.22,666,144,6,7 46.22,666,144,6,7
50 pierce-34 back K x/2 1 23.676,742,144,6,7 27.676,742,144,6,7
all blade-left back K y/5 0 110,362,202,9,7 96,429,202,9,7 38,690,202,8,7
all blade-right back K y/5 0 110,362,-202,9,7 96,429,-202,9,7 38,690,-202,8,7
"""
def draw(a,s):
    plates(Kit("used-park-armchair",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-park-armchair",None,m),s,M,PLATES)
