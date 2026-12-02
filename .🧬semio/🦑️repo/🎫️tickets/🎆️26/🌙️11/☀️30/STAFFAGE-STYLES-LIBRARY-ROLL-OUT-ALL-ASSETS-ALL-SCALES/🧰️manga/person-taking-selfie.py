"""🖋️ White phone screen, bright diagonal glint and a dark-lashed eye beneath a tied ponytail."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["White phone screen, bright diagonal glint and a dark-lashed eye beneath a tied ponytail.","Weißer Bildschirm mit diagonalem Glanzlicht und dunkle Wimper unter gebundenem Pferdeschwanz."])
DECISIONS=bilingual_decisions([["White phone screen, bright diagonal glint and a dark-lashed eye beneath a tied ponytail.","Weißer Bildschirm mit diagonalem Glanzlicht und dunkle Wimper unter gebundenem Pferdeschwanz."],["Dark handset edge and camera dot offset by a pale face and tapered ponytail.","Dunkler Handyrand und Kamerapunkt vor hellem Gesicht und spitzem Zopf."],["Dark rectangular phone and black ponytail flank the white sweatshirt.","Rechteckiges schwarzes Handy und schwarzer Zopf rahmen das weiße Sweatshirt."],["Small camera plate at the end of the arm and a compact dark pack.","Kleine Kameraplatte am ausgestreckten Arm und kompakter dunkler Rucksack."]],["The phone follows its hand joint; the pack and ponytail move on separate bones.","Das Handy folgt der Hand. Rucksack und Zopf bewegen sich auf eigenen Gelenken."],["Screen interfaces and brand marks.","Bildschirminhalte und Markenlogos."])
VOLUME_DECISIONS=DECISIONS

M=("skin","hair","fleece-sweatshirt","denim","canvas-sneaker","phone-glass-metal","pack-nylon")
SHEET="""
all hip pelvis K y 3 -8,814,0,100,132 -6,904,0,113,139
50 fleece torso W y 2 -12,852,0,120,143 -13,889,0,125,147 -8,1032,0,109,136 -6,1236,0,122,151 -8,1369,0,122,158 -11,1431,0,089,115 -11,1450,0,063,088
100 fleece torso W y 2 -11,851,0,122,145 -8,1032,0,110,136 -7,1295,0,124,156 -9,1384,0,119,155 -11,1450,0,064,089
200 fleece torso W y 2 -12,851,0,123,145 -8,1039,0,110,139 -7,1341,0,124,158 -10,1450,0,064,090
500 fleece torso W y 2 -12,851,0,123,146 -7,1332,0,125,158 -11,1450,0,065,090
all neck neck W y 0 -7,1428,0,055,047 5,1547,0,047,042
all raised-chin head W y 0 42,1494,0,032,031 29,1533,0,067,055 17,1599,0,083,073 3,1656,0,071,063
50 hair head K y 1 -21,1571,0,058,061 -16,1615,0,079,075 -10,1664,0,082,078 -15,1693,0,059,054 -20,1717,0,023,021
100 hair head K y 1 -21,1573,0,060,062 -12,1640,0,082,078 -15,1688,0,068,062 -20,1719,0,023,022
200 hair head K y 1 -21,1574,0,061,063 -12,1654,0,084,079 -20,1722,0,026,024
500 hair head K y 1 -21,1575,0,063,063 -13,1664,0,085,080 -20,1724,0,027,025
all ponytail ponytail K y 1 -109,1480,0,015,013 -111,1520,0,023,023 -100,1571,0,025,029 -90,1616,0,020,022
all sleeve arm-* W y 2 0,1074,153,051,046 -4,1202,154,060,054 -3,1355,156,069,067 -3,1404,150,051,049
all forearm forearm-* W y 2 1,835,155,039,035 2,934,154,047,042 -2,1092,153,052,047
all grip hand-* W y 0 9,677,154,024,021 6,733,154,039,026 0,838,153,033,025
all skinny-jeans thigh-* K y 3 2,472,085,057,052 5,568,085,065,058 -6,774,085,084,071 -4,914,084,082,071
all shin-jean shank-* K y 3 2,098,085,043,038 -7,271,085,056,048 2,505,085,058,053
all canvas-heel foot-* W x 4 -065,046,085,046,040 4,053,085,053,047 130,029,085,029,045
all canvas-toe toe-* W x 4 120,029,085,028,044 177,030,085,030,046 205,025,085,022,032
50 daypack daypack D y/5 6 -171,1022,0,047,107 -177,1052,0,061,126 -178,1183,0,063,130 -173,1268,0,057,119 -158,1314,0,034,073
100 daypack daypack D y/5 6 -171,1022,0,048,109 -177,1074,0,062,128 -178,1213,0,063,130 -158,1314,0,035,075
200 daypack daypack K y/5 6 -172,1022,0,049,111 -178,1132,0,063,130 -174,1252,0,059,125 -157,1313,0,036,076
500 daypack daypack K y/5 6 -172,1021,0,050,113 -179,1179,0,063,130 -157,1315,0,037,078
50/100 pocket daypack K y/6 6 -226,1054,0,008,092 -233,1093,0,009,102 -230,1130,0,009,100
"""
def figure(k,s):
    plates(k,s,M,SHEET)
    shell = {"50":[(0,0,0,.033,.004),(.006,0,0,.036,.004),(.142,0,0,.036,.004),(.149,0,0,.033,.004)], "100":[(0,0,0,.034,.004),(.007,0,0,.036,.004),(.149,0,0,.034,.004)], "200":[(0,0,0,.035,.004),(.149,0,0,.035,.004)], "500":[(0,0,0,.036,.004),(.149,0,0,.036,.004)]}
    k.limb("phone","phone","black",shell[s],e=12,z=(-.125,.081,.783),material=M[5])
    if s in ("50","100"):
        k.limb("screen","phone","white",[(.007,0,.004,.031,.001),(.142,0,.004,.031,.001)],e=12,z=(-.123,.077,.778),material=M[5])
    for suf,sg in (("l",1),("r",-1)):
        stroke(k,"ponytail-strand-"+suf,"ponytail","K",M[1],"-102,1585,017,13 -129,1493,020,1",sg)
        stroke(k,"fringe-"+suf,"head","K",M[1],"24,1645,058,16 66,1572,065,1",sg)
        if s!="500":
            stroke(k,"strap-"+suf,"torso","K",M[6],"9,1407,129,12 84,1174,106,7",sg)
            if s!="200":
                stroke(k,"lash-"+suf,"head","K",M[0],"93,1598,043,9 75,1606,065,2",sg)
                stroke(k,"thumb-"+suf,"hand-"+suf,"W",M[0],"26,815,152,14 50,763,148,8",sg)
                if s=="50":
                    stroke(k,"hair-light-"+suf,"head","W",M[1],"-31,1687,053,7 27,1667,069,1",sg)
                    stroke(k,"shoe-canvas-edge-"+suf,"foot-"+suf,"K",M[4],"56,043,129,4 111,030,129,1",sg)
    if s!="500":
        k.cone("camera-dot","phone","white",(.014,.023,-.005),(.015,.023,-.005),.005,.005,local=True,z=(-.134,.05,.79),material=M[5])
    if s in ("50","100"):
        k.cone("screen-gloss","phone","tone-light",(.034,-.02,.006),(.088,.022,.006),.005,.001,local=True,z=(-.121,.076,.778),material=M[5])
        stroke(k,"zip-pull","daypack","W",M[6],"-239,1136,056,6 -239,1100,064,2")
    if k.a and s!="500":
        h=k.lift[1]
        k.a.el("eye-notch","head",P([(.048,1.609+h),(.088,1.601+h),(.069,1.591+h)]),"black",role="texture",z=.103)

def draw(a,s):
    figure(Kit("person-taking-selfie",a,None),s)
def model(m,s):
    figure(Kit("person-taking-selfie",None,m),s)
