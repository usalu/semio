"""🍂 Spreading red oak with deeply cut russet leaves."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-25-study"
SLUG="red-oak"
FANS=[(5.78,4.42,1.54,3.54,3.3,2.52),(-4.67,4.62,3.94,3.2,3.65,2.45),(-1.54,5.13,-5.83,3.33,3.76,2.7),(1.82,6.44,5.57,3.37,3.5,2.55),(-5.58,7.40,-2.03,3.45,3.55,2.86),(4.53,8.70,-3.54,3.31,3.47,2.83),(-1.59,10.03,4.85,3.48,3.31,2.6),(-3.04,11.89,-3.87,3.2,3.2,2.8),(4.52,13.22,0,3.17,3.1,2.65),(-4,14.62,1.08,3.01,2.94,2.44),(1.32,15.88,-3.55,2.91,2.78,2.31),(1.91,17.22,2.41,2.71,2.43,2.30),(-2.37,18.31,-.78,2.4,2.45,2.18),(1.71,19.02,-.99,2.05,2.13,2.05)]
LEAF=[(-.10,-.72),(.04,-.48),(-.28,-.35),(-.46,-.05),(-.18,-.16),(-.49,.31),(-.17,.16),(-.23,.54),(-.05,.34),(.17,.79),(.23,.36),(.44,.55),(.32,.20),(.58,.36),(.39,.02),(.59,.04),(.30,-.24),(.08,-.43),(-.035,-.72)]

def canopy(s,prints,shoulders,steps):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.24,100:.20,200:.15,500:.095}[s])
    f.stack("buttress","root-plate",[(0,0,.68,.57,4),(.28,.01,.46,.43,4),(.62,.018,.37,.34,4)],"brown-black","red-oak-bark",1)
    f.stack("bole","trunk",[(.41,.016,.39,.36,4),(1.85,-.03,.34,.31,4),(3.49,.029,.28,.27,4)],"brown-black","red-oak-bark",1.3)
    for k,a,b,r in [("ld1",3.38,8.43,.30),("ld2",8.37,13.05,.238),("ld3",12.97,17.25,.17)]:
        f.stack("leader-"+k,k,[(a,.012,r,r*.94,4),((a+b)*.5,-.05,r*.87,r*.84,4),(b,.03,r*.59,r*.55,4)],"burnt-orange-flat","red-oak-bark-young",1.4)
    for i,(x,y,z,rx,rz,h) in enumerate(FANS,1):
        limb="l"+str(i);a=limb+"-a";b=limb+"-b";leaf="fol-"+limb if s<=100 else b
        base=f.rest[a]["o"];elbow=f.rest[b]["o"]
        f.path("bough-"+limb,a,[(*base,.26 if i<8 else .18),(*elbow,.145)],"brown-black","red-oak-wood",1.5,slender=True)
        f.path("end-"+limb,b,[(*elbow,.156),(x,y,z,.075)],"burnt-orange-flat","red-oak-bark-young",1.6,slender=True)
        f.orb("broad-fan-"+limb,leaf,(x,y,z),(rx,h,rz),"burnt-orange-flat" if i%4!=2 else "mustard-flat","red-oak-leaf-sun",2+i*.05,steps=steps)
        if i in shoulders:
            f.orb("underleaf-"+limb,leaf,(x-.19*rx,y-.17*h,z+.24*rz),(.71*rx,.69*h,.65*rz),"teal-flat","red-oak-leaf-shade",2.01+i*.05,steps=8)
        if i in prints:
            for j,(u,v) in enumerate([(-.31,.78),(.3,.72)] if s==50 else [(.03,.81)]):
                px=x+u*rx;pz=z+v*rz
                f.slab(f"bristle-leaf-{i}-{j}",leaf,[(px+t,y+.13*h+w) for t,w in LEAF],pz-.06,pz+.06,"cream" if i%3==0 else "mustard-flat","red-oak-leaf-sun",3.2)
    ch=decisions(("Red oak with pointed bristle lobes and fourteen spreading boughs.","Roteiche mit spitz gelappten Blättern und vierzehn ausladenden Ästen."),("Russet and ochre fans rise from a dark flared trunk.","Rost- und ockerfarbene Kronenfächer stehen über einem dunklen Stammfuß."),(f"{len(prints)} fans carry cut-leaf prints.",f"{len(prints)} Fächer tragen ausgeschnittene Blattmotive."),("Acorns and fine twigs are omitted.","Eicheln und feine Zweige entfallen."))
    f.write(ch,ch,{"en":"Broad autumn crown with pointed leaf relief.","de":"Breite Herbstkrone mit spitzem Blattrelief."} if s==50 else None)

if __name__=="__main__":
    canopy(50,[1,2,3,4,5,6,7,8,9,10,11,12,13,14],[1,2,3,4,6,7,8,9,10,12,13],12)
    canopy(100,[1,2,4,5,7,9,11,13],[1,2,3,4,6,8,10,12],12)
    canopy(200,[1,4,7,10,13],[2,4,7,10],8)
    canopy(500,[],[2,7],8)
