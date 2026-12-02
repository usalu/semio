"""🖋️ Runner in a short-sleeved hoodie and shorts, balancing on aluminium forearm crutches over a strapped tall boot."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["Runner in a short-sleeved hoodie and shorts, balancing on aluminium forearm crutches over a strapped tall boot.","Läufer in Hoodie und Shorts auf Aluminium-Unterarmstützen mit hoch geschnalltem Gehschuh."])
DECISIONS=bilingual_decisions([["Runner in a short-sleeved hoodie and shorts, balancing on aluminium forearm crutches over a strapped tall boot.","Läufer in Hoodie und Shorts auf Aluminium-Unterarmstützen mit hoch geschnalltem Gehschuh."],["Two black cuff bands and three boot straps make the injured leg unmistakable.","Zwei schwarze Griffmanschetten und drei Schuhriemen kennzeichnen das verletzte Bein."],["White orthopaedic boot, dark shorts and two thin black crutch shafts.","Weißer Gehschuh, dunkle Shorts und zwei schmale schwarze Stützenschäfte."],["Staggered boot and shoe below two crutch tips.","Versetzter Gehschuh und Turnschuh unter zwei Stützenspitzen."]],["The walking boot belongs to the left leg. Each crutch follows its own joint.","Der Gehschuh sitzt am linken Bein. Jede Stütze folgt ihrem Gelenk."],["Manufacturer stamps and foil labels.","Herstellerstempel und Folienetiketten."])
VOLUME_DECISIONS=DECISIONS

M=("skin-light","hair-dark","fleece-hoodie","polyester-short","sneaker-mesh","boot-shell","alu-anodised","rubber-black","cuff-polymer")
SHEET="""
all hip pelvis K y 3 -8,878,0,107,143 -7,991,0,118,149
all sweatshirt-waist lumbar W y 2 -12,920,0,120,146 -12,1089,0,118,145 -8,1279,0,124,155
50 hoodie torso W y 2 -8,1213,0,125,155 -9,1291,0,126,167 -2,1401,0,134,173 -5,1492,0,120,166 -10,1550,0,073,093
100 hoodie torso W y 2 -8,1213,0,127,157 -2,1387,0,134,174 -5,1492,0,120,166 -10,1552,0,074,094
200 hoodie torso W y 2 -8,1214,0,127,158 -2,1427,0,134,173 -10,1552,0,075,095
500 hoodie torso W y 2 -8,1214,0,128,159 -3,1438,0,133,173 -10,1551,0,077,096
all hood torso L y 2 -67,1430,0,049,078 -74,1512,0,062,101 -36,1572,0,045,077
all neck neck W y 0 -7,1518,0,053,051 1,1651,0,049,044
all face head W y 0 40,1582,0,034,033 25,1627,0,069,057 15,1693,0,088,076 6,1766,0,072,066
50 hair head K y 1 -21,1674,0,070,069 -11,1727,0,088,082 -11,1773,0,078,075 -16,1808,0,050,043 -24,1829,0,019,021
100 hair head K y 1 -21,1674,0,071,069 -12,1739,0,088,082 -15,1794,0,065,062 -24,1829,0,023,022
200 hair head K y 1 -21,1675,0,073,070 -12,1751,0,088,083 -23,1829,0,025,024
500 hair head K y 1 -22,1676,0,074,072 -13,1759,0,089,083 -23,1828,0,026,025
all sleeve arm-* W y 2 0,1154,209,054,049 -5,1292,199,066,058 -5,1462,186,069,063 -3,1512,180,056,051
all lower-sleeve forearm-* W y 2 2,903,232,039,038 -3,1014,222,050,045 -3,1165,213,055,051
all grip hand-* W y 0 12,793,233,027,024 11,839,233,043,031 2,903,232,034,027
all shorts thigh-* K y 3 2,695,088,082,072 4,769,088,089,078 -5,925,088,098,080 -4,988,088,091,076
all bare-knee thigh-* W y 0 3,508,088,064,057 7,626,088,074,062 4,725,088,077,065
all healthy-shin shank-r W y 0 2,099,-088,039,035 -6,289,-088,051,044 -7,404,-088,061,050 2,544,-088,060,053
all injured-shin shank-l W y 0 -2,384,088,051,047 -6,471,088,064,055 2,548,088,060,054
50 boot-shaft shank-l W y 5 -4,098,088,068,063 -7,179,088,076,066 -9,283,088,080,073 -6,405,088,083,075 -7,430,088,076,072
100 boot-shaft shank-l W y 5 -4,098,088,069,064 -8,233,088,078,071 -6,405,088,083,075 -7,430,088,077,072
200 boot-shaft shank-l W y 5 -4,097,088,069,065 -8,318,088,081,074 -7,429,088,079,073
500 boot-shaft shank-l W y 5 -4,097,088,071,065 -7,428,088,082,075
all rocking-sole foot-l K x 5 -108,019,088,024,053 -65,007,088,021,062 077,003,088,017,063 158,008,088,021,062
all shell foot-l W x 5 -098,070,088,056,057 -10,080,088,072,063 093,061,088,054,063 155,048,088,038,061
all toe toe-l W x 5 139,047,088,044,060 189,038,088,039,060 221,026,088,029,044
all trainer foot-r K x 4 -065,050,-088,050,042 3,058,-088,058,050 149,033,-088,033,047
all trainer-toe toe-r K x 4 120,033,-088,032,045 177,033,-088,033,048 215,024,-088,022,032
"""
def figure(k,s):
    plates(k,s,M,SHEET)
    for suf,sg in (("l",1),("r",-1)):
        def rail(name,ink,ends,mat):stroke(k,name+"-"+suf,"crutch-"+suf,ink,M[mat],ends,sg,role="body")
        rail("upper-tube","W" if s in ("50","100") else "K","-47,897,237,14 -404,614,276,12",6)
        rail("lower-tube","K","-400,617,275,11 -716,367,309,9",6)
        rail("rubber-tip","K","-712,370,309,16 -745,346,313,20",7)
        rail("palm-grip","K","-044,894,236,16 030,802,236,17",7)
        profile(k,"arm-cuff-"+suf,"forearm-"+suf,"K","y",M[8],"8,1019,216,046,052 14,1085,217,049,055",sg)
        stroke(k,"forelock-"+suf,"head","K",M[1],"27,1759,055,18 78,1684,060,1",sg)
        if s in ("50","100"):
            rail("adjustment-ring","W","-394,621,275,15 -407,611,277,15",6)
            stroke(k,"lash-"+suf,"head","K",M[0],"93,1688,044,8 75,1698,067,3",sg)
            stroke(k,"short-stripe-"+suf,"thigh-"+suf,"W",M[3],"021,886,161,9 030,712,152,5",sg)
            if s=="50":
                rail("adjustment-pin","W","-381,636,274,8 -380,636,285,5",6)
                stroke(k,"hood-seam-"+suf,"torso","K",M[2],"-71,1542,084,7 -99,1461,074,1",sg)
    for i,y in enumerate({"50":(212,303,392),"100":(218,307,393),"200":(240,390),"500":(369,)}[s]):
        profile(k,"boot-buckle-"+str(i),"shank-l","K","y",M[5],f"-8,{y},88,084,077 -8,{y+22},88,084,077")
    if k.a and s!="500":
        h=k.lift[1]
        k.a.el("eye","head",P([(.046,1.702+h),(.095,1.692+h),(.070,1.684+h)]),"black",role="texture",z=.103)

def draw(a,s):
    figure(Kit("person-on-crutches",a,None),s)
def model(m,s):
    figure(Kit("person-on-crutches",None,m),s)
