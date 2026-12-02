"""🖋️ Pleated fan blades radiate above the shaggy upper trunk of a windmill palm."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["hemp-palm-fibre","hemp-palm-leaf","dead-palm-leaf","hemp-palm-stem"]
NOTES=text(*["Pleated fan blades radiate above the shaggy upper trunk of a windmill palm.","Gefaltete Fächerblätter strahlen über dem zottigen oberen Stamm einer Hanfpalme aus."])
DECISIONS=bilingual_decisions([["Fan fingers and overlapping fibre collars.","Fächerfinger und überlappende Faserkragen."],["Twelve fans on individually bound petioles.","Zwölf Fächer auf einzeln gebundenen Stielen."],["Eight fans with four strong folds.","Acht Fächer mit vier kräftigen Falten."],["Five fan silhouettes.","Fünf Fächersilhouetten."]],["Pleated fan blades radiate above the shaggy upper trunk of a windmill palm.","Gefaltete Fächerblätter strahlen über dem zottigen oberen Stamm einer Hanfpalme aus."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all basal root-plate K y/1.76 0 0,0,0,270,240 0,330,0,207,193
all lower stem-1 W y/1.82 0 0,230,0,214,199 0,2540,0,182,175
all middle stem-2 W y/1.8 0 0,2450,0,191,180 -20,4740,0,164,159
all shag stem-3 K y/1.7 0 -20,4630,0,177,170 -20,6010,0,241,224 -20,6410,0,190,181
all spear crown W y/1.5 1 -20,6250,0,95,84 -10,7340,50,123,105 21,7806,75,10,9
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    fans=[("r1",1.39,6.03,-.031),("r2",-1.46,6.45,-.076),("l1",1.17,5.75,.143),("r3",1.215,5.82,-.135),("l2",-1.46,6.51,.056),("l3",1.466,6.72,.049),("r4",-1.05,7.49,-.125),("l4",-.81,7.64,.135),("r5",1.44,6.84,-.074),("r6",-1.40,7.07,-.025),("l5",1.35,6.99,.112),("r7",.305,7.93,-.119),("l6",-.77,7.82,.081),("l7",1.20,7.40,.001),("r8",-.77,7.82,-.082),("l8",.289,7.93,.12),("r10",-.074,8.0,-.087)]
    keep={"50":range(17),"100":(0,1,2,3,4,5,6,7,8,10,11,15,16),"200":(0,1,2,3,4,5,7,11,16),"500":(0,1,2,3,4,5,11,16)}[s];fingers={"50":7,"100":5,"200":4,"500":3}[s]
    for i,(tag,x,y,z) in enumerate(fans):
        if i not in keep:continue
        a="lf-"+tag+"a";b="lf-"+tag+"b";o=tuple(k.frames[a]["o"]);mx,my,mz=k.frames[b]["o"]
        k.cone("stipe-"+tag,a,"black",o,(mx,my,mz),.035,.021,z=(mz+.04,mx+.04,my+.04),material=M[3])
        for j in range(fingers):
            f=(j/(fingers-1)-.5)*2;cf=1-.30*abs(f);tx=mx+(x-mx)*cf;ty=my+(y-my)*cf;tz=z+f*.497
            k.cone(f"fold-{i}-{j}",b,"white" if j%2 else "black",(mx,my,mz),(tx,ty,tz),.051 if s=="50" else .067,.003,z=(tz+.06,tx+.06,ty+.06),material=M[1])
    for tag,x,z in [("r1",.06,-.34),("l1",-.34,.22),("r2",.33,-.09),("r3",-.37,-.13),("l2",.22,.31)]:
        k.cone("dead-"+tag,"dl-"+tag+"a","black",(.10*x,6.19,.10*z),(x,5.25,z),.087,.015,z=(z+.09,x+.09,6.2),material=M[2])
    if s in ("50","100"):
        for j in range(10 if s=="50" else 5):
            cy=.61+j*(.50 if s=="50" else 1);k.cone(f"fibre-{j}","stem-2","black",(-.13,cy,.13),(.13,cy+.18,.13),.022,.008,z=(.25,.25,6.3),material=M[0])
def draw(a,s):
    figure(Kit("windmill-palm",a,None),s)
def model(m,s):
    figure(Kit("windmill-palm",None,m),s)
