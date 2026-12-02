"""🖋️ A shallow wall plate groups the LCD, relay lamp and turning set-point dial."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['abs-plastic', 'lcd-glass', 'led-lens', 'circuit-board']
NOTES=text(*["A shallow wall plate groups the LCD, relay lamp and turning set-point dial.","Eine flache Wandplatte fasst LCD, Relaisleuchte und drehbaren Sollwertknopf."])
DECISIONS=bilingual_decisions([["Index line and indicator lamp.","Zeigerstrich und Kontrolllampe."],["Separate screen and round dial.","Getrennte Anzeige und Drehknopf."],["Shallow face with a projecting control.","Flache Front mit vorspringendem Knopf."],["Square face and circular dial.","Quadratische Front und runder Knopf."]],["A shallow wall plate groups the LCD, relay lamp and turning set-point dial.","Eine flache Wandplatte fasst LCD, Relaisleuchte und drehbaren Sollwertknopf."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all mount housing L y/8 0 0,-44,-10.75,44,2.75 0,44,-10.75,44,2.75
all plate housing W y/7 0 0,-45,-0.5,45,8.5 0,45,-0.5,45,8.5
all lcd housing D y/12 1 0,9,8.75,27,0.75 0,29,8.75,27,0.75
all dial dial W z/2 0 0,-14,8,17,17 0,-14,13.5,16,16
all index dial K y/2 0 1,-12,13,1.3,1.3 7,-3,13,1.3,1.3
all call housing K z/2 2 32,21,8,2.7,2.7 32,21,10,2.7,2.7
50 digit1 housing W y/2 1 -14,15,10,1,1 -14,23,10,1,1
50 digit12 housing W y/2 1 -3,15,10,1,1 -3,23,10,1,1
50 digit24 housing W y/2 1 9,15,10,1,1 9,23,10,1,1
"""
def draw(a,s):
    plates(Kit("room-thermostat",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("room-thermostat",None,m),s,M,PLATES)
