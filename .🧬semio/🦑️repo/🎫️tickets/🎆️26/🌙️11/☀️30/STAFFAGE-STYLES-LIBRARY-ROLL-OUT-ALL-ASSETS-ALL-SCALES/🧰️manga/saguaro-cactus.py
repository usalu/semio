"""🖋️ Five elbowed arms rise along a tall, vertically pleated saguaro column."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["saguaro-stem","saguaro-wood","saguaro-bark","saguaro-areole-wool"]
NOTES=text(*["Five elbowed arms rise along a tall, vertically pleated saguaro column.","Fünf geknickte Arme steigen neben der hohen längsgerippten Saguaro-Säule auf."])
DECISIONS=bilingual_decisions([["Pleats and woolly areoles along the tall ribs.","Falten und wollige Areolen an hohen Rippen."],["Three broad ribs and five elbowed arms.","Drei breite Rippen und fünf geknickte Arme."],["Two strong ribs and simplified elbows.","Zwei kräftige Rippen und vereinfachte Knicke."],["Smooth central pillar and four arm silhouettes.","Glatte Mittelsäule mit vier Armsilhouetten."]],["Five elbowed arms rise along a tall, vertically pleated saguaro column.","Fünf geknickte Arme steigen neben der hohen längsgerippten Saguaro-Säule auf."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all stem trunk-1 W y/2 0 0,0,0,240,230 0,720,0,320,300 0,3040,0,340,330
all mid trunk-2 W y/2 0 0,2950,0,340,330 0,6030,0,320,310
all high trunk-3 W y/2 0 0,5970,0,320,310 0,8650,0,290,280
all head crown W y/2 0 0,8570,0,290,280 0,9710,0,240,230 0,9940,0,150,145 0,10000,0,52,49
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    elbows=[(1,.75,3.83,.35,.76,6.45,.36,.18),(2,-.78,4.39,.41,-.79,7.23,.42,.174),(3,.16,4.97,-.75,.17,7.36,-.76,.165),(4,.02,5.91,.70,.02,7.95,.71,.16),(5,-.48,6.74,-.41,-.5,8.39,-.42,.14)]
    for i,x,y,z,tx,ty,tz,w in elbows:
        if s=="500" and i==5:continue
        tag=f"arm-{i}-";nodes=[tuple(k.frames[tag+c]["o"]) for c in "abcdef"]
        if s in ("200","500"):segments=[(0,2),(2,5)]
        elif s=="100":segments=[(0,2),(2,4),(4,5)]
        else:segments=[(0,1),(1,2),(2,3),(3,4),(4,5)]
        for a,b in segments:
            k.cone(f"crook-{i}-{a}",tag+"abcdef"[a],"white",nodes[a],nodes[b],w,w,z=(max(z,0)+w,max(x,0)+w,y),material=M[0],role="body")
        k.loft(f"finger-{i}",tag+"f","white","y",[(x,y-.08,z,w,w),(tx,ty-.26,tz,w,w),(tx,ty-.068,tz,w*.76,w*.76),(tx,ty,tz,w*.26,w*.26)],e=1.94,z=(z+w,x+w,ty),material=M[0])
        if s in ("50","100"):
            k.cone(f"groove-{i}",tag+"f","black",(x-w*.44,y+.08,z+w*.90),(tx-w*.42,ty-.12,tz+w*.90),.021,.009,z=(z+w+.02,x+w+.02,ty+.01),material=M[0])
    ribs={"50":[(-.23,.20),(-.10,.30),(.065,.31),(.20,.24)],"100":[(-.19,.25),(-.03,.319),(.18,.25)],"200":[(-.17,.26),(.10,.30)],"500":[(-.10,.30)]}
    for j,(x,z) in enumerate(ribs[s]):
        k.cone(f"rib-{j}","trunk-2","black",(x*.73,.28,z*.76),(x*.87,9.66,z*.71),.022 if s=="50" else .029,.01,z=(.36,.35,9.95),material=M[2])
        if s=="50":
            for h in range(1,13):
                k.cone(f"wool-{j}-{h}","trunk-2","white",(x,h*.68,z+.012),(x+.019,h*.68+.033,z+.018),.019,.008,z=(.38,.38,9.97),material=M[3])
def draw(a,s):
    figure(Kit("saguaro-cactus",a,None),s)
def model(m,s):
    figure(Kit("saguaro-cactus",None,m),s)
