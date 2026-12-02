"""🖋️ A straight tulip-tree bole lifts horizontal leaf cups in a tall tapered crown."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["tulip-bark","tulip-bark-young","tulip-leaf-sun","tulip-leaf-shade","tulip-wood"]
NOTES=text(*["A straight tulip-tree bole lifts horizontal leaf cups in a tall tapered crown.","Ein gerader Tulpenbaumstamm trägt waagerechte Laubschalen in einer hohen schmalen Krone."])
DECISIONS=bilingual_decisions([["Seventeen branches with notched leaf crowns.","Siebzehn Äste mit gekerbten Laubkronen."],["Thirteen rising foliage cups.","Dreizehn aufsteigende Laubschalen."],["Eight tiered cups.","Acht gestaffelte Schalen."],["Four wide limbs below a tapered high crown.","Vier breite Äste unter einer hohen spitzen Krone."]],["A straight tulip-tree bole lifts horizontal leaf cups in a tall tapered crown.","Ein gerader Tulpenbaumstamm trägt waagerechte Laubschalen in einer hohen schmalen Krone."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all basal root-plate K y/1.76 0 0,0,0,810,744 0,620,0,535,506
all shaft trunk W y/1.86 0 0,490,0,558,516 30,7040,0,410,387
all spine-a ld1 K y/1.72 1 30,6910,0,418,395 40,13100,0,305,290
all spine-b ld2 W y/1.82 1 40,12930,0,317,295 20,19080,0,228,215
all spine-c ld3 K y/1.74 1 20,18910,0,235,222 20,24580,0,145,138
all spine-d ld4 W y/1.72 1 20,24430,0,153,146 50,28450,0,61,59
all cap fol-top W y/1.65 2 50,27360,0,780,840 60,28730,0,1370,1330 20,29860,40,690,710 -40,30310,70,80,70
500 cone ld2 W y/1.73 2 160,8300,0,2450,2420 40,13020,-200,5390,5230 -100,19500,130,4820,4570 20,25600,60,2430,2610 0,28800,0,510,580
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    clusters=[(1,3.81,8.55,1.37,3.10,2.69),(2,-3.99,10.17,1.71,2.60,2.71),(3,1.96,11.61,-4.13,2.83,2.59),(4,1.48,13.23,4.41,2.82,2.71),(5,-3.90,14.58,-2.28,2.67,2.59),(6,4.39,15.83,-1,2.52,2.58),(7,-2.47,17.18,3.58,2.48,2.59),(8,-.55,18.48,-4.15,2.48,2.53),(9,3.10,19.76,2.57,2.38,2.41),(10,-3.70,20.97,.20,2.30,2.34),(11,2.47,22.34,-2.44,2.09,2.13),(12,-.09,23.61,3.18,1.93,2.08),(13,-1.79,24.77,-2.16,1.84,1.92),(14,2.46,25.89,.30,1.69,1.78),(15,-1.61,27.14,1.14,1.45,1.47),(16,.37,27.86,-1.60,1.25,1.24),(17,.67,28.54,1.10,1.01,1.05)]
    keep={"50":range(1,18),"100":(1,2,3,4,5,6,7,9,10,12,14,15,17),"200":(1,2,3,4,6,9,12,15),"500":(1,2,3,4)}[s]
    for i,x,y,z,w,d in clusters:
        if i not in keep:continue
        a=f"l{i}-a";b=f"l{i}-b";f=f"fol-l{i}";o=tuple(k.frames[a]["o"]);joint=tuple(k.frames[b]["o"])
        k.cone(f"bough-{i}",a,"black",o,joint,.30,.15,z=(joint[2],joint[0],joint[1]),material=M[0])
        k.cone(f"elbow-{i}",b,"black",joint,(x,y+.5,z),.16,.06,z=(z,x,y+.50),material=M[1])
        h={"50":1.55,"100":1.73,"200":2.04,"500":2.45}[s]*(.69 if i>13 else 1)
        k.loft(f"cup-{i}",f,"white" if i%4!=3 else "black","y",[(x,y-.35,z,w*.20,d*.23),(x,y+.28,z,w*.73,d*.70),(x,y+h*.68,z,w,d),(x-.05,y+h,z+.06,w*.70,d*.68)],e=1.6,z=(z+d,x+w,y+h),material=M[2 if i%4!=3 else 3])
        if s=="50":
            for j,side in enumerate((-1,1)):
                k.loft(f"horn-{i}-{j}",f,"white","y",[(x+side*w*.38,y+h*.70,z,w*.37,d*.53),(x+side*w*.55,y+h,z,w*.32,d*.42),(x+side*w*.70,y+h+.28,z+.04,w*.065,d*.08)],e=1.46,z=(z+d+.01,x+w+.01,y+h+.28),material=M[2])
def draw(a,s):
    figure(Kit("tulip-tree",a,None),s)
def model(m,s):
    figure(Kit("tulip-tree",None,m),s)
