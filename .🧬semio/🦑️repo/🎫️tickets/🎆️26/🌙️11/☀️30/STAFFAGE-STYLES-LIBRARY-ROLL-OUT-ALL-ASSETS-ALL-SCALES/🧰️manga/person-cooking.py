"""🖋️ Loose white fleece, rolled sleeves and a dark chignon above a glass hob, brushed pot and wooden spoon."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["Loose white fleece, rolled sleeves and a dark chignon above a glass hob, brushed pot and wooden spoon.","Weißes Fleece mit hochgerollten Ärmeln und dunkler Dutt über Glaskochfeld, Stahltopf und Holzlöffel."])
DECISIONS=bilingual_decisions([["Loose white fleece, rolled sleeves and a dark chignon above a glass hob, brushed pot and wooden spoon.","Weißes Fleece mit hochgerollten Ärmeln und dunkler Dutt über Glaskochfeld, Stahltopf und Holzlöffel."],["A dark hob frame, white pot rim and bright water crescent.","Dunkler Kochfeldrahmen, weißer Topfrand und heller Wasserreflex."],["Steel pot with one black rim over the pale cabinet.","Stahltopf mit einem schwarzen Rand auf hellem Unterschrank."],["The spoon and hob remain distinct against the white cabinet.","Löffel und Kochfeld heben sich vom weißen Unterschrank ab."]],["Counter height 0.90 m, pot diameter 0.22 m.","Arbeitsplatte 0,90 m hoch, Topfdurchmesser 0,22 m."],["Control lettering and cabinet hinges.","Bedruckte Bedienelemente und Schrankscharniere."])
VOLUME_DECISIONS=DECISIONS

M=("skin","hair","fleece-sweatshirt","denim","canvas-sneaker","laminate-chipboard","glass-ceramic","stainless-steel-pot","beech-wood","water")
BODY="""
50 fleece torso W y 2 -12,869,0,124,145 -13,904,0,128,149 -8,1047,0,113,139 -9,1242,0,122,154 -10,1358,0,119,157 -13,1445,0,71,103
100 fleece torso W y 2 -12,870,0,126,148 -9,1057,0,114,141 -9,1342,0,122,157 -13,1446,0,72,104
200 fleece torso W y 2 -13,869,0,128,149 -8,1091,0,114,143 -9,1372,0,121,158 -13,1446,0,74,104
500 fleece torso W y 2 -13,868,0,129,150 -8,1340,0,123,158 -13,1447,0,75,105
all hip pelvis K y 3 -6,812,0,101,135 -6,911,0,113,142
all neck neck W y 0 -12,1427,0,53,49 7,1557,0,045,041
all cheek head W y 0 39,1495,0,30,30 28,1531,0,62,055 17,1599,0,082,072 8,1670,0,068,062
50 crown head K y 1 -18,1586,0,61,064 -15,1628,0,085,077 -11,1681,0,076,073 -19,1719,0,037,033
100 crown head K y 1 -19,1585,0,063,064 -13,1646,0,084,078 -20,1719,0,040,034
200 crown head K y 1 -19,1585,0,066,065 -13,1652,0,085,079 -20,1722,0,040,035
500 crown head K y 1 -18,1587,0,067,066 -14,1658,0,086,080 -20,1724,0,041,036
all bun head K y 1 -105,1579,0,029,026 -128,1618,0,043,046 -113,1656,0,037,040 -100,1672,0,017,018
all upper-sleeve arm-* W y 2 0,1081,155,053,051 -2,1230,158,066,057 -1,1375,157,068,060 -4,1419,151,051,046
all rolled-fleece forearm-* L y 2 2,966,155,048,045 -3,1024,156,053,047 -3,1101,155,051,048
all bare-forearm forearm-* W y 0 2,836,157,031,027 7,919,157,037,032 1,982,155,043,038
all palms hand-* W y 0 5,682,156,027,020 6,739,157,037,025 1,849,155,032,024
all jeans thigh-* D y 3 2,477,088,058,053 7,556,088,065,058 -6,783,088,084,070 -4,916,086,087,075
all slim-calf shank-* K y 3 1,093,088,041,037 -7,278,088,057,047 3,501,088,059,054
all canvas-heel foot-* W x 4 -61,045,088,045,041 5,050,088,050,048 127,029,088,029,045
all toe toe-* W x 4 109,030,088,029,044 160,031,088,031,046 198,024,088,020,031
all base counter W y/16 5 550,0,0,280,280 550,079,0,280,280
all carcass counter W y/16 5 550,079,0,294,294 550,878,0,294,294
all hob counter K y/16 6 550,878,0,300,300 550,903,0,300,300
50 pot pot W y/2 7 440,905,-140,087,087 440,917,-140,099,099 440,1008,-140,108,108 440,1020,-140,110,110
100 pot pot W y/2 7 440,905,-140,089,089 440,929,-140,103,103 440,1020,-140,110,110
200 pot pot W y/2 7 440,905,-140,090,090 440,1020,-140,110,110
500 pot pot W y/2 7 440,905,-140,092,092 440,1020,-140,110,110
50/100/200 water pot K y/2 9 440,1018,-140,101,101 440,1021,-140,102,102
50/100 cupboard-edge counter K y 5 260,094,0,005,006 260,857,0,005,006
50/100/200 pull counter K z 5 250,817,-178,009,011 250,817,-037,009,011
50/100 pot-grip pot K z 7 440,995,-279,026,011 440,995,-240,026,011
50/100 pot-grip-far pot K z 7 440,995,-039,026,011 440,995,-002,026,011
"""
def figure(k,s):
    plates(k,s,M,BODY)
    stroke(k,"spoon-stem","spoon","D",M[8],"50,788,-129,7 -151,644,-129,8")
    profile(k,"spoon-bowl","spoon","W","x",M[8],"-174,625,-129,009,012 -157,635,-129,015,024 -140,650,-129,009,017")
    for suf,sg in (("l",1),("r",-1)):
        stroke(k,"bang-"+suf,"head","K",M[1],"19,1649,58,18 58,1577,68,1",sg)
        if s!="500":
            stroke(k,"rolled-crease-"+suf,"forearm-"+suf,"K",M[2],"35,985,128,8 29,978,190,3",sg)
            if s!="200":
                stroke(k,"brow-"+suf,"head","K",M[0],"93,1592,42,8 76,1603,64,3",sg)
                stroke(k,"thumb-"+suf,"hand-"+suf,"W",M[0],"25,821,153,16 54,764,151,9",sg)
                if s=="50":
                    stroke(k,"bun-lock-"+suf,"head","W",M[1],"-149,1623,26,6 -119,1651,28,2",sg)
                    stroke(k,"denim-fold-"+suf,"thigh-"+suf,"K",M[3],"58,532,110,9 37,500,130,1",sg)
    if s in ("50","100"):
        stroke(k,"water-flash","pot","W",M[9],"386,1023,-178,6 418,1023,-208,3")
        stroke(k,"pot-gloss","pot","L",M[7],"361,938,-201,8 365,1001,-219,4")
    if s=="50":
        stroke(k,"hood-cord","torso","K",M[2],"60,1426,39,5 108,1325,36,3")
        stroke(k,"hob-glint","counter","W",M[6],"765,905,231,5 823,905,172,1")
    if k.a and s!="500":
        h=k.lift[1]
        k.a.el("eye","head",P([(.05,1.608+h),(.085,1.60+h),(.071,1.592+h)]),"black",role="texture",z=.102)

def draw(a,s):
    figure(Kit("person-cooking",a,None),s)
def model(m,s):
    figure(Kit("person-cooking",None,m),s)
