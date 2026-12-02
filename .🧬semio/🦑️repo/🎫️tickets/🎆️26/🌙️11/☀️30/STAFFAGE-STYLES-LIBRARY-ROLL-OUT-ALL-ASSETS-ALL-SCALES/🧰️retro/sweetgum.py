"""⭐ Pyramidal sweetgum with five-pointed crimson and ochre leaves."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-27-study"
SLUG="sweetgum"
BOUGHS=[(4.20,5.88,.98,.96,1.10),(-3.31,6.63,2.44,.89,1.19),(1.27,7.43,-3.75,1.23,.89),(1.95,8.33,3.09,1.11,.86),(-2.85,9.47,-1.27,1.16,1.07),(2.57,10.25,-1.24,1.10,1.02),(-1.10,11.19,2.16,1.01,1.08),(-.71,11.99,-1.88,.97,1.01),(1.29,12.70,.89,.92,.89),(-1.15,13.48,.37,.87,.82),(.50,14.20,-.65,.78,.74),(.06,15.52,.58,.67,.67)]
STAR=[(0,.62),(.14,.20),(.55,.35),(.29,.001),(.54,-.22),(.16,-.19),(.03,-.57),(-.08,-.24),(-.47,-.37),(-.26,-.04),(-.56,.14),(-.18,.18)]

def stars(s,stamps,lit,tiers):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.17,100:.14,200:.10,500:.065}[s])
    f.stack("flared-foot","root-plate",[(0,0,.42,.36,4),(.28,.025,.32,.28,4),(.57,.011,.26,.23,4)],"brown-black","sweetgum-bark",1)
    for k,lo,hi,r in [("trunk",.47,3.66,.28),("leader-1",3.57,7.04,.23),("leader-2",6.96,10.56,.18),("leader-3",10.47,14.04,.14),("leader-4",13.95,17.1,.105)]:
        f.stack("shaft-"+k,k,[(lo,0,r,r*.94,4),((lo+hi)*.5,.04,r*.89,r*.85,4),(hi,.008,r*.74,r*.70,4)],"brown-black" if k=="trunk" else "burnt-orange-flat","sweetgum-bark",1.3)
    for i,(x,y,z,rx,rz) in enumerate(BOUGHS,1):
        a="limb-"+str(i);b=a+"-2";leaf=b if s==500 and i<10 else "fol-"+a;base=f.rest[a]["o"];end=f.rest[b]["o"]
        f.path("lower-"+a,a,[(*base,.14),(*end,.093)],"brown-black","sweetgum-wood",1.55,slender=True)
        f.path("terminal-"+a,b,[(*end,.102),(x,y,z,.049)],"burnt-orange-flat","sweetgum-bark-young",1.65,slender=True)
        for tag,frac,wide,height in [("inner",.61,1.44,1.26),("outer",1,1,1.08)]:
            px=x*frac;pz=z*frac;cy=y-(1-frac)*1.5
            f.stack("foliage-"+tag+"-"+a,leaf,[(cy-height,px-.04,.24*rx,.27*rz,3),(cy-.44*height,px-.033,.86*rx*wide,.82*rz*wide,3),(cy+.05*height,px,rx*wide,rz*wide,3),(cy+.62*height,px+.03,.73*rx*wide,.72*rz*wide,3),(cy+height,px+.05,.21*rx,.19*rz,3)],"burnt-orange-flat" if (i%3!=0 and tag=="outer") else "mustard-flat" if i%2 else "teal-flat","sweetgum-leaf-sun",2+i*.05,zc=pz)
        if i in stamps:
            px=x-.13*rx;pz=z+.85*rz
            f.slab("star-leaf-"+a,leaf,[(px+u*.82,y+.10+v*.82) for u,v in STAR],pz-.030,pz+.031,"cream" if i in lit else "mustard-flat","sweetgum-leaf-sun",3.1)
    for j,(cy,rx,rz,ry) in enumerate(tiers):
        k="leader-1" if cy<7 else "leader-2" if cy<10.5 else "leader-3" if cy<14 else "leader-4"
        f.orb("central-tuft-"+str(j),k,(0,cy,0),(rx,ry,rz),"teal-flat" if j%2==0 else "burnt-orange-flat","sweetgum-leaf-shade",2.32,steps=12 if s<=100 else 8)
    ch=decisions(("Pyramidal sweetgum with five-pointed autumn leaves.","Pyramidenförmiger Amberbaum mit fünfzackigen Herbstblättern."),("Twelve sloping boughs shorten toward a small terminal tuft.","Zwölf schräge Äste verkürzen sich bis zum kleinen Endschopf."),(f"{len(stamps)} star leaf prints across {len(tiers)} interior crown tiers.",f"{len(stamps)} Sternblattdrucke über {len(tiers)} inneren Kronenstufen."),("The fine corky twigs are omitted.","Die feinen korkigen Zweige entfallen."))
    f.write(ch,ch,{"en":"Autumn sweetgum with star-leaf relief.","de":"Herbstlicher Amberbaum mit Sternblattrelief."} if s==50 else None)

if __name__=="__main__":
    stars(50,list(range(1,13)),[2,5,8,11],[(5.92,2.51,2.07,1.82),(8.44,2.31,2.13,1.93),(11.18,1.75,1.61,1.68),(13.48,1.35,1.24,1.65),(15.46,1.07,.92,1.47),(16.93,.74,.66,1.05)])
    stars(100,[1,2,3,5,6,8,9,11],[2,8],[(6.13,2.54,2.05,2.0),(8.99,2.28,2.01,2.02),(11.93,1.71,1.52,2.00),(14.64,1.22,1.14,1.65),(16.78,.76,.70,1.21)])
    stars(200,[1,3,5,8,11],[3],[(6.54,2.59,2.18,2.27),(9.90,2.02,1.86,2.14),(13.23,1.44,1.32,2.06),(16.36,.90,.82,1.62)])
    stars(500,[2,6,10],[],[(6.73,2.55,2.11,2.42),(10.46,1.97,1.78,2.35),(13.77,1.40,1.28,2.04),(16.46,.86,.79,1.51)])
