"""🖋️ A dog pictogram marks the bag dispenser and hooded litter bin."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['concrete-weathered', 'steel-galvanised', 'steel-powder-green', 'steel-corroded', 'aluminium-sign', 'bag-film-roll', 'filled-bag']
NOTES=text(*["A dog pictogram marks the bag dispenser and hooded litter bin.","Ein Hundepiktogramm kennzeichnet Beutelspender und überdachten Abfalleimer."])
DECISIONS=bilingual_decisions([["Dog, bag pull and flap with hinges.","Hund, Beutelzunge und Klappenscharniere."],["Pictogram, roll and split hood.","Piktogramm, Rolle und geteilte Haube."],["Sign, chute and tied bag.","Schild, Klappe und verschnürter Beutel."],["Sign blade, dispenser and bin volume.","Schildtafel, Spender und Eimervolumen."]],["A dog pictogram marks the bag dispenser and hooded litter bin.","Ein Hundepiktogramm kennzeichnet Beutelspender und überdachten Abfalleimer."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foundation footing W y/9 0 0,-600,0,150,150 0,-30,0,150,150 4,20,0,141,143
all upright post W y/2 1 0,-500,0,30,30 0,1940,0,30,30
50/100 rust post K y/2 3 0,20,0,31,31 0,118,0,31,31
all sign sign W y/12 4 34.5,1670,0,3.5,150 34.5,1920,0,3.5,150
all dog-body sign K z/2 4 40,1777,-49,15,15 40,1783,39,15,15
all dog-neck sign K y/2 4 40,1780,33,11,11 40,1808,44,11,11
all dog-nose sign K z/2 4 40,1803,39,9,9 40,1803,67,9,9
all dog-tail sign K y/2 4 40,1779,-48,6,6 40,1797,-66,6,6
all dog-back-leg sign K y/2 4 40,1747,-49,6,6 40,1777,-37,6,6
all dog-front-leg sign K y/2 4 40,1747,28,6,6 40,1777,26,6,6
all dispenser dispenser W y/12 2 98.5,1050,0,63.5,120 98.5,1347,0,63.5,120
all cover dispenser-lid K y/12 2 102,1344,0,68,124 102,1358,0,68,124
50/100/200 window dispenser K y/12 2 164,1070,0,2,58 164,1122,0,2,58
all roll bag-roll L z/2 5 100,1220,-93,38,38 100,1220,93,38,38
all pull bag-tab W y/12 5 145.5,1002,0,9.5,40 145.5,1062,0,9.5,40
all can bin W y/8 1 133,399,0,91,131 147,424,0,108,151 149,796,0,113,154
all hood bin-hood K y/6 2 155,833,0,122,158.5 150,869,0,113,155 108,903,0,69,117
all mouth bin K y/12 2 258.5,741,0,3.5,112 258.5,826,0,3.5,112
all hinged-flap throw-flap L y/12 1 265.5,747,0,5.5,110 265.5,811,0,5.5,110
all sack left-bag K y/2 6 91,20,21,36,32 94,47,19,51,43 85,87,18,28,21 92,105,24,7,5 89,121,22,10,8
50/100 sticker bin L y/12 1 262,618,-59,1,35 262,662,-59,1,35
50 hinge-94 throw-flap K y/12 1 271.5,803,-94,6.5,9 271.5,817,-94,6.5,9
50 hinge94 throw-flap K y/12 1 271.5,803,94,6.5,9 271.5,817,94,6.5,9
"""
def draw(a,s):
    plates(Kit("used-dog-waste-station",a,None),s,M,PLATES)
def model(m,s):
    plates(Kit("used-dog-waste-station",None,m),s,M,PLATES)
