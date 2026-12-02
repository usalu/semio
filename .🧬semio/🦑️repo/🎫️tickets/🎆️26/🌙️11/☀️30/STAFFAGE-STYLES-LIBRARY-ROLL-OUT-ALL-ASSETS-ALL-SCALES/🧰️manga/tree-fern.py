"""🖋️ Feathered fronds arch above a fibrous trunk and a hanging skirt of old fronds."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["tree-fern-mantle","tree-fern-frond","dead-fern-frond","tree-fern-stem"]
NOTES=text(*["Feathered fronds arch above a fibrous trunk and a hanging skirt of old fronds.","Gefiederte Wedel wölben sich über Faserstamm und hängendem Altwedelkranz."])
DECISIONS=bilingual_decisions([["Sixteen sprays with paired pinnae.","Sechzehn Wedel mit paarigen Fiedern."],["Twelve open sprays.","Zwölf offene Wedel."],["Eight strong arched fronds.","Acht kräftige gebogene Wedel."],["Five feather silhouettes.","Fünf gefiederte Silhouetten."]],["Feathered fronds arch above a fibrous trunk and a hanging skirt of old fronds.","Gefiederte Wedel wölben sich über Faserstamm und hängendem Altwedelkranz."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/2 0 0,0,0,270,240 0,400,0,200,190
all bole trunk-1 W y/1.82 0 0,300,0,215,196 0,2250,0,180,167
all mantle trunk-2 K y/1.75 0 0,2140,0,185,173 -30,4000,0,245,232
all bud crown W y/1.55 1 -32,3920,0,180,175 -21,4610,15,170,140 30,5310,41,95,89 73,5705,61,14,13
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    tips=[("r1",2.52,3.98,-.03),("r2",-2.06,5.51,-.11),("l1",1.99,5.36,.19),("r3",2.39,4.46,-.17),("l2",-2.07,5.53,.06),("l3",2.50,3.98,.08),("r4",-.73,6.43,-.16),("l4",-.62,6.46,.16),("r5",2.32,5.01,-.08),("r6",-1.79,5.90,-.04),("l5",2.02,5.48,.14),("r7",1.21,6.20,-.17),("l6",-.93,6.27,.08),("l7",1.90,5.50,.01),("r8",-.80,6.31,-.095),("l8",.49,6.38,.13)]
    count={"50":16,"100":13,"200":10,"500":8}[s];pairs={"50":7,"100":5,"200":4,"500":3}[s]
    for tag,tx,ty,tz in tips[:count]:
        a="fr-"+tag+"a";b="fr-"+tag+"b";o=tuple(k.frames[a]["o"]);mx,my,mz=k.frames[b]["o"]
        k.cone("shaft-"+tag,a,"black",o,(mx,my,mz),.048,.030,z=(mz+.06,mx+.06,my+.10),material=M[3])
        k.cone("rachis-"+tag,b,"black",(mx,my,mz),(tx,ty,tz),.033,.004,z=(tz+.09,tx+.09,ty+.10),material=M[1])
        for j in range(pairs):
            t=.09+j*.81/max(pairs-1,1);cx=mx+(tx-mx)*t;cy=my+(ty-my)*t;cz=mz+(tz-mz)*t
            for l,sign in enumerate((-1,1)):
                w=(.333+.032*(1-t))*(1-.59*t)*sign
                k.cone(f"pinna-{tag}-{j}-{l}",b,"white" if l else "black",(cx,cy,cz),(cx+(tx-mx)*.092,cy+(ty-my)*.10-.045,cz+w),.047 if s=="50" else .053,.003,z=(cz+w+.05,cx+.06,cy+.11),material=M[1])
    for tag,x,z in [("r1",.39,-.27),("l1",-.44,.04),("l2",.33,.29),("r2",-.22,-.38),("l3",-.15,.42)]:
        k.cone("skirt-"+tag,"df-"+tag+"a","black",(.30*x,3.96,.30*z),(x,2.76,z),.086,.008,z=(z+.09,x+.09,3.96),material=M[2])
def draw(a,s):
    figure(Kit("tree-fern",a,None),s)
def model(m,s):
    figure(Kit("tree-fern",None,m),s)
