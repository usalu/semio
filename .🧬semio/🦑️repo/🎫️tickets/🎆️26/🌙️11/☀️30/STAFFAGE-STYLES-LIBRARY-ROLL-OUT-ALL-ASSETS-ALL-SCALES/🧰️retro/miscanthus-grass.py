"""🌾 Miscanthus tussock with six arched leaf fans and four feathery plumes."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-23-study"
SLUG="miscanthus-grass"
FANS=[("l1",(-.14,.05,.02),(-.57,.30,.08),(-1.06,.22,.11)),("l2",(-.10,.05,-.09),(-.42,.50,-.35),(-.80,.41,-.73)),("l3",(-.05,.05,.13),(-.21,.63,.43),(-.49,.47,.89)),("r1",(.14,.05,-.02),(.57,.30,-.08),(1.06,.22,-.11)),("r2",(.10,.05,.09),(.42,.50,.35),(.80,.41,.73)),("r3",(.05,.05,-.13),(.21,.63,-.43),(.49,.47,-.89))]
CULMS=[((.07,.05,.03),(.41,.90,.13),(.67,1.28,.23),(.86,1.58,.29)),((.02,.05,-.06),(.13,.96,-.28),(.23,1.40,-.44),(.33,1.74,-.55)),((-.02,.05,.06),(-.13,.96,.30),(-.23,1.40,.47),(-.32,1.75,.58)),((-.07,.05,-.03),(-.41,.90,-.13),(-.67,1.28,-.22),(-.86,1.59,-.29))]


def silvergrass(s,offsets,barbs):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.023,100:.019,200:.014,500:.009}[s])
    f.stack("root-cushion","root-plate",[(0,0,.172,.143,3),(.04,0,.198,.16,3),(.095,0,.151,.122,3)],"brown-black","miscanthus-culm-mat",1)
    for i,(tag,base,kn,tip) in enumerate(FANS):
        for j,dy in enumerate(offsets):
            a=tuple(v if n!=1 else v+dy for n,v in enumerate(kn));b=tuple(v if n!=1 else v+dy*.43 for n,v in enumerate(tip));mat="mustard-flat" if (i+j)%4==0 else "teal-flat"
            f.path(f"blade-rise-{tag}-{j}","bl-"+tag+"a",[(*base,.013),((base[0]+a[0])*.5,(base[1]+a[1])*.5+.057,(base[2]+a[2])*.5,.020),(*a,.018)],mat,"miscanthus-blade",1.5+i*.06,slender=True)
            f.path(f"drooping-blade-{tag}-{j}","bl-"+tag+("a" if s==200 else "b"),[(*a,.018),((a[0]+b[0])*.5,a[1]+.064,(a[2]+b[2])*.5,.015),(*b,.002)],mat,"miscanthus-blade",1.52+i*.06,slender=True)
    for i,(base,kn,head,tip) in enumerate(CULMS,1):
        k=str(i);x,y,z=head;u,v,w=tip
        f.path("culm-base-"+k,"culm-"+k+"a",[(*base,.015),(*kn,.010)],"mustard-flat","miscanthus-culm",2.0,slender=True)
        f.path("culm-upper-"+k,"culm-"+k+"b",[(*kn,.011),(*head,.008)],"mustard-flat","miscanthus-culm",2.1,slender=True)
        f.path("panicle-shaft-"+k,"plume-"+k,[(*head,.012),((x+u)*.5,(y+v)*.5,(z+w)*.5,.018),(*tip,.004)],"burnt-orange-flat","miscanthus-plume",2.25,slender=True)
        for j,t in enumerate(barbs):
            px=x+(u-x)*t;py=y+(v-y)*t;pz=z+(w-z)*t
            for sign in (-1,1):
                f.path(f"silky-awn-{i}-{j}-{int(sign>0)}","plume-"+k,[(px,py,pz,.007),(px+sign*.044,py+.033,pz+sign*.012,.010),(px+sign*.067,py+.068,pz+sign*.02,.002)],"cream" if j%2 else "mustard-flat","miscanthus-plume",2.4+j*.008,slender=True)
    ch=decisions(("Miscanthus grass with fountain blades and pale feathered panicles.","Chinaschilf mit fontänenartigen Halmen und hellen Federrispen."),("Four arched culms rise from a broad six-part tussock.","Vier überhängende Halme steigen aus einem sechsteiligen Horst auf."),(f"{len(offsets)} blades per fan and {len(barbs)} pairs of awns per head.",f"{len(offsets)} Blätter je Fächer und {len(barbs)} Grannenpaare je Kopf."),("Microscopic hairs are omitted.","Mikroskopische Haare entfallen."))
    f.write(ch,ch,{"en":"Silvergrass with a broad tussock and four silky plumes.","de":"Chinaschilf mit breitem Horst und vier seidigen Rispen."} if s==50 else None)


if __name__=="__main__":
    silvergrass(50,[-.10,-.04,.02,.085,.15],[.06,.19,.32,.45,.58,.72,.84])
    silvergrass(100,[-.08,-.012,.07,.14],[.10,.27,.43,.60,.78])
    silvergrass(200,[-.045,.047,.135],[.12,.34,.57,.79])
    silvergrass(500,[-.012,.094],[.19,.47,.71])
