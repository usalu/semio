"""🌻 Three nodding sunflower heads with radiating ligules and seed discs."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-27-study"
SLUG="sunflower"
FACES=[(.199,2.329,.22,.21),(-.270,2.157,-.085,.196),(.105,2.04,-.295,.185)]
LEAVES=[(.35,.34,.06),(.47,-.30,.16),(.61,.11,-.33),(.76,-.07,.38),(.91,.40,-.03),(1.04,-.32,-.13),(1.18,.06,.33),(1.31,.27,-.11),(1.46,-.20,.20),(1.62,-.13,-.26),(1.79,.24,.14),(1.94,-.14,.11)]

def garden(s,rays,leaves,seeds):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.026,100:.020,200:.015,500:.0095}[s])
    f.stack("soil-hill","root-plate",[(.002,0,.26,.25,3),(.030,0,.317,.312,3),(.071,.004,.244,.24,3),(.09,.008,.15,.145,3)],"brown-black","sunflower-soil",1)
    for i,(x,y,z,rad) in enumerate(FACES,1):
        a=f"stem-{i}a";b=f"stem-{i}b";head=f"head-{i}";foot=f.rest[a]["o"];kn=f.rest[b]["o"]
        f.path("lower-stalk-"+str(i),a,[(*foot,.025),((foot[0]+kn[0])*.5,.70,(foot[2]+kn[2])*.5,.019),(*kn,.016)],"teal-flat","sunflower-stem",1.3,slender=True)
        f.path("upper-stalk-"+str(i),b,[(*kn,.017),(x-.04,y-.17,z,.013),(x,y,z,.011)],"mustard-flat","sunflower-stem",1.55,slender=True)
        for j in leaves:
            base,dx,dz=LEAVES[j];base=base*y/2.329;px=foot[0]+(x-foot[0])*base/y;pz=foot[2]+(z-foot[2])*base/y
            if i==2: dx,dz=-.96*dx,-.93*dz
            if i==3: dx,dz=-.87*dz,.81*dx
            if i==2 and j==4:dx=-.385
            if i==3 and j==2:dz=-.325
            length=math.hypot(dx,dz);side=(-dz/length,0,dx/length)
            stations=[]
            for t,dh,w in [(0,0,.007),(.26,.061,.018),(.43,.11,.067),(.61,.13,.099),(.82,.10,.077),(1,.024,.003)]:
                stations.append(f.section(a if base<kn[1] else b,(px+dx*t,base+dh,pz+dz*t),w,.010 if t<.96 else .002,3,side,(0,1,0)))
            f._loft(f"heart-blade-{i}-{j}",a if base<kn[1] else b,stations,"teal-flat" if j%3!=1 else "mustard-flat","sunflower-leaf",1.71+j*.025,"body",kit.VIEWS,True,{})
        u=f.rest[head]["u"];v=f.rest[head]["v"];w=f.rest[head]["w"]
        def local(a,b,c):
            return tuple((x,y,z)[k]+u[k]*a+v[k]*b+w[k]*c for k in range(3))
        f.turned("seed-disc-"+str(i),head,[(-.022,0),(-.020,.093),(.011,.114),(.038,.107),(.054,.066),(.060,0)],"brown-black","sunflower-disc",3+i*.06)
        for j in range(rays):
            t=2*math.pi*j/rays+i*.163;dr=tuple(v[k]*math.cos(t)+w[k]*math.sin(t) for k in range(3));tangent=tuple(-v[k]*math.sin(t)+w[k]*math.cos(t) for k in range(3));sec=[]
            for rr,ax,span in [(.084,0,.015),(.130,.003,.032),(.173,.009,.038),(rad,.017,.007)]:
                sec.append(f.section(head,local(ax,rr*math.cos(t),rr*math.sin(t)),span,.008,3,tangent,u))
            f._loft(f"gold-ray-{i}-{j}",head,sec,"mustard-flat" if j%4 else "burnt-orange-flat","sunflower-ray",2.75+i*.06,"body",kit.VIEWS,True,{})
        for j,(dv,dw) in enumerate(seeds):
            f.orb(f"seed-print-{i}-{j}",head,local(.055,dv,dw),(.012,.012,.012),"cream","sunflower-disc",3.1+i*.06,steps=8)
    ch=decisions(("Three sunflowers with tilted seed discs and golden ray florets.","Drei Sonnenblumen mit geneigten Samenscheiben und goldenen Zungenblüten."),("Alternate heart leaves climb stalks of three different heights.","Wechselständige Herzblätter steigen an drei verschieden hohen Stielen empor."),(f"{rays} ray florets and {len(seeds)} seed marks per head.",f"{rays} Zungenblüten und {len(seeds)} Samenmarken je Kopf."),("The fine stem hairs are omitted.","Die feinen Stängelhaare entfallen."))
    f.write(ch,ch,{"en":"Three sunflowers with printed seed faces.","de":"Drei Sonnenblumen mit gedruckten Samenscheiben."} if s==50 else None)

if __name__=="__main__":
    garden(50,17,list(range(12)),[(0,0),(.04,.02),(-.03,.04),(.01,-.05),(-.05,-.02),(.06,-.035)])
    garden(100,14,[0,1,2,3,4,5,6,7,8,9,10],[(0,0),(.04,.025),(-.035,.035),(.01,-.045)])
    garden(200,11,[0,2,3,4,5,7,9,10],[(.024,.018),(-.025,-.022)])
    garden(500,8,[0,2,3,4,5,7,10],[])
