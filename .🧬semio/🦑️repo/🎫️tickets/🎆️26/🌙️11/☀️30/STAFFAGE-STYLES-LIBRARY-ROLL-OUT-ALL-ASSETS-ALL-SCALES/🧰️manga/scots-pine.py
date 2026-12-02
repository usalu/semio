"""🖋️ A tall bare Scots pine shaft lifts irregular flat needle plates well above two dead branch stubs."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["pine-bark-lower","pine-bark-upper","pine-needles-sun","pine-needles-shade","pine-wood"]
NOTES=text(*["A tall bare Scots pine shaft lifts irregular flat needle plates well above two dead branch stubs.","Ein hoher freier Kiefernstamm trägt unregelmäßige flache Nadelpolster weit über zwei Aststummeln."])
DECISIONS=bilingual_decisions([["Crooked scaffold, dead stubs and ink chips in the lower bark.","Krummes Gerüst, tote Aststummel und Borkensplitter."],["Six flat needle tables above the bare shaft.","Sechs flache Nadelplatten über freiem Stamm."],["Five asymmetric lobes.","Fünf asymmetrische Polster."],["Four major plates and the top cushion.","Vier Hauptplatten mit Gipfelpolster."]],["A tall bare Scots pine shaft lifts irregular flat needle plates well above two dead branch stubs.","Ein hoher freier Kiefernstamm trägt unregelmäßige flache Nadelpolster weit über zwei Aststummeln."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/1.76 0 0,0,0,610,530 0,500,0,410,380
all shaft trunk-1 W y/1.86 0 0,360,0,440,400 0,7440,0,310,290
all column trunk-2 W y/1.78 1 0,7340,0,320,300 -100,13430,0,240,220
all neck trunk-3 K y/1.8 1 -100,13350,0,240,220 -70,17740,0,160,130
all crown-stem leader K y/1.76 1 -70,17450,0,165,140 -90,19100,0,115,100 -90,20720,0,47,45
all umbel pl-top W y/1.72 2 -100,19840,0,1580,1260 -130,20860,0,3100,2520 -280,21820,160,2110,1720 -380,22170,230,550,490
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    platespec=[("w3",-2.70,13.30,1.64,3.24,2.29),("e3",3.0,14.30,-1.93,3.11,2.01),("w1",-2.90,16.9,-1.89,3.03,2.05),("e1",3.10,17.90,1.99,3.01,1.94),("w2",-1.41,19.0,1.70,2.63,2.03),("e2",1.59,19.90,-1.98,2.58,1.75)]
    for tag,x,y,z,w,d in platespec:
        if s=="500" and tag in ("w2","e2"):continue
        if s=="200" and tag=="e2":continue
        a="limb-"+tag;b="pl-"+tag;px,py,pz=k.frames[a]["o"];bend=(x*.64,py+.12,z*.62)
        k.cone("arm-"+tag,a,"black",(px,py,pz),bend,.23,.13,z=(z*.65,x*.65,y),material=M[1])
        k.cone("elbow-"+tag,a,"black",bend,(x,y+.12,z),.14,.056,z=(z,x,y),material=M[1])
        h={"50":1.12,"100":1.22,"200":1.44,"500":1.67}[s]
        k.loft("soffit-"+tag,b,"black","y",[(x,y-.45,z,w*.27,d*.30),(x,y+.01,z,w,d),(x,y+.52,z,w*.79,d*.78)],e=1.6,z=(z+d,x+w,y+.52),material=M[3])
        k.loft("needles-"+tag,b,"white","y",[(x,y+.04,z,w*.983,d*.986),(x-.11,y+.52,z+.05,w*.89,d*.84),(x-.23,y+h,z+.13,w*.34,d*.39)],e=1.63,z=(z+d+.03,x+w+.03,y+h),material=M[2])
    if s!="500":
        for tag,x,y,z in [("w",-1.42,5.94,.37),("e",1.32,7.08,-.28)]:
            k.cone("stub-"+tag,"stub-"+tag,"black",(0,y-.38,0),(x,y,z),.15,.058,z=(z,x,y),material=M[4])
    if s=="50":
        for j in range(10):
            y=.69+j*.58;x=-.18 if j%2 else .12
            k.cone(f"bark-{j}","trunk-1","black",(x,y,.30),(x+.07,y+.32,.31),.038,.011,z=(.46,.46,7.45),material=M[0])
def draw(a,s):
    figure(Kit("scots-pine",a,None),s)
def model(m,s):
    figure(Kit("scots-pine",None,m),s)
