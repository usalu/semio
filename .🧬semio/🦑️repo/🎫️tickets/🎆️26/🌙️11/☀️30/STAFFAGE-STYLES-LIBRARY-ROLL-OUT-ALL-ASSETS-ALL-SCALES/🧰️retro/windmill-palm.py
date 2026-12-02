"""🌴 Windmill palm with pleated fan leaves and a fibre-wrapped trunk."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-28-study"
SLUG="windmill-palm"
FANS=[("r1",1.38,6.03,-.035),("r2",-1.43,6.45,-.08),("l1",1.16,5.75,.14),("r3",1.22,5.83,-.14),("l2",-1.43,6.51,.06),("l3",1.45,6.72,.05),("r4",-1.05,7.47,-.12),("l4",-.80,7.63,.14),("r5",1.42,6.83,-.07),("r6",-1.39,7.07,-.03),("l5",1.34,6.99,.11),("r7",.31,7.92,-.12),("l6",-.77,7.81,.08),("l7",1.20,7.40,.01),("r8",-.77,7.80,-.08),("l8",.29,7.92,.12),("r9",.42,7.92,-.07),("l9",-.52,7.94,.01),("l10",.54,7.88,.05),("r10",-.07,7.99,-.09)]

def mill(s,shown,pleats,meshbands):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.070,100:.056,200:.040,500:.025}[s])
    f.stack("basal-boot","root-plate",[(0,0,.224,.205,4),(.16,.014,.19,.177,4),(.35,.008,.163,.154,4)],"brown-black","hemp-palm-fibre",1)
    for k,lo,hi,r in [("stem-1",.29,2.54,.169),("stem-2",2.46,4.75,.155),("stem-3",4.66,6.34,.144),("crown",6.26,6.53,.215)]:
        f.stack("fibre-column-"+k,k,[(lo,0,r,r*.91,4),((lo+hi)*.5,-.029,r*1.04,r,4),(hi,-.022,r*.97,r*.94,4)],"brown-black" if k=="crown" else "burnt-orange-flat","hemp-palm-fibre",1.3)
    for i,y in enumerate(meshbands):
        b="stem-1" if y<2.5 else "stem-2" if y<4.7 else "stem-3"
        f.slab("cross-fibre-"+str(i),b,[(-.16,y+.14),(-.15,y+.21),(.13,y+.015),(.12,y-.055)],.092,.15,"mustard-flat","hemp-palm-fibre",1.45)
    for i in shown:
        tag,x,y,z=FANS[i];a="lf-"+tag+"a";b="lf-"+tag+"b";origin=f.rest[a]["o"];kn=f.rest[b]["o"];dx=x-kn[0];dy=y-kn[1]
        f.path("fan-stalk-"+tag,a,[(*origin,.029),((origin[0]+kn[0])*.5,(origin[1]+kn[1])*.5+.021,origin[2],.024),(*kn,.021)],"mustard-flat","hemp-palm-stem",1.65,slender=True)
        for j,t in enumerate(pleats):
            width=.50 if i<9 else .39;reach=1-.31*abs(t);end=(kn[0]+dx*reach,kn[1]+dy*reach-.071*t*t,z+width*t)
            across=(-dy,dx,0);sections=[]
            for u,dh,half in [(0,0,.008),(.31,.041,.045),(.64,.051,.056),(.91,.03,.036),(1,0,.003)]:
                span=half if len(pleats)>5 else 1.64*half
                sections.append(f.section(b,(kn[0]+(end[0]-kn[0])*u,kn[1]+(end[1]-kn[1])*u+(0 if tag in ["l9","r10"] else dh),kn[2]+(end[2]-kn[2])*u),span,.010,3,(0,0,1),across))
            f._loft(f"fan-segment-{tag}-{j}",b,sections,"mustard-flat" if (i+j)%5==0 else "teal-flat","hemp-palm-leaf",2.02+i*.045,"body",kit.VIEWS,True,{})
    for j,(tag,x,h,z) in enumerate([("r1",.06,5.09,-.13),("l1",-.43,5.15,.09),("r2",.34,5.11,-.03),("r3",-.52,5.18,-.04),("l2",.23,5.10,.10)]):
        a="dl-"+tag+"a";b="dl-"+tag+"b";foot=f.rest[a]["o"];kn=f.rest[b]["o"]
        f.path("dead-petiole-"+tag,a,[(*foot,.027),(*kn,.035)],"brown-black","hemp-palm-stem",1.55,slender=True)
        f.path("folded-skirt-"+tag,b,[(*kn,.038),((kn[0]+x)*.5,(kn[1]+h)*.5,z,.091),(x,h,z,.008)],"burnt-orange-flat","dead-palm-leaf",1.62,slender=True)
    ch=decisions(("Windmill palm with palmate leaves and a coarse fibre-wrapped trunk.","Hanfpalme mit handförmigen Blättern und grob faserigem Stamm."),("Pleated fans spread above a skirt of folded dead leaves.","Gefaltete Fächer stehen über einem Rock aus hängendem Totlaub."),(f"{len(shown)} fresh fans with {len(pleats)} blade segments each.",f"{len(shown)} frische Fächer mit je {len(pleats)} Blattsegmenten."),("Fine marginal fibres are omitted.","Feine Randfasern entfallen."))
    f.write(ch,ch,{"en":"Windmill palm with segmented fans and crosshatched fibre.","de":"Hanfpalme mit segmentierten Fächern und schräg gezeichneten Fasern."} if s==50 else None)

if __name__=="__main__":
    mill(50,list(range(20)),[-1,-.72,-.44,-.16,.12,.40,.70,1],[.55,.91,1.28,1.64,2,2.36,2.73,3.10,3.47,3.84,4.21,4.59,4.96,5.33,5.72])
    mill(100,[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,17,19],[-1,-.62,-.23,.16,.55,1],[.73,1.29,1.84,2.4,2.96,3.52,4.08,4.65,5.22,5.78])
    mill(200,[0,1,2,3,4,5,6,7,9,11,12,15,17,19],[-1,-.45,.08,.56,1],[1.02,1.92,2.83,3.75,4.67,5.58])
    mill(500,[0,1,2,3,4,5,7,11,15,19],[-1,0,1],[1.48,3.16,4.88])
