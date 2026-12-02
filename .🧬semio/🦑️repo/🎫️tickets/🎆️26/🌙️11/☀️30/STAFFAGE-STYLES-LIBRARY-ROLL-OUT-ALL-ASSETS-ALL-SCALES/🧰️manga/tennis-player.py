"""🖋️ A black oval racket swings past a white polo and dark shorts. Its open throat stays visible through the forehand."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
M=["skin","hair","cotton-clothing","nylon-clothing","leather-shoe","racket-composite","string-polyamide","grip-tape"]
NOTES=text(*["A black oval racket swings past a white polo and dark shorts. Its open throat stays visible through the forehand.","Ein schwarzer ovaler Schläger schwingt vor weißem Polo und dunklen Shorts. Sein offenes Herz bleibt in der Vorhand sichtbar."])
DECISIONS=bilingual_decisions([["Seven cross strings, three mains and a shaded polo fold.","Sieben Quer- und drei Längssaiten sowie eine Polofalte."],["Five cross strings and a simpler oval rim.","Fünf Quersaiten und ein vereinfachter ovaler Rahmen."],["Three bold crosses stretch across the frame.","Drei Querzüge überspannen den Rahmen."],["Two cross strings, one main and the open throat.","Zwei Querzüge, ein Längszug und das offene Schlägerherz."]],["A black oval racket swings past a white polo and dark shorts. Its open throat stays visible through the forehand.","Ein schwarzer ovaler Schläger schwingt vor weißem Polo und dunklen Shorts. Sein offenes Herz bleibt in der Vorhand sichtbar."],["Fine material grain and individual stitches.","Feine Materialkörnung und einzelne Stiche."])
VOLUME_DECISIONS=DECISIONS
BODY="""
all hips pelvis K y 3 -8,-113,0,105,135 -7,-10,0,115,142 -8,98,0,102,134
all waist torso W y 2 -26,-32,0,108,136 -31,109,0,105,129 -32,298,0,108,132
50 polo chest W y 2 -32,215,0,108,133 -30,308,0,119,143 -18,417,0,127,150 -16,494,0,111,153 -26,568,0,65,84
100 polo chest W y 2 -32,216,0,109,134 -25,356,0,124,145 -16,498,0,111,153 -26,568,0,66,85
200 polo chest W y 2 -32,216,0,110,135 -18,439,0,126,150 -26,569,0,67,86
500 polo chest W y 2 -32,217,0,111,135 -18,451,0,126,151 -26,569,0,68,87
all collar chest K y 2 -28,534,0,68,68 -29,568,0,56,59
all neck neck W y 0 -29,549,0,49,43 -43,676,0,46,41
all cheek head W y 0 -8,624,0,27,30 -24,672,0,64,58 -40,746,0,75,69 -47,792,0,64,60
all crop head K y 1 -76,672,0,40,58 -70,731,0,58,71 -49,794,0,73,68 -54,830,0,27,33
all sweatband head W y 3 -48,754,0,80,74 -50,780,0,80,74
all sleeve upper-arm-* W y 2 -2,374,167,48,44 -3,453,167,54,49 -1,498,167,58,51
all arm upper-arm-* W y 0 -2,175,167,41,37 -3,278,167,47,40 -1,386,167,49,43
all forearm forearm-* W y 0 0,-78,167,28,23 1,70,167,42,33 -2,198,167,42,36
all palm hand-* W y 0 5,-162,167,26,17 4,-121,167,37,24 0,-65,167,29,21
all fingers fingers-* W y 0 4,-224,165,18,14 4,-165,165,26,17
all shorts thigh-* K y 3 -2,-186,86,67,57 -7,-93,86,79,64 -7,11,86,82,69
all thigh thigh-* W y 0 2,-434,86,52,45 -3,-298,86,63,53 -6,-177,86,69,57
all shin shank-* W y 0 2,-846,86,32,28 -8,-589,86,53,45 1,-415,86,52,46
all shoe foot-* W x 4 -60,-877,86,42,41 -2,-867,86,52,44 123,-890,86,29,41
all toe toe-* W x 4 113,-892,86,27,40 169,-890,86,29,43 208,-901,86,16,29
"""
def figure(k,s):
    plates(k,s,M,BODY)
    k.cone("grip","racket","black",(-.06,0,0),(.126,0,0),.015,.014,local=True,z=(.24,.74,1.43),role="body",material=M[7])
    ring={"50":[(.227,0),(.244,.063),(.289,.105),(.362,.126),(.445,.129),(.526,.109),(.591,.066),(.615,0)],"100":[(.227,0),(.251,.07),(.314,.115),(.432,.129),(.531,.107),(.594,.061),(.615,0)],"200":[(.226,0),(.257,.077),(.333,.121),(.446,.13),(.55,.101),(.615,0)],"500":[(.226,0),(.263,.082),(.354,.125),(.466,.13),(.555,.097),(.615,0)]}[s]
    for tag,sg in (("l",1),("r",-1)):
        k.cone("throat"+tag,"racket","black",(.117,0,0),(.275,sg*.092,0),.011,.009,local=True,z=(.24,.74,1.44),role="body",material=M[5])
        for i,((x,y),(xx,yy)) in enumerate(zip(ring,ring[1:])):
            k.cone(f"rim-{tag}-{i}","racket","black",(x,sg*y,0),(xx,sg*yy,0),.008,.008,local=True,z=(.24,.74,1.44),role="body",material=M[5])
        stroke(k,"spike"+tag,"head","K",M[1],"-31,795,56,13 -1,747,65,1",sg)
        if s!="500":
            stroke(k,"eye"+tag,"head","K",M[0],"32,735,34,8 12,746,57,2",sg)
    cords={"50":[(.287,.096),(.331,.114),(.378,.122),(.427,.123),(.475,.117),(.525,.1),(.57,.074)],"100":[(.3,.102),(.358,.117),(.427,.123),(.496,.112),(.552,.084)],"200":[(.318,.107),(.426,.123),(.539,.095)],"500":[(.356,.114),(.494,.109)]}[s]
    for i,(x,h) in enumerate(cords):
        k.cone("cross-"+str(i),"racket","black",(x,-h,0),(x,h,0),.002,.002,local=True,z=(.24,.74,1.44),material=M[6])
    for i,(y,x,xx) in enumerate(((0,.233,.61),(.052,.251,.59),(-.052,.251,.59)) if s!="500" else ((0,.233,.61),)):
        k.cone("main-"+str(i),"racket","black",(x,y,0),(xx,y,0),.002,.002,local=True,z=(.24,.74,1.44),material=M[6])
    if s in ("50","100"):
        stroke(k,"polo-seam","chest","L",M[2],"66,478,107,9 80,436,91,2")
    if s=="50":
        stroke(k,"sweatband-edge","head","K",M[3],"9,764,37,3 -4,767,57,2")
def draw(a,s):
    figure(Kit("tennis-player",a,None),s)
def model(m,s):
    figure(Kit("tennis-player",None,m),s)