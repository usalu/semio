"""🖋️ Quiet figure in a charcoal hoodie, pale jeans and white sneakers; a dark boxy daypack with two light zipper pulls."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["Quiet figure in a charcoal hoodie, pale jeans and white sneakers; a dark boxy daypack with two light zipper pulls.","Wartende Figur in anthrazitfarbenem Hoodie, heller Jeans und weißen Turnschuhen. Kantiger dunkler Rucksack mit zwei hellen Zippern."])
DECISIONS=bilingual_decisions([["Quiet figure in a charcoal hoodie, pale jeans and white sneakers; a dark boxy daypack with two light zipper pulls.","Wartende Figur in anthrazitfarbenem Hoodie, heller Jeans und weißen Turnschuhen. Kantiger dunkler Rucksack mit zwei hellen Zippern."],["Square daypack, light pocket edge and folded hood under a side part.","Eckiger Tagesrucksack, heller Taschensaum und gefaltete Kapuze unter dem Seitenscheitel."],["A single diagonal glint divides the pack, with pale legs below a dark hoodie.","Ein diagonales Glanzlicht teilt den Rucksack über hellen Beinen unter dunklem Hoodie."],["Offset rectangular pack and white sneakers give the waiting figure a quiet profile.","Seitlich abgesetzter Rucksack und weiße Turnschuhe zeichnen das ruhige Profil."]],["The pack sits between waist and shoulder blades with its own articulated joint.","Der Rucksack sitzt an einem eigenen Gelenk zwischen Taille und Schulterblättern."],["Fabric labels and printed logos.","Textiletiketten und gedruckte Logos."])
VOLUME_DECISIONS=DECISIONS

M=("skin","hair","fleece-sweatshirt","denim","canvas-sneaker","polyester-pack")
SHEET="""
all hip pelvis W y 3 -8,840,0,108,136 -6,935,0,117,148 -7,968,0,112,147
all ribbed-waist lumbar D y 2 -10,892,0,126,150 -11,932,0,128,150 -9,1077,0,117,143 -7,1258,0,123,155
50 hoodie torso D y 2 -7,1197,0,124,153 -8,1272,0,128,162 0,1383,0,130,165 -5,1456,0,123,162 -12,1515,0,089,115 -14,1532,0,061,089
100 hoodie torso D y 2 -7,1196,0,125,155 -4,1347,0,131,166 -5,1447,0,124,163 -13,1532,0,064,090
200 hoodie torso D y 2 -7,1196,0,126,156 -3,1403,0,131,166 -13,1532,0,067,092
500 hoodie torso K y 2 -7,1196,0,127,157 -5,1415,0,131,167 -13,1532,0,068,093
all hood torso K y 2 -78,1350,0,046,078 -82,1454,0,062,101 -47,1516,0,053,089
all neck neck W y 0 -7,1501,0,054,049 8,1626,0,048,044
all face head W y 0 42,1564,0,031,032 26,1612,0,071,061 18,1674,0,089,077 3,1744,0,074,067
50 haircut head K y 1 -21,1649,0,061,066 -14,1693,0,087,083 -13,1754,0,086,080 -19,1791,0,057,052 -23,1809,0,025,024
100 haircut head K y 1 -21,1649,0,064,067 -13,1724,0,089,084 -17,1771,0,074,069 -23,1809,0,027,025
200 haircut head K y 1 -22,1650,0,064,069 -14,1739,0,089,084 -24,1808,0,029,027
500 haircut head K y 1 -23,1651,0,066,068 -15,1748,0,090,085 -24,1807,0,030,028
all arm arm-* D y 2 -1,1132,161,053,048 -5,1286,160,062,057 -4,1431,162,070,067 -4,1480,158,052,050
all forearm forearm-* D y 2 0,884,163,039,037 2,994,162,048,044 -2,1146,161,054,049
all hand hand-* W y 0 7,710,163,027,021 5,780,163,037,028 0,883,161,032,025
all pale-jeans thigh-* W y 3 2,500,090,061,054 6,612,090,070,060 -4,826,090,089,073 -4,961,090,088,074
all lower-jeans shank-* W y 3 1,111,090,046,041 -8,297,090,060,050 2,534,090,063,055
all heel foot-* W x 4 -065,050,090,050,044 4,057,090,057,051 143,032,090,032,049
all toe toe-* W x 4 131,032,090,032,046 185,034,090,034,051 224,025,090,022,033
50 pack backpack K y/5 5 -171,1054,0,055,114 -173,1083,0,084,137 -177,1221,0,092,143 -181,1364,0,082,140 -168,1432,0,063,116 -153,1461,0,037,064
100 pack backpack K y/5 5 -171,1054,0,057,116 -175,1094,0,084,138 -179,1278,0,091,145 -170,1419,0,070,126 -154,1460,0,039,067
200 pack backpack K y/5 5 -172,1054,0,059,117 -179,1167,0,091,142 -178,1359,0,085,142 -154,1461,0,041,068
500 pack backpack K y/5 5 -175,1053,0,063,118 -183,1192,0,096,145 -179,1378,0,084,138 -154,1462,0,041,068
50/100 pocket backpack D y/5 5 -240,1098,0,018,104 -249,1153,0,018,118 -252,1254,0,016,121
"""
def figure(k,s):
    plates(k,s,M,SHEET)
    for suf,sg in (("l",1),("r",-1)):
        stroke(k,"side-part-"+suf,"head","K",M[1],"19,1741,065,18 66,1658,069,1",sg)
        if s!="500":
            stroke(k,"pack-strap-"+suf,"torso","K",M[5],"24,1501,121,13 104,1248,092,10",sg)
            if s!="200":
                stroke(k,"eye-"+suf,"head","K",M[0],"93,1672,044,9 75,1681,068,3",sg)
                stroke(k,"slant-pocket-"+suf,"thigh-"+suf,"K",M[3],"72,926,112,9 38,859,142,3",sg)
                if s=="50":
                    stroke(k,"zip-pull-"+suf,"backpack","W",M[5],"-262,1243,075,6 -263,1202,078,2",sg)
                    stroke(k,"cuff-crease-"+suf,"forearm-"+suf,"K",M[2],"30,918,140,6 28,909,187,3",sg)
    if s!="500":
        stroke(k,"zip-line","backpack","W",M[5],"-256,1291,093,8 -258,1191,117,3")
    if k.a and s!="500":
        h=k.lift[1]
        k.a.el("visible-eye","head",P([(.049,1.682+h),(.094,1.675+h),(.073,1.664+h)]),"black",role="texture",z=.102)

def draw(a,s):
    figure(Kit("person-queuing",a,None),s)
def model(m,s):
    figure(Kit("person-queuing",None,m),s)
