"""🌿 A fibrous tree fern crowned with two-rank, feather-cut fronds."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-28-study"
SLUG="tree-fern"
FRONDS=[("r1",2.50,3.98,-.055),("r2",-2.04,5.51,-.08),("l1",1.98,5.35,.17),("r3",2.38,4.43,-.16),("l2",-2.06,5.51,.072),("l3",2.49,3.98,.095),("r4",-.73,6.42,-.14),("l4",-.61,6.45,.16),("r5",2.31,5.02,-.08),("r6",-1.78,5.90,-.05),("l5",2.01,5.48,.15),("r7",1.20,6.19,-.17),("l6",-.93,6.25,.085),("l7",1.9,5.49,.03),("r8",-.80,6.30,-.10),("l8",.49,6.36,.14),("r9",1.01,5.85,-.06),("l9",-.75,6.03,.024)]

def feather(s,shown,pinnae,scars):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.054,100:.042,200:.029,500:.018}[s])
    f.stack("root-mantle","root-plate",[(0,0,.26,.23,4),(.19,.012,.22,.21,4),(.46,.005,.16,.15,4)],"brown-black","tree-fern-mantle",1)
    for k,lo,hi,x,r in [("trunk-1",.37,2.25,0,.164),("trunk-2",2.16,4.05,-.027,.149),("crown",3.99,4.33,-.032,.22)]:
        f.stack("fern-pillar-"+k,k,[(lo,x,r,r*.94,4),((lo+hi)*.5,x-.014,r*1.04,r,4),(hi,x+.006,r*.94,r*.89,4)],"burnt-orange-flat" if k!="crown" else "brown-black","tree-fern-mantle",1.35)
    for i,y in enumerate(scars):
        f.slab("old-stipe-base-"+str(i),"trunk-1" if y<2.2 else "trunk-2",[(-.10,y+.05),(-.04,y-.045),(.10,y+.035),(.064,y+.12),(-.018,y+.15)],.105,.149,"mustard-flat","tree-fern-mantle",1.48)
    for i in shown:
        tag,x,y,z=FRONDS[i];a="fr-"+tag+"a";b="fr-"+tag+"b";foot=f.rest[a]["o"];kn=f.rest[b]["o"]
        f.path("stipe-"+tag,a,[(*foot,.032),((foot[0]+kn[0])*.5,(foot[1]+kn[1])*.5+.066,(foot[2]+kn[2])*.5,.028),(*kn,.021)],"brown-black","tree-fern-stem",1.7,slender=True)
        f.path("rachis-"+tag,b,[(*kn,.023),((kn[0]+x)*.5,(kn[1]+y)*.5+.066,(kn[2]+z)*.5,.018),(x,y,z,.004)],"mustard-flat","tree-fern-stem",1.75,slender=True)
        for j,t in enumerate(pinnae):
            isbase=t<.5;origin=foot if isbase else kn;tip=kn if isbase else (x,y,z);u=(2*t)%1
            px,py,pz=[origin[n]*(1-u)+tip[n]*u for n in range(3)];width=.18+.19*(1-abs(t-.46)*1.71);sign=1 if tip[0]>=origin[0] else -1
            for k,side in enumerate((-1,1)):
                stations=[f.section(a if isbase else b,(px+sign*dx,py+dh,pz+side*width*reach),w,.009,3,(1,0,0),(0,1,0)) for reach,dx,dh,w in [(0,0,0,.018),(.25,.048,.045,.086),(.63,.122,.059,.074),(1,.19,.018,.004)]]
                f._loft(f"pinna-{tag}-{j}-{k}",a if isbase else b,stations,"teal-flat" if (i+j)%5 else "mustard-flat","tree-fern-frond",2+i*.037,"body",kit.VIEWS,True,{})
    for j,(tag,x,y,z) in enumerate([("r1",.37,2.22,-.13),("l1",-.86,2.35,.01),("l2",.40,2.24,.11),("r2",-.45,2.26,-.19),("l3",-.44,2.24,.19)]):
        a="df-"+tag+"a";b="df-"+tag+"b";foot=f.rest[a]["o"];kn=f.rest[b]["o"]
        f.path("dead-base-"+tag,a,[(*foot,.030),(*kn,.043)],"brown-black","dead-fern-frond",1.62,slender=True)
        f.path("dead-blade-"+tag,b,[(*kn,.043),((x+kn[0])*.5,(y+kn[1])*.5,z,.067),(x,y,z,.007)],"burnt-orange-flat","dead-fern-frond",1.66,slender=True)
    ch=decisions(("Tree fern with feather-cut fronds and a fibrous trunk.","Baumfarn mit gefiederten Wedeln und faserigem Stamm."),("Old fronds hang beneath the new umbrella of paired pinnae.","Alte Wedel hängen unter dem neuen Schirm paariger Fiedern."),(f"{len(shown)} fresh fronds with {len(pinnae)} pairs of pinnae each.",f"{len(shown)} frische Wedel mit je {len(pinnae)} Fiederpaaren."),("Individual pinnules are omitted.","Einzelne Fiederblättchen entfallen."))
    f.write(ch,ch,{"en":"Feather-cut tree fern with fallen brown fronds.","de":"Gefiederter Baumfarn mit hängenden braunen Altwedeln."} if s==50 else None)

if __name__=="__main__":
    feather(50,list(range(18)),[.16,.27,.39,.49,.59,.70,.81,.91],[.53,.81,1.10,1.41,1.72,2.02,2.34,2.67,2.99,3.31,3.63])
    feather(100,[0,1,2,3,4,5,6,7,8,9,10,11,12,14,15,17],[.20,.34,.47,.61,.75,.88],[.72,1.17,1.60,2.04,2.53,3.05,3.57])
    feather(200,[0,1,2,3,4,5,6,7,9,11,12,15],[.25,.43,.63,.84],[1.0,1.73,2.50,3.34])
    feather(500,[0,1,3,4,5,6,7,11,15],[.30,.53,.80],[1.47,2.93])
