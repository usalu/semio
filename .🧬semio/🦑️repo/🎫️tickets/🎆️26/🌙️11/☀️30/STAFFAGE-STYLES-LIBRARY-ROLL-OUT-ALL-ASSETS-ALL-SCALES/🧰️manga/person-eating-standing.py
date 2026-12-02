"""🖋️ Striped sweatshirt cuff, black tied hair and a split white baguette above a bottle with a dark cap."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["Striped sweatshirt cuff, black tied hair and a split white baguette above a bottle with a dark cap.","Gestreiftes Bündchen, schwarzer Zopf und aufgebrochenes weißes Baguette über einer Flasche mit dunklem Verschluss."])
DECISIONS=bilingual_decisions([["Striped sweatshirt cuff, black tied hair and a split white baguette above a bottle with a dark cap.","Gestreiftes Bündchen, schwarzer Zopf und aufgebrochenes weißes Baguette über einer Flasche mit dunklem Verschluss."],["Two bread scores and the dark filling remain; the clear bottle has a white label.","Zwei Einschnitte und die dunkle Füllung bleiben. Die klare Flasche trägt ein weißes Etikett."],["Dark sandwich filling, bottle cap and ponytail punctuate a pale silhouette.","Dunkle Füllung, Flaschendeckel und Zopf gliedern die helle Silhouette."],["Black ponytail, white bread and a pale bottle fitted to opposite hands.","Schwarzer Zopf, weißes Brot und helle Flasche an gegenüberliegenden Händen."]],["The baguette and bottle rotate independently with opposite arms.","Baguette und Flasche drehen sich unabhängig mit den Armen."],["Bottle lettering and individual crumbs.","Flaschenbeschriftung und einzelne Krümel."])
VOLUME_DECISIONS=DECISIONS

M=("skin","hair","cotton-sweatshirt","cotton-twill","leather-sneaker","bread-roll","sandwich-filling","pet-bottle")
SHEET="""
all seat pelvis D y 3 -8,840,0,108,136 -6,931,0,115,148 -9,968,0,111,143
50 sweatshirt torso L y 2 -12,902,0,126,150 -12,936,0,132,153 -8,1069,0,120,143 -8,1285,0,125,159 -12,1427,0,122,166 -15,1490,0,96,148 -16,1531,0,063,089
100 sweatshirt torso L y 2 -13,901,0,130,152 -8,1072,0,119,145 -10,1398,0,126,165 -14,1491,0,096,148 -16,1532,0,063,091
200 sweatshirt torso W y 2 -13,900,0,130,153 -8,1096,0,120,147 -11,1427,0,126,166 -15,1532,0,066,092
500 sweatshirt torso W y 2 -13,901,0,132,153 -11,1414,0,126,165 -16,1532,0,067,092
all neck neck W y 0 -12,1497,0,058,051 8,1629,0,048,045
all face head W y 0 42,1563,0,034,033 27,1596,0,072,058 18,1670,0,089,076 6,1743,0,075,067
50 swept-hair head K y 1 -21,1642,0,065,068 -14,1689,0,090,083 -13,1754,0,083,079 -20,1794,0,054,049 -25,1808,0,025,024
100 swept-hair head K y 1 -21,1641,0,066,069 -14,1702,0,090,083 -17,1772,0,073,069 -25,1808,0,028,026
200 swept-hair head K y 1 -21,1644,0,067,069 -14,1718,0,090,084 -24,1808,0,030,028
500 swept-hair head K y 1 -22,1645,0,066,069 -15,1729,0,091,085 -25,1808,0,030,029
all bound-hair ponytail K y 1 -143,1517,0,013,014 -144,1563,0,030,031 -124,1633,0,039,037 -104,1695,0,024,024
all fleece-arm arm-* L y 2 0,1131,162,056,048 -3,1264,162,063,057 -3,1421,165,071,069 -4,1478,159,058,050
all fleece-cuff forearm-* L y 2 1,885,164,039,038 3,973,164,048,044 -2,1107,161,053,049 1,1157,161,053,048
all fisted-hand hand-* W y 0 13,727,163,026,021 11,785,163,037,028 0,886,162,036,026
all chino thigh-* D y 3 2,496,090,063,056 5,607,090,072,063 -7,845,090,089,075 -3,960,090,087,075
all trouser-calf shank-* D y 3 1,108,090,048,042 -7,306,090,059,051 2,522,090,063,055
all sneaker foot-* W x 4 -61,050,090,049,043 7,055,090,055,049 139,032,090,032,047
all sneaker-toe toe-* W x 4 131,032,090,031,045 177,032,090,031,049 216,025,090,022,032
50 baguette sandwich W x/2 5 -73,799,-117,015,021 -47,798,-116,033,036 0,790,-111,038,040 81,774,-101,039,038 121,767,-098,027,030 135,765,-097,011,013
100 baguette sandwich W x/2 5 -73,799,-117,015,021 -39,796,-115,035,036 71,776,-102,040,039 121,767,-098,027,029 135,765,-097,011,013
200 baguette sandwich W x/2 5 -73,799,-117,016,021 -37,796,-115,036,037 88,772,-100,039,037 135,765,-097,013,015
500 baguette sandwich W x/2 5 -72,798,-117,018,021 -25,795,-114,037,037 92,772,-100,038,036 135,765,-097,015,016
50/100/200 filling sandwich K x 6 -50,790,-117,007,031 1,779,-110,008,041 90,762,-100,007,039 119,758,-098,006,028
all bottle bottle W x/2 7 -90,793,138,023,025 -81,793,135,032,033 46,790,097,032,033 73,790,090,021,022 91,790,085,013,014
all cap bottle K x/2 7 88,790,086,015,016 111,789,078,016,017
50/100 bottle-wrap bottle L x/2 7 -57,792,128,033,034 -6,792,113,033,034
"""
def figure(k,s):
    plates(k,s,M,SHEET)
    for suf,sg in (("l",1),("r",-1)):
        stroke(k,"temple-spike-"+suf,"head","K",M[1],"24,1721,64,18 67,1641,69,1",sg)
        if s!="500":
            stroke(k,"sleeve-stripe-"+suf,"forearm-"+suf,"K",M[2],"30,901,138,9 29,899,188,5",sg)
            if s!="200":
                stroke(k,"eyelid-"+suf,"head","K",M[0],"97,1662,41,9 74,1675,68,2",sg)
                stroke(k,"thumb-"+suf,"hand-"+suf,"W",M[0],"32,853,161,15 61,803,155,10",sg)
                if s=="50":
                    stroke(k,"turnup-"+suf,"shank-"+suf,"K",M[3],"32,134,064,7 33,127,122,3",sg)
                    stroke(k,"fringe-light-"+suf,"head","W",M[1],"-21,1770,58,8 41,1735,69,1",sg)
    if s in ("50","100"):
        stroke(k,"crust-slash","sandwich","K",M[5],"-36,825,-111,6 -16,824,-095,1")
        stroke(k,"crust-slash-two","sandwich","K",M[5],"42,807,-103,6 61,803,-085,1")
        if s=="50":
            stroke(k,"crust-slash-three","sandwich","K",M[5],"80,802,-101,5 95,799,-085,1")
            stroke(k,"hood-tie","torso","K",M[2],"67,1485,43,5 112,1366,39,2")
    if k.a and s!="500":
        h=k.lift[1]
        k.a.el("eye-dash","head",P([(.052,1.676+h),(.095,1.667+h),(.073,1.657+h)]),"black",role="texture",z=.103)

def draw(a,s):
    figure(Kit("person-eating-standing",a,None),s)
def model(m,s):
    figure(Kit("person-eating-standing",None,m),s)
