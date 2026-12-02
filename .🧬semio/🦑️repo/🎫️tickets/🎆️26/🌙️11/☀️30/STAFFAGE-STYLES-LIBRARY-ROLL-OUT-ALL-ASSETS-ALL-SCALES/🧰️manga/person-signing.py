"""🖋️ White articulated fingers against the black sweatshirt make the roof and wall handshapes legible."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["White articulated fingers against the black sweatshirt make the roof and wall handshapes legible.","Weiße gegliederte Finger vor schwarzem Sweatshirt machen Dach- und Wandhandformen lesbar."])
DECISIONS=bilingual_decisions([["White articulated fingers against the black sweatshirt make the roof and wall handshapes legible.","Weiße gegliederte Finger vor schwarzem Sweatshirt machen Dach- und Wandhandformen lesbar."],["Individual digits, bright cuff and a single spiky fringe.","Einzelne Finger, heller Ärmelabschluss und spitzer Pony."],["The palms stay white and the signing joints remain active.","Weiße Handflächen und bewegliche Gebärdengelenke bleiben erhalten."],["The two bright hands keep their finger joints for the signing sequence.","Die beiden hellen Hände behalten ihre Fingergelenke für die Gebärdenfolge."]],["Hands remain independently posed against the dark body.","Beide Hände bleiben vor dem dunklen Körper unabhängig beweglich."],["Small garment seams and nail edges.","Feine Kleidungsnähte und Nagelränder."])
VOLUME_DECISIONS=DECISIONS

M=("skin","hair","fleece-sweatshirt","denim","canvas-sneaker")
BODY="""
all hip pelvis K y 3 -6,805,0,100,131 -4,905,0,113,139
all sweatshirt-waist lumbar K y 2 -12,856,0,123,144 -12,918,0,126,146 -8,1051,0,112,139 -6,1183,0,119,150
50 chest torso K y 2 -6,1111,0,118,146 -8,1213,0,122,151 1,1304,0,126,157 -1,1394,0,116,158 -6,1449,0,077,099
100 chest torso K y 2 -7,1111,0,120,146 -2,1279,0,126,157 -1,1391,0,118,158 -6,1449,0,077,100
200 chest torso K y 2 -7,1112,0,121,147 -2,1336,0,126,158 -6,1450,0,078,101
500 chest torso K y 2 -7,1112,0,121,148 -2,1345,0,125,158 -7,1450,0,079,101
all hood torso K y 2 -73,1325,0,043,074 -85,1406,0,068,094 -50,1470,0,045,077
all neck neck W y 0 -7,1433,0,053,047 5,1547,0,047,042
all jaw head W y 0 42,1494,0,029,030 28,1531,0,066,055 17,1606,0,083,073 5,1661,0,072,063
50 fringe head K y 1 -21,1575,0,059,061 -16,1621,0,079,076 -9,1662,0,083,077 -13,1698,0,055,051 -21,1719,0,023,021
100 fringe head K y 1 -21,1574,0,061,063 -12,1649,0,084,077 -13,1690,0,067,060 -21,1719,0,025,023
200 fringe head K y 1 -22,1576,0,062,064 -11,1659,0,084,078 -21,1718,0,026,025
500 fringe head K y 1 -22,1577,0,063,064 -13,1667,0,084,078 -21,1717,0,027,025
all upper-sleeve arm-* K y 2 -1,1076,153,051,046 -5,1194,154,058,053 -3,1357,156,067,063 -4,1407,150,051,048
all sleeve forearm-* K y 2 0,836,154,037,035 2,937,154,045,042 -2,1087,153,053,048
all palm hand-* W y 0 3,738,149,031,014 1,770,151,043,019 0,810,152,037,024 0,841,153,030,022
all trousers thigh-* W y 3 2,478,085,060,053 3,573,085,066,059 -5,774,085,083,068 -3,913,085,084,071
all shin-jean shank-* W y 3 2,099,085,042,038 -7,282,085,056,048 1,505,085,060,054
all shoe foot-* K x 4 -64,046,085,046,041 5,054,085,054,049 131,030,085,030,045
all toe toe-* K x 4 120,030,085,030,042 181,031,085,031,046 213,024,085,020,032
"""
DIGITS={
 "50":{"thumb":(36,33,24,11,9,7),"index":(37,22,18,8,7,5),"middle":(40,25,19,9,7,5),"ring":(38,24,18,8,7,5),"little":(30,19,16,7,6,4)},
 "100":{"thumb":(36,33,24,12,10,7),"index":(37,22,18,9,7,5),"middle":(40,25,19,9,8,6),"ring":(38,24,18,9,7,5),"little":(30,19,16,8,6,5)},
 "200":{"thumb":(36,33,24,12,10,8),"index":(37,22,18,10,8,6),"middle":(40,25,19,10,8,7),"ring":(38,24,18,10,8,6),"little":(30,19,16,8,7,5)},
 "500":{"thumb":(36,33,24,13,11,8),"index":(37,22,18,10,8,7),"middle":(40,25,19,10,9,7),"ring":(38,24,18,10,8,7),"little":(30,19,16,9,7,6)}}
def figure(k,s):
    plates(k,s,M,BODY)
    for suf,sg in (("l",1),("r",-1)):
        for finger,measures in DIGITS[s].items():
            joints=("metacarpal","proximal","distal") if finger=="thumb" else ("proximal","middle","distal")
            for i,joint in enumerate(joints):
                bone=f"{finger}-{joint}-{suf}"
                length,radius=measures[i]/1000,measures[3+i]/1000
                end=radius*(.68 if i==2 else .85)
                rows=[(-.001,0,0,radius,radius*.84),(length,0,0,end,end*.84)]
                c=k.W(bone,(length/2,0,0))
                k.limb(bone,bone,"white",rows,e=2.4,z=(c[2]+radius,c[0]+radius,c[1]+radius),material="skin")
        stroke(k,"spike-"+suf,"head","K",M[1],"19,1641,058,17 65,1579,067,1",sg)
        if s!="500":
            stroke(k,"wrist-edge-"+suf,"forearm-"+suf,"W",M[2],"30,856,130,6 30,852,176,3",sg)
            if s!="200":
                stroke(k,"eye-"+suf,"head","K",M[0],"93,1598,041,9 73,1610,064,2",sg)
                stroke(k,"hem-light-"+suf,"lumbar","W",M[2],"67,888,108,5 91,897,083,1",sg)
                if s=="50":
                    stroke(k,"hair-light-"+suf,"head","W",M[1],"-31,1687,051,6 29,1661,068,1",sg)
                    stroke(k,"shoe-lace-"+suf,"foot-"+suf,"W",M[4],"54,091,112,5 80,076,055,1",sg)
    if k.a and s!="500":
        h=k.lift[1]
        k.a.el("eye-notch","head",P([(.052,1.609+h),(.088,1.602+h),(.069,1.594+h)]),"black",role="texture",z=.103)

def draw(a,s):
    figure(Kit("person-signing",a,None),s)
def model(m,s):
    figure(Kit("person-signing",None,m),s)
