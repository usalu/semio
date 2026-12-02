"""🖋️ White fibreglass cast in a deep ink sling across a light wool overcoat."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["White fibreglass cast in a deep ink sling across a light wool overcoat.","Weißer Gips in schwarzer Schlinge über hellem Wollmantel."])
DECISIONS=bilingual_decisions([["White fibreglass cast in a deep ink sling across a light wool overcoat.","Weißer Gips in schwarzer Schlinge über hellem Wollmantel."],["Black diagonal sling strap and angular white plaster against the coat.","Schwarzer diagonaler Tragegurt und kantiger weißer Gips vor dem Mantel."],["Pale exposed hand and white cast inside a single black pouch.","Helle freie Hand und weißer Gips in einer schwarzen Tasche."],["The rigid white cuff and black sling distinguish the folded right arm.","Starre weiße Manschette und schwarze Schlinge kennzeichnen den angewinkelten rechten Arm."]],["The right forearm rests across the body and keeps free fingers beyond the cast.","Der rechte Unterarm liegt vor dem Körper. Die Finger bleiben vor dem Gips frei."],["Plaster fibres and fabric stitching.","Gipsfasern und Stoffnähte."])
VOLUME_DECISIONS=DECISIONS

M=("skin","hair","wool-coat","wool-scarf","wool-trouser","leather-shoe","fibreglass-cast","sling-fabric")
SHEET="""
all hip pelvis K y 4 -5,842,0,108,149 -8,963,0,119,155
all waist lumbar W y 2 -4,951,0,135,174 -5,1071,0,141,184 -3,1244,0,138,178
50 breast torso W y 2 -3,1205,0,137,176 -4,1271,0,144,191 -3,1363,0,147,198 -4,1458,0,138,188 -5,1519,0,112,159 -3,1554,0,079,106
100 breast torso W y 2 -3,1206,0,138,178 -4,1305,0,145,194 -4,1408,0,147,197 -4,1498,0,122,171 -3,1554,0,079,107
200 breast torso W y 2 -4,1205,0,139,179 -3,1374,0,148,198 -4,1497,0,123,170 -3,1553,0,081,108
500 breast torso W y 2 -3,1206,0,140,180 -4,1390,0,148,199 -3,1554,0,082,109
50 coat-tail thigh-* W y 2 0,563,073,143,125 0,594,073,148,126 -1,740,072,139,114 -1,852,069,132,110 -1,983,067,127,106
100 coat-tail thigh-* W y 2 0,562,074,146,127 -1,739,072,140,115 -1,872,069,132,110 -1,984,067,128,107
200 coat-tail thigh-* W y 2 0,562,074,148,129 -1,792,071,136,113 -1,985,067,130,108
500 coat-tail thigh-* W y 2 0,561,074,149,130 -1,984,067,130,109
all thigh thigh-* K y 4 2,500,089,064,059 -4,760,089,085,070 -4,965,089,091,076
all calf shank-* K y 4 1,095,089,045,041 -7,304,089,062,052 0,535,089,064,056
all leather-heel foot-* K x 5 -064,050,089,050,044 3,057,089,057,052 135,034,089,034,051 172,030,089,030,046
all toe toe-* K x 5 145,034,089,034,050 195,035,089,035,054 235,024,089,022,034
all neck neck W y 0 0,1497,0,055,051 7,1621,0,048,044
all scarf neck D y 3 -8,1485,0,092,101 -9,1544,0,103,112 -5,1591,0,086,094
all chin head W y 0 42,1572,0,035,034 28,1615,0,070,058 17,1685,0,091,078 4,1744,0,073,065
50 swept-hair head K y 1 -21,1648,0,061,066 -15,1698,0,087,083 -12,1756,0,082,078 -18,1787,0,056,051 -24,1804,0,024,024
100 swept-hair head K y 1 -21,1649,0,063,067 -12,1718,0,088,084 -17,1772,0,072,065 -24,1805,0,026,025
200 swept-hair head K y 1 -22,1650,0,064,068 -13,1736,0,089,084 -23,1805,0,027,025
500 swept-hair head K y 1 -22,1651,0,066,068 -13,1743,0,089,084 -23,1804,0,028,026
all sleeve arm-* W y 2 -2,1107,191,059,054 -3,1240,193,066,060 -4,1402,193,071,069 -4,1466,187,057,054
all healthy-sleeve forearm-l W y 2 1,852,220,047,043 -2,977,212,055,050 -2,1127,194,059,055
all left-hand hand-l W y 0 9,690,222,027,022 8,765,222,039,028 0,860,221,034,027
all sling-pouch forearm-r K y 7 -3,876,-191,049,048 -4,933,-192,060,058 -5,1043,-192,061,059 -4,1147,-190,055,057 -1,1175,-189,040,047
all cast-sleeve forearm-r W y 6 1,852,-190,041,042 -2,886,-190,044,044 -2,922,-190,043,043
all cast-hand hand-r W y 6 5,789,-221,038,040 4,823,-221,043,042 0,870,-221,040,039
all exposed-hand hand-r W y 0 13,737,-220,026,022 7,779,-221,034,028 3,809,-221,034,027
"""
def figure(k,s):
    plates(k,s,M,SHEET)
    for i,ends in enumerate((
        "184,1231,-27,13 43,1398,040,12","43,1398,040,12 -3,1568,080,11",
        "-3,1568,080,11 82,1583,057,10","82,1583,057,10 88,1584,-064,10",
        "88,1584,-064,10 -12,1558,-083,11","-12,1558,-083,11 -18,1389,-171,13","-18,1389,-171,13 77,1201,-237,12")):
        stroke(k,"sling-webbing-"+str(i),"torso","K",M[7],ends,role="body")
    for suf,sg in (("l",1),("r",-1)):
        stroke(k,"swept-tip-"+suf,"head","K",M[1],"24,1736,064,16 61,1661,068,1",sg)
        if s!="500":
            stroke(k,"lapel-"+suf,"torso","L",M[2],"66,1503,096,17 118,1344,036,4",sg)
            if s!="200":
                stroke(k,"eye-"+suf,"head","K",M[0],"93,1672,044,9 74,1681,068,3",sg)
                stroke(k,"tail-pocket-"+suf,"thigh-"+suf,"K",M[2],"114,879,109,9 98,833,158,3",sg)
                if s=="50":
                    stroke(k,"scarf-highlight-"+suf,"neck","W",M[3],"32,1562,088,6 76,1534,069,2",sg)
                    stroke(k,"shoe-gloss-"+suf,"foot-"+suf,"W",M[5],"40,090,126,6 107,062,133,2",sg)
    if s in ("50","100"):
        stroke(k,"sling-piping","forearm-r","W",M[7],"36,1111,-220,6 38,915,-216,3")
        stroke(k,"cast-band","hand-r","L",M[6],"32,841,-198,5 31,817,-244,3")
    if k.a and s!="500":
        h=k.lift[1]
        k.a.el("visible-eye","head",P([(.049,1.682+h),(.094,1.675+h),(.072,1.664+h)]),"black",role="texture",z=.102)

def draw(a,s):
    figure(Kit("person-with-arm-sling",a,None),s)
def model(m,s):
    figure(Kit("person-with-arm-sling",None,m),s)
