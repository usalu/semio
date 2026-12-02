"""🖋️ Two mullions flank the glass and opaque spandrel behind distinctly capped transoms."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['aluminium', 'glass', 'spandrel-glass', 'wool', 'steel', 'epdm', 'polyamide', 'edge-seal', 'argon-cavity']
NOTES=text(*["Two mullions flank the glass and opaque spandrel behind distinctly capped transoms.","Zwei Pfosten fassen Glas und opakes Brüstungsfeld hinter abgedeckten Riegeln."])
DECISIONS=bilingual_decisions([["Pressure caps, isolators and glazing gaskets.","Deckleisten, Isolatoren und Glasdichtungen."],["Separate vision glass and spandrel pan.","Getrennte Sichtscheibe und Brüstungsschale."],["Dark spandrel below a light glass field.","Dunkle Brüstung unter heller Glasfläche."],["Tall framed bay with transom.","Hohes Rahmenfeld mit Riegel."]],["Two mullions flank the glass and opaque spandrel behind distinctly capped transoms.","Zwei Pfosten fassen Glas und opakes Brüstungsfeld hinter abgedeckten Riegeln."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all mullion25 frame W y/12 0 25,0,-25,25,75 25,3300,-25,25,75
all isolator25 frame K y/12 6 25,0,65,13,17 25,3300,65,13,17
all cover25 frame L y/12 0 25,0,89.5,24,10.5 25,3300,89.5,24,10.5
all mullion1375 frame W y/12 0 1375,0,-25,25,75 1375,3300,-25,25,75
all isolator1375 frame K y/12 6 1375,0,65,13,17 1375,3300,65,13,17
all cover1375 frame L y/12 0 1375,0,89.5,24,10.5 1375,3300,89.5,24,10.5
all transom25 frame W y/12 0 700,0,-3.5,651,54.5 700,50,-3.5,651,54.5
all pressure25 frame K y/12 5 700,10,70.5,654,17.5 700,40,70.5,654,17.5
all cap25 frame L y/12 0 700,3,91.5,652,6.5 700,47,91.5,652,6.5
all transom875 frame W y/12 0 700,850,-3.5,651,54.5 700,900,-3.5,651,54.5
all pressure875 frame K y/12 5 700,860,70.5,654,17.5 700,890,70.5,654,17.5
all cap875 frame L y/12 0 700,853,91.5,652,6.5 700,897,91.5,652,6.5
all transom3275 frame W y/12 0 700,3250,-3.5,651,54.5 700,3300,-3.5,651,54.5
all pressure3275 frame K y/12 5 700,3260,70.5,654,17.5 700,3290,70.5,654,17.5
all cap3275 frame L y/12 0 700,3253,91.5,652,6.5 700,3297,91.5,652,6.5
all insulated-glass igu L y/12 1 700,893,61,657,13 700,3258,61,657,13
all spandrel-glass spandrel D y/12 2 700,44,67.5,655,8.5 700,856,67.5,655,8.5
all pan spandrel W y/12 4 700,49,-69,652,4 700,851,-69,652,4
all wool spandrel L y/12 3 700,50,-6.5,651,57.5 700,850,-6.5,651,57.5
50/100 reflection215 igu W y/2 1 215,1890,75,7,7 550,2490,75,7,7
50/100 reflection750 igu W y/2 1 750,1890,75,7,7 1085,2490,75,7,7
50 spigot28 frame K y/12 4 28,100,-88.5,10,10.5 28,222,-88.5,10,10.5
50 spigot1372 frame K y/12 4 1372,100,-88.5,10,10.5 1372,222,-88.5,10,10.5
"""
def draw(a,s):
    plates(Kit("curtain-wall-bay",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("curtain-wall-bay",None,m),s,M,PLATES)
