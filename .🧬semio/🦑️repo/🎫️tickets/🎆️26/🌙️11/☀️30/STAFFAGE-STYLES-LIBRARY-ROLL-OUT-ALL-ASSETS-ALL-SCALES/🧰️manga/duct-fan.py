"""🖋️ Five swept paddles turn inside a bell mouth and square wall trim."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['abs-plastic', 'motor-housing']
NOTES=text(*["Five swept paddles turn inside a bell mouth and square wall trim.","Fünf geschwungene Schaufeln drehen sich in Einlaufdüse und quadratischem Wandrahmen."])
DECISIONS=bilingual_decisions([["Spider legs show behind swept blades.","Streben sind hinter den Schaufeln sichtbar."],["The bell lip remains distinct.","Die Düsenlippe bleibt abgesetzt."],["Five blade ends read around the hub.","Fünf Schaufelenden stehen um die Nabe."],["Square mounting trim and round motor.","Eckige Montageplatte und runder Motor."]],["Five swept paddles turn inside a bell mouth and square wall trim.","Fünf geschwungene Schaufeln drehen sich in Einlaufdüse und quadratischem Wandrahmen."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all trim plate W y/7 0 0,-110,-46,110,3 0,110,-46,110,3
all bell ring W z/2 0 0,0,-44,74,74 0,0,6,83,83 0,0,13,96,96
all inlet ring D z/2 0 0,0,12,86,86 0,0,14,86,86
all blade-root0 rotor W x/4 0 14,0,25,10,10 47.308,8.121,26,10,10
all blade-sweep0 rotor W y/4 0 46.322,7.952,26,13,13 67.569,30.174,22,13,13
all blade-root1 rotor W y/4 0 4.326,13.315,25,10,10 6.896,47.502,26,10,10
all blade-sweep1 rotor W y/4 0 6.752,46.512,26,13,13 -7.818,73.586,22,13,13
all blade-root2 rotor W x/4 0 -43.046,21.237,26,10,10 -11.326,8.229,25,10,10
all blade-sweep2 rotor W x/4 0 -72.4,15.304,22,13,13 -42.149,20.795,26,13,13
all blade-root3 rotor W y/4 0 -33.5,-34.377,26,10,10 -11.326,-8.229,25,10,10
all blade-sweep3 rotor W y/4 0 -36.928,-64.127,22,13,13 -32.802,-33.661,26,13,13
all blade-root4 rotor W y/4 0 22.342,-42.483,26,10,10 4.326,-13.315,25,10,10
all blade-sweep4 rotor W x/4 0 21.877,-41.598,26,13,13 49.577,-54.937,22,13,13
all motor rotor K z/2 1 0,0,17,26,26 0,0,39,23,23 0,0,45,15,15
50/100 spider0 ring K x/2 1 18.585,13.55,16,3,3 66.258,48.31,16,3,3
50/100 spider1 ring K y/2 1 -13.55,18.585,16,3,3 -48.31,66.258,16,3,3
50/100 spider2 ring K x/2 1 -66.258,-48.31,16,3,3 -18.585,-13.55,16,3,3
50/100 spider3 ring K y/2 1 48.31,-66.258,16,3,3 13.55,-18.585,16,3,3
"""
def draw(a,s):
    plates(Kit("duct-fan",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("duct-fan",None,m),s,M,PLATES)
