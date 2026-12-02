"""🖋️ The headphone band crosses a black fringe above a loose dark sweatshirt. The phone sits between pale cuffs."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","fleece-sweatshirt","denim","canvas-sneaker","headphone-polymer","phone-glass-metal"]
NOTES=text(*["The headphone band crosses a black fringe above a loose dark sweatshirt. The phone sits between pale cuffs.","Der Kopfbügel läuft über schwarzem Pony und weitem dunklem Pulli. Das Handy liegt zwischen hellen Bündchen."])
DECISIONS=bilingual_decisions([["Cup highlight, phone glass and pouch seam.","Ohrmuschellicht, Handyglas und Taschennaht."],["One bright earcup and a separate display.","Ein heller Muschelreflex und eigenes Display."],["The headband bridges the two black earcups.","Der Bügel verbindet die beiden schwarzen Ohrmuscheln."],["A black phone, white cuffs and the bright headband.","Schwarzes Handy, helle Bündchen und heller Kopfbügel."]],["The headphone band crosses a black fringe above a loose dark sweatshirt. The phone sits between pale cuffs.","Der Kopfbügel läuft über schwarzem Pony und weitem dunklem Pulli. Das Handy liegt zwischen hellen Bündchen."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
all waist pelvis W y 3 -8,797,0,104,133 -9,900,0,114,142 -8,998,0,102,132
50 hoodie torso K y 2 -9,851,0,125,147 -14,939,0,122,145 -16,1084,0,115,139 1,1262,0,125,146 5,1369,0,111,151 2,1433,0,67,86
100 hoodie torso K y 2 -10,852,0,125,147 -16,1016,0,119,142 1,1269,0,126,147 5,1371,0,111,151 2,1433,0,68,87
200 hoodie torso K y 2 -10,852,0,126,148 -15,1078,0,117,140 4,1312,0,123,150 2,1434,0,69,87
500 hoodie torso K y 2 -10,853,0,126,148 -14,1106,0,118,141 4,1325,0,124,150 2,1435,0,69,88
all hood torso K y 2 -93,1321,0,59,81 -88,1388,0,62,85 -57,1447,0,47,63
all neck neck W y 0 -18,1414,0,48,42 9,1542,0,45,40
all jaw head W y 0 47,1487,0,27,29 32,1538,0,63,57 20,1604,0,75,68 11,1655,0,64,59
all fringe head K y 1 -30,1530,0,46,61 -19,1598,0,64,72 -4,1656,0,74,68 -8,1691,0,26,32
all sleeves arm-* K y 2 -2,1053,147,50,45 -6,1204,147,57,51 -3,1371,147,64,56
all forearm forearm-* K y 2 -1,817,147,37,33 1,932,147,46,40 -2,1076,147,50,45
all cuff forearm-* W y 2 0,807,147,36,32 0,849,147,37,33
all hand hand-* W y 0 5,682,147,21,14 4,746,147,36,23 1,826,147,29,21
all jeans thigh-* W y 3 2,478,82,53,47 -8,679,82,67,60 -7,916,82,80,68
all calf shank-* W y 3 2,77,82,40,36 -6,311,82,53,47 1,501,82,55,49
all sneaker foot-* K x 4 -61,44,82,44,41 -2,56,82,56,45 145,31,82,31,43
all toe toe-* K x 4 136,28,82,28,41 178,30,82,30,43 205,20,82,17,28
all headband head W z/4 5 -11,1609,-84,14,9 -12,1663,-68,14,8 -13,1690,0,14,8 -12,1663,68,14,8 -11,1609,84,14,9
"""
def figure(k,s):
    plates(k,s,M,BODY)
    k.limb("phone","phone","black",[(0,0,0,.035,.004),(.146,0,0,.035,.004)],e=9,z=(.24,.39,1.52),material=M[6])
    for tag,sg in (("l",1),("r",-1)):
        profile(k,"earcup"+tag,"head","K","z",M[5],"-8,1596,67,37,47 -8,1596,87,38,47 -8,1596,95,31,39",sg,exp=2)
        stroke(k,"spikes"+tag,"head","K",M[1],"24,1651,52,15 57,1590,64,1",sg)
        if s!="500":
            stroke(k,"eye"+tag,"head","K",M[0],"93,1598,34,8 70,1608,57,2",sg)
    if s in ("50","100"):
        stroke(k,"cup-shine","head","W",M[5],"4,1621,96,7 -13,1614,96,2")
        k.limb("display","phone","white",[(.009,0,.004,.03,.001),(.137,0,.004,.03,.001)],e=9,z=(.242,.39,1.52),material=M[6])
    if s=="50":
        stroke(k,"pocket","torso","W",M[2],"76,1037,80,4 66,1004,102,2")
def draw(a,s):
    figure(Kit("teenager-with-headphones",a,None),s)
def model(m,s):
    figure(Kit("teenager-with-headphones",None,m),s)
