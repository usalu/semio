"""🖋️ Peaked cap, black softshell shoulder panels, wet white T-shirt and two wooden clips above a slotted basket."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["Peaked cap, black softshell shoulder panels, wet white T-shirt and two wooden clips above a slotted basket.","Schirmmütze, schwarze Softshell-Schultern, nasses weißes T-Shirt und zwei Holzklammern über einem geschlitzten Korb."])
DECISIONS=bilingual_decisions([["Peaked cap, black softshell shoulder panels, wet white T-shirt and two wooden clips above a slotted basket.","Schirmmütze, schwarze Softshell-Schultern, nasses weißes T-Shirt und zwei Holzklammern über einem geschlitzten Korb."],["Black neck rib and two creases break the shirt, with the wet heap visible inside the basket.","Schwarzer Halsausschnitt und zwei Falten gliedern das Shirt. Im Korb liegt nasse Wäsche."],["The broad white shirt and two short sleeves hang over the low basket.","Das breite weiße Hemd mit kurzen Ärmeln hängt über dem niedrigen Korb."],["The shirt, taut line and open laundry basket remain as three clear forms.","Hemd, gespannte Leine und offener Wäschekorb bleiben als drei klare Formen."]],["The line spans 1.20 m. The two wooden clips sit at the shirt shoulders.","Die Leine spannt 1,20 m. Die Holzklammern sitzen an den Schultern des Hemds."],["Weave, laundry labels and cap embroidery.","Gewebe, Waschetiketten und Mützenstickerei."])
VOLUME_DECISIONS=DECISIONS

M=("skin","hair","softshell","cotton-clothing","leather-shoe","cap-fabric","wet-cotton","beech-peg","pp-line","pp-basket")
SHEET="""
all hip pelvis D y 3 -8,-099,0,110,142 -4,-003,0,117,148 -2,097,0,108,140
50 zip-softshell torso W y 2 -7,041,0,129,160 -4,076,0,133,164 -4,221,0,120,153 2,365,0,134,176 -4,492,0,121,174 -2,553,0,067,095
100 zip-softshell torso W y 2 -8,042,0,130,161 -4,217,0,120,155 2,384,0,134,177 -4,487,0,122,174 -2,553,0,068,095
200 zip-softshell torso W y 2 -8,042,0,130,162 -4,225,0,122,155 0,444,0,133,176 -2,555,0,069,096
500 zip-softshell torso W y 2 -8,041,0,132,162 0,433,0,134,177 -2,555,0,070,096
all neck neck W y 0 -7,530,0,050,046 -7,660,0,047,042
all chin head W y 0 15,576,0,034,033 4,609,0,070,058 -4,682,0,087,075 -16,757,0,073,067
50 cap head K y 5 -19,711,0,100,088 -23,728,0,102,090 -30,787,0,087,079 -38,826,0,047,043 -40,838,0,020,020
100 cap head K y 5 -18,712,0,102,089 -22,738,0,102,090 -30,792,0,083,075 -40,837,0,022,022
200 cap head K y 5 -20,711,0,103,090 -25,761,0,099,086 -40,837,0,024,024
500 cap head K y 5 -20,712,0,104,090 -27,768,0,097,085 -40,837,0,025,024
all cap-bill head W x 5 31,723,0,013,089 102,714,0,010,083 137,707,0,005,045
all windproof-sleeve upper-arm-* K y 2 -2,185,176,051,048 -5,299,178,060,053 -3,471,177,071,061 -6,526,169,057,052
all forearm forearm-* W y 2 0,-064,178,038,036 2,027,177,046,043 -3,166,176,054,049 -2,203,176,052,047
all palms hand-* W y 0 9,-231,176,025,022 8,-173,176,037,028 0,-058,176,034,026
all trousers thigh-* D y 3 2,-430,088,060,053 5,-312,088,072,062 -8,-119,088,092,076 -2,020,088,087,074
all trouser-calf shank-* D y 3 1,-837,088,048,043 -9,-666,088,063,055 -3,-502,088,064,055 1,-400,088,062,056
all shoe foot-* K x 4 -074,-874,088,051,042 -7,-867,088,058,049 131,-888,088,037,048
all shoe-toe toe-* K x 4 110,-889,088,036,046 168,-892,088,033,049 213,-902,088,022,034
50 shirt-body shirt W x/12 6 -697,-141,042,008,238 -662,-142,043,010,243 -427,-142,045,010,221 -218,-141,043,009,213 -073,-141,045,009,205 -006,-142,044,007,177
100 shirt-body shirt W x/12 6 -699,-141,043,008,242 -457,-142,044,011,226 -212,-141,045,009,213 -004,-142,044,008,177
200 shirt-body shirt W x/12 6 -698,-141,044,009,241 -355,-142,045,011,218 -004,-141,044,009,179
500 shirt-body shirt W x/12 6 -699,-141,044,010,243 -003,-142,044,010,180
all left-sleeve shirt W z/12 6 -092,-142,211,090,009 -113,-142,311,076,008 -148,-143,425,058,008
all right-sleeve shirt W z/12 6 -141,-142,-334,059,008 -106,-142,-244,079,009 -090,-141,-131,088,009
50/100/200 dark-collar shirt K z 6 -011,-137,-039,014,007 12,-137,044,013,008 -010,-137,124,014,007
all basket basket W y/8 9 543,-925,0,145,239 543,-898,0,149,244 543,-672,0,186,294
all basket-rim basket K y/8 9 543,-686,0,189,296 543,-665,0,190,297
all heaped-laundry basket L y 6 553,-686,002,148,220 555,-649,002,117,174 563,-617,-043,056,094
"""
def figure(k,s):
    plates(k,s,M,SHEET)
    stroke(k,"line","clothesline","K",M[8],"420,875,-598,2.5 420,875,598,2.5",role="body")
    for suf,sg in (("l",1),("r",-1)):
        stroke(k,"temple-lock-"+suf,"head","K",M[1],"-59,728,065,18 -72,645,069,1",sg)
        if s!="500":
            stroke(k,"peg-"+suf,"shirt","D",M[7],"-6,-146,"+str(44+sg*169)+",8 23,-142,"+str(44+sg*169)+",6")
            stroke(k,"shirt-fold-"+suf,"shirt","L",M[6],"-115,-133,"+str(44+sg*105)+",9 -560,-132,"+str(44+sg*120)+",3")
        if s in ("50","100"):
            stroke(k,"brow-"+suf,"head","K",M[0],"76,676,42,9 57,683,64,3",sg)
            stroke(k,"thumb-"+suf,"hand-"+suf,"W",M[0],"27,-85,173,15 57,-148,172,8",sg)
            stroke(k,"shoulder-seam-"+suf,"upper-arm-"+suf,"W",M[2],"44,461,190,7 33,371,213,1",sg)
            if s=="50":
                stroke(k,"cap-glint-"+suf,"head","W",M[5],"-55,801,051,7 13,778,071,1",sg)
                stroke(k,"basket-slot-"+suf,"basket","K",M[9],"673,-726,147,009 695,-726,089,006",sg)
    if s=="50":
        stroke(k,"zip-pull","torso","K",M[2],"110,480,005,7 119,444,010,3")
    if k.a and s!="500":
        h=k.lift[1]
        k.a.el("visible-eye","head",P([(.038,.69+h),(.074,.678+h),(.055,.671+h)]),"black",role="texture",z=.103)

def draw(a,s):
    figure(Kit("person-hanging-laundry",a,None),s)
def model(m,s):
    figure(Kit("person-hanging-laundry",None,m),s)
