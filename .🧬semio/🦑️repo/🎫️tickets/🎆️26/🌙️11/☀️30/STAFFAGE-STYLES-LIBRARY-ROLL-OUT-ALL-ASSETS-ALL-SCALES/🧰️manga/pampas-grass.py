"""🖋️ Silvery tapered plumes lean above a fountain of strap leaves."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["pampas-blade","pampas-culm-mat","pampas-plume","pampas-culm"]
NOTES=text(*["Silvery tapered plumes lean above a fountain of strap leaves.","Silbrige zugespitzte Rispen neigen sich über einem Springbrunnen aus Bandblättern."])
DECISIONS=bilingual_decisions([["Eight plumes show serrated awns and slender rachises.","Acht Rispen zeigen gezähnte Grannen und schlanke Achsen."],["Six feather heads above the blades.","Sechs Federköpfe über den Blättern."],["Five feather silhouettes.","Fünf Federsilhouetten."],["Four broad heads and sweeping leaves.","Vier breite Köpfe und geschwungene Blätter."]],["Silvery tapered plumes lean above a fountain of strap leaves.","Silbrige zugespitzte Rispen neigen sich über einem Springbrunnen aus Bandblättern."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all stool root-plate K y/2 0 0,0,0,240,210 0,240,0,170,130 0,660,0,40,40
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    heads=[(1,.44,1.88,.27,.68,2.38,.42),(2,.13,2.02,-.24,.19,2.50,-.36),(3,-.13,2.02,.24,-.20,2.47,.38),(4,-.44,1.88,-.26,-.67,2.35,-.43),(5,.61,1.66,-.11,.88,2.12,-.19),(6,-.61,1.66,.11,-.88,2.13,.19),(7,.19,1.83,.62,.27,2.28,.92),(8,-.19,1.83,-.62,-.25,2.28,-.92)]
    keep={"50":(1,2,3,4,5,6,7,8),"100":(1,2,4,5,6,7),"200":(1,2,4,6,8),"500":(2,4,5,7)}[s]
    size={"50":.067,"100":.077,"200":.089,"500":.104}[s]
    for i,x,y,z,tx,ty,tz in heads:
        if i not in keep:continue
        px,py,pz=x*.47,y*.56,z*.46
        k.cone(f"stem-{i}",f"culm-{i}a","black",(.10*x,.10,.10*z),(px,py,pz),.024,.017,z=(pz,px,py),material=M[3])
        k.cone(f"shaft-{i}",f"culm-{i}b","black",(px,py,pz),(x,y,z),.018,.011,z=(z,x,y),material=M[1])
        b=f"plume-{i}"
        k.loft(f"feather-{i}",b,"white","y",[(x,y,z,.014,.013),(x*.73+tx*.27,y*.73+ty*.27,z*.73+tz*.27,size,size*.8),(x*.46+tx*.54,y*.46+ty*.54,z*.46+tz*.54,size*1.1,size*.9),(tx,ty,tz,.004,.004)],e=1.6,z=(max(z,tz)+size,max(x,tx)+size,ty),material=M[2])
        if s=="50":
            for j in (1,2,3,4):
                t=.12*j;cx=x+(tx-x)*t;cy=y+(ty-y)*t;cz=z+(tz-z)*t
                k.cone(f"awn-{i}-{j}",b,"black",(cx,cy,cz+size*.6),(cx+size*(1 if j%2 else -1),cy+.10,cz+size*.75),.007,.001,z=(max(z,tz)+size+.01,max(x,tx)+size+.01,ty+.01),material=M[2])
    blades=[("l1",-1.10,.15,.13,.68),("r1",1.10,.16,-.13,.72),("l2",-.84,.19,-.71,.86),("r2",.84,.22,.71,.88),("l3",-.37,.23,.99,.94),("r3",.39,.20,-1.0,.97)]
    for tag,x,y,z,h in blades:
        count={"50":5,"100":4,"200":3,"500":2}[s]
        for j in range(count):
            frac=1-j*.118;tx=x*frac-z*j*.036;tz=z*frac+x*j*.036;peak=h+j*.053
            b="bl-"+tag+"b";w={"50":.034,"100":.040,"200":.051,"500":.070}[s]
            axis="x" if abs(tx)>abs(tz) else "z";a=0 if axis=="x" else 2
            line=[(tx*.08,.05,tz*.08,w*.5,w*.5),(tx*.35,peak*.79,tz*.35,w,w),(tx*.59,peak,tz*.59,w,w*.65),(tx*.79,peak*.71,tz*.79,w*.66,w*.4),(tx,y+j*.046,tz,.002,.003)]
            k.loft(f"blade-{tag}-{j}",b,"black" if j%2==0 else "white",axis,sorted(line,key=lambda v:v[a]),e=1.45,z=(max(0,tz)+w,max(0,tx)+w,peak),material=M[0])
def draw(a,s):
    figure(Kit("pampas-grass",a,None),s)
def model(m,s):
    figure(Kit("pampas-grass",None,m),s)
