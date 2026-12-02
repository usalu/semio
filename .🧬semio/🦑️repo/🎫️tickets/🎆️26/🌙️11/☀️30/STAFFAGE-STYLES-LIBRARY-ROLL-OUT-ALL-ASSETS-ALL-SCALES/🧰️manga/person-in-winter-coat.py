"""🖋️ Deep charcoal parka with white quilt seams, a thick striped scarf and a cap pulled over the ears."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["Deep charcoal parka with white quilt seams, a thick striped scarf and a cap pulled over the ears.","Dunkler Parka mit weißen Steppnähten, dickem gestreiftem Schal und tief gezogener Mütze."])
DECISIONS=bilingual_decisions([["Deep charcoal parka with white quilt seams, a thick striped scarf and a cap pulled over the ears.","Dunkler Parka mit weißen Steppnähten, dickem gestreiftem Schal und tief gezogener Mütze."],["Three down channels, two pocket flaps, pale scarf and broad ribbed hat cuff.","Drei Daunenkammern, zwei Taschenklappen, heller Schal und breiter Mützenbund."],["One horizontal quilt seam across the chest and a white scarf above the black coat.","Eine waagerechte Steppnaht auf der Brust und ein weißer Schal über dem schwarzen Mantel."],["A knee-length coat divides at the walking knees under a bright wrap scarf.","Der knielange Mantel teilt sich über den gehenden Knien unter einem hellen Wickelschal."]],["The collar rises to the chin and the quilted hem falls just below the knees.","Der Kragen reicht bis zum Kinn, der gesteppte Saum knapp unters Knie."],["Individual down feathers and small stitching.","Einzelne Daunen und feine Nähte."])
VOLUME_DECISIONS=DECISIONS

M=("skin","hair","down-parka","wool-scarf","knit-wool","knit-glove","wool-trouser","nubuck-boot")
SHEET="""
all hip pelvis K y 6 -5,835,0,114,153 -6,981,0,122,163
50 parka-breast torso D y 2 -4,1193,0,150,202 -5,1257,0,158,218 -5,1348,0,164,231 -4,1439,0,159,223 -8,1510,0,133,182 -5,1553,0,086,119
100 parka-breast torso D y 2 -3,1193,0,151,204 -5,1288,0,159,222 -4,1388,0,164,232 -5,1497,0,139,193 -5,1553,0,086,119
200 parka-breast torso D y 2 -4,1194,0,151,205 -5,1369,0,164,232 -8,1498,0,139,190 -5,1553,0,088,121
500 parka-breast torso K y 2 -4,1193,0,153,206 -5,1393,0,164,233 -6,1553,0,089,122
all parka-waist lumbar D y 2 -1,948,0,147,197 -3,1032,0,156,210 -4,1138,0,145,194 -2,1251,0,154,207
50 thigh-panel thigh-* D y 2 0,556,080,160,146 -2,590,081,164,150 -3,727,079,156,138 -2,851,076,145,123 -1,990,072,140,116
100 thigh-panel thigh-* D y 2 -1,556,081,162,149 -3,735,079,156,137 -1,883,074,145,122 -2,990,072,141,117
200 thigh-panel thigh-* D y 2 -2,556,081,165,150 -2,783,077,150,132 -1,991,073,143,119
500 thigh-panel thigh-* K y 2 -2,556,082,166,151 -1,984,073,143,119
all underleg thigh-* K y 6 1,498,089,067,060 -4,774,089,088,072 -4,967,089,091,076
all inner-calf shank-* K y 6 1,143,089,049,043 -9,349,089,066,055 1,538,089,066,059
all boot-top shank-* K y 7 0,092,089,054,049 -3,184,089,058,052 -3,234,089,061,054
all boot foot-* K x 7 -073,057,089,057,048 0,069,089,069,056 125,041,089,041,056 176,031,089,031,050
all toe toe-* K x 7 145,034,089,034,053 192,036,089,036,055 235,025,089,023,036
all neck neck W y 0 0,1518,0,059,055 7,1625,0,050,046
all scarf neck W y 3 -5,1486,0,103,109 -7,1536,0,114,122 -5,1587,0,102,105
all scarf-end torso W y 3 98,1379,12,038,056 108,1455,17,041,065 69,1540,8,051,070
all face head W y 0 39,1570,0,036,034 27,1614,0,071,061 18,1682,0,091,078 3,1751,0,076,067
50 watch-cap head K y 4 -8,1697,0,108,095 -9,1730,0,107,094 -12,1772,0,088,078 -20,1800,0,055,051 -24,1813,0,029,026
100 watch-cap head K y 4 -8,1697,0,109,095 -10,1740,0,104,092 -15,1783,0,078,072 -24,1813,0,029,027
200 watch-cap head K y 4 -8,1698,0,108,096 -12,1758,0,099,086 -24,1814,0,032,031
500 watch-cap head K y 4 -9,1696,0,110,097 -13,1764,0,096,085 -24,1814,0,032,030
all bulky-upper arm-* D y 2 -2,1092,192,071,062 -3,1197,194,077,067 -1,1394,194,085,077 -3,1468,185,074,070
all bulky-lower forearm-* D y 2 1,849,221,051,049 -4,958,214,067,059 1,1098,199,075,063 0,1141,195,069,060
all gloves hand-* K y 5 9,696,220,031,025 6,767,221,045,037 0,872,221,037,033
"""
def figure(k,s):
    plates(k,s,M,SHEET)
    for suf,sg in (("l",1),("r",-1)):
        if s!="500":
            stroke(k,"pocket-flap-"+suf,"thigh-"+suf,"K",M[2],"131,901,131,14 105,841,177,7",sg)
            stroke(k,"curl-"+suf,"head","K",M[1],"23,1716,069,14 42,1669,072,2",sg)
            if s!="200":
                stroke(k,"cap-rib-"+suf,"head","W",M[4],"-34,1787,054,7 6,1739,085,2",sg)
                stroke(k,"eye-"+suf,"head","K",M[0],"93,1672,049,8 75,1681,068,3",sg)
                stroke(k,"sleeve-quilt-"+suf,"arm-"+suf,"K",M[2],"57,1276,163,10 48,1257,241,4",sg)
                if s=="50":
                    stroke(k,"nubuck-seam-"+suf,"foot-"+suf,"W",M[7],"63,116,124,5 108,081,134,2",sg)
                    stroke(k,"mitten-seam-"+suf,"hand-"+suf,"W",M[5],"29,827,238,5 31,760,244,1",sg)
    for i,y in enumerate({"50":(1244,1332,1417),"100":(1251,1342,1424),"200":(1351,),"500":()}[s]):
        profile(k,"quilt-"+str(i),"torso","K","y",M[2],f"-4,{y},0,160,225 -4,{y+9},0,161,226",role="texture")
    if s in ("50","100"):
        profile(k,"scarf-stripe","neck","K","y",M[3],"-7,1531,0,115,123 -7,1545,0,115,123",role="texture")
        profile(k,"cap-cuff","head","L","y",M[4],"-8,1696,0,109,096 -8,1716,0,109,096",role="texture")
    if k.a and s!="500":
        h=k.lift[1]
        k.a.el("eye","head",P([(.049,1.682+h),(.095,1.677+h),(.073,1.666+h)]),"black",role="texture",z=.105)

def draw(a,s):
    figure(Kit("person-in-winter-coat",a,None),s)
def model(m,s):
    figure(Kit("person-in-winter-coat",None,m),s)
