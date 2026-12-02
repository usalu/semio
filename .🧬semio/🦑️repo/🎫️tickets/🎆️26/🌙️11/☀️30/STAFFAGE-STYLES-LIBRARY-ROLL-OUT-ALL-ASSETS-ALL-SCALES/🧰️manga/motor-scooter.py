"""🖋️ A step-through footwell separates the rounded rear shell from the leg shield."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['paint', 'rubber', 'alloy', 'seat-vinyl', 'cast-iron', 'exhaust-steel', 'engine-metal', 'glass']
NOTES=text(*["A step-through footwell separates the rounded rear shell from the leg shield.","Ein tiefer Durchstieg trennt das gerundete Heck vom Beinschild."])
DECISIONS=bilingual_decisions([["Seat seam, silencer and wheel centres.","Sitznaht, Schalldämpfer und Radnaben."],["Separate dark saddle and bright leg shield.","Dunkler Sattel und helles Beinschild."],["Fork and rear swing remain distinct.","Gabel und Schwinge bleiben einzeln lesbar."],["Mirror stalks rise above the step-through shell.","Spiegelarme ragen über der Durchstiegskarosse auf."]],["A step-through footwell separates the rounded rear shell from the leg shield.","Ein tiefer Durchstieg trennt das gerundete Heck vom Beinschild."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all rear-shell frame W x/3 0 -967,532,0,42,110 -813,537,0,148,218 -395,541,0,159,236 -149,500,0,150,185 -90,319,0,56,153
all seat seat K x/3 3 -843,708,0,23,156 -707,742,0,43,199 -288,739,0,43,183 -114,713,0,29,116
all footboard frame D x/8 0 -244,313,0,32,175 143,294,0,36,185 335,419,0,44,154
all shield frame W y/3 0 255,320,0,82,135 370,558,0,89,236 437,775,0,76,239 407,894,0,53,162
all fork steer L y/2 2 670,228,0,39,39 405,841,0,39,39
all swingarm swing D x/2 6 -673,229,0,66,66 -269,206,0,66,66
all headlamp steer W x/3 7 285,958,0,72,177 414,965,0,79,158 480,957,0,64,114
all bar-r steer K z/2 1 244,975,-327,24,24 304,970,-156,24,24
all stalk-r steer K z/2 2 351,1111,-322,11,11 308,983,-192,11,11
all mirror-r steer W x/3 7 333,1116,-319,34,51 362,1116,-319,34,51
all prop-r stand K y/2 2 -202,5,-159,13,13 -140,190,-120,13,13
all bar-l steer K z/2 1 304,970,156,24,24 244,975,327,24,24
all stalk-l steer K z/2 2 308,983,192,11,11 351,1111,322,11,11
all mirror-l steer W x/3 7 333,1116,319,34,51 362,1116,319,34,51
all prop-l stand K y/2 2 -202,5,159,13,13 -140,190,120,13,13
all tire-front wheel-f K z/2 1 670,230,-66,230,230 670,230,66,230,230
all rim-front wheel-f W z/2 2 670,230,-70,127,127 670,230,70,127,127
50/100 drum-front wheel-f L z/2 4 670,230,-76,70,70 670,230,76,70,70
all tire-rear wheel-r K z/2 1 -670,230,-66,230,230 -670,230,66,230,230
all rim-rear wheel-r W z/2 2 -670,230,-70,127,127 -670,230,70,127,127
50/100 drum-rear wheel-r L z/2 4 -670,230,-76,70,70 -670,230,76,70,70
all front-mudguard steer W x/3 0 429,339,0,13,48 580,458,0,23,82 726,466,0,22,82 914,344,0,12,52
all silencer swing L x/3 5 -901,271,-170,45,38 -388,242,-170,54,38 -267,218,-169,27,24
50 saddle-piping seat W x/2 3 -731,729,196,5,5 -361,725,186,5,5
"""
def draw(a,s):
    plates(Kit("motor-scooter",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("motor-scooter",None,m),s,M,PLATES)
