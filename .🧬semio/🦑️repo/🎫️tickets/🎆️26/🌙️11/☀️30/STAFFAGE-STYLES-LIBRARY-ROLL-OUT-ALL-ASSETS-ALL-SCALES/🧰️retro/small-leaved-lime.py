"""💚 Small-leaved lime with a tapered heart-shaped crown and basal suckers."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-26-study"
SLUG="small-leaved-lime"
TIERS=[("w1",-2.79,3.38,.30,1.71,1.55),("e1",2.74,3.71,-.09,1.67,1.56),("n1",.64,4,2.65,1.51,1.72),("s1",-.22,4.16,-2.74,1.53,1.67),("a1",2.66,4.97,1.43,1.58,1.55),("b1",-2.80,5.17,-1.11,1.65,1.50),("w2",-1.87,5.85,1.90,1.74,1.69),("e2",1.78,6.12,-1.89,1.68,1.65),("n2",1.46,6.50,1.99,1.58,1.66),("s2",-2.02,6.80,-1.49,1.65,1.61),("a2",2.17,7.35,-.69,1.55,1.53),("b2",-2.13,7.51,.87,1.62,1.58),("w3",-2.37,8.18,-.74,1.39,1.47),("e3",2.30,8.54,.52,1.41,1.49),("n3",-.20,9.03,2.15,1.38,1.44),("s3",-.12,9.39,-2.11,1.42,1.44),("a3",1.42,9.71,-1.55,1.34,1.37),("b3",-1.25,9.87,1.64,1.32,1.36),("w4",-1.28,10.23,1.44,1.29,1.28),("e4",1.19,10.59,-1.48,1.23,1.22),("n4",1.35,10.94,1.18,1.18,1.28),("s4",-1.31,11.20,-1.06,1.19,1.22),("w5",-1.40,11.93,.13,1.04,1.09),("e5",1.45,12.19,-.12,1,1.03),("n5",.09,12.42,1.30,1.02,1.04),("s5",-.01,12.68,-1.25,1.01,1.03)]
HEART=[(-.36,.16),(-.32,.31),(-.15,.36),(-.015,.26),(.105,.32),(.28,.28),(.34,.16),(.30,.017),(.03,-.39),(-.25,-.11)]

def cordata(s,marks,bracts,suckers):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.15,100:.12,200:.09,500:.057}[s])
    f.stack("root-flare","root-plate",[(0,0,.39,.33,4),(.15,.01,.32,.29,4),(.44,0,.23,.22,4)],"brown-black","lime-bark",1)
    for bone,base,top,rad in [("trunk",.32,2.64,.24),("ld1",2.57,5.26,.205),("ld2",5.17,8.06,.17),("ld3",7.96,10.67,.132),("ld4",10.54,12.75,.10)]:
        f.stack("shaft-"+bone,bone,[(base,.004,rad,rad*.94,4),((top+base)*.5,-.043,.90*rad,.86*rad,4),(top,.031,.78*rad,.75*rad,4)],"brown-black","lime-bark",1.35)
    for i,(tag,x,y,z,rx,rz) in enumerate(TIERS):
        bone="l"+tag+"a";leaf="fol-"+tag;foot=f.rest[bone]["o"]
        f.path("limb-"+tag,bone,[(*foot,.118),(x*.60,(foot[1]+y)*.50-.09,z*.60,.085),(x,y,z,.048)],"burnt-orange-flat","lime-bark-young",1.7,slender=True)
        h=1.68 if i<12 else 1.33
        f.stack("heart-crown-"+tag,leaf,[(y-.73*h,x-.05,.24*rx,.24*rz,3),(y-.38*h,x-.03,.81*rx,.78*rz,3),(y+.04*h,x,rx,rz,3),(y+.53*h,x+.09,.81*rx,.82*rz,3),(y+.78*h,x+.08,.28*rx,.24*rz,3)],"teal-flat" if i%4!=1 else "mustard-flat","lime-leaf-shade",2+i*.037,zc=z)
        if i in marks:
            px=x-.13*rx;pz=z+.80*rz
            f.slab("cordate-leaf-"+tag,leaf,[(px+u,y+.19+v) for u,v in HEART],pz-.035,pz+.035,"mustard-flat","lime-leaf-sun",3.3)
        if i in bracts:
            px=x+.32*rx;pz=z+.67*rz
            f.slab("winged-bract-"+tag,leaf,[(px-.08,y-.17),(px+.01,y+.18),(px+.19,y+.40),(px+.14,y+.14),(px+.04,y-.14)],pz-.025,pz+.025,"cream","lime-leaf-sun",3.33)
    f.stack("summit","fol-top",[(11.79,0,.82,.78,3),(12.48,-.02,1.24,1.19,3),(13.30,.04,1.21,1.16,3),(14.04,.02,.68,.64,3),(14.39,.025,.13,.12,3)],"teal-flat","lime-leaf-sun",2.95)
    for tag,x,y,z in [("e",.21,.98,-.05),("w",-.21,.93,.04)]:
        f.path("basal-shoot-"+tag,"epi-"+tag,[(0,.3,0,.048),(x,y,z,.029)],"burnt-orange-flat","lime-twig",1.55,slender=True)
        for j,h in enumerate(suckers):
            f.orb(f"sucker-leaf-{tag}-{j}","fol-epi-"+tag,(x,y+h,z),(.23,.18,.19),"mustard-flat","lime-leaf-epicormic",1.58,steps=8)
    ch=decisions(("Small-leaved lime with heart-shaped leaves and pale hanging bracts.","Winterlinde mit herzförmigen Blättern und hellen hängenden Hochblättern."),("Five branch tiers narrow to a pointed summit above basal suckers.","Fünf Aststufen verjüngen sich über Stockausschlägen zu einer spitzen Krone."),(f"{len(marks)} heart prints and {len(bracts)} bracts.",f"{len(marks)} Herzblattdrucke und {len(bracts)} Hochblätter."),("The fine vein network is omitted.","Das feine Adernetz entfällt."))
    f.write(ch,ch,{"en":"Tiered lime crown with heart prints and pale bracts.","de":"Gestufte Lindenkrone mit Herzblattdrucken und hellen Hochblättern."} if s==50 else None)

if __name__=="__main__":
    cordata(50,list(range(26)),[0,2,4,6,8,10,12,14,16,18,20,22,24],[-.18,.06,.24])
    cordata(100,[0,1,2,4,6,8,10,12,14,16,18,20,22,24],[0,4,8,12,16,20,24],[-.09,.16])
    cordata(200,[0,3,6,9,12,15,18,21,24],[1,8,15,22],[.04])
    cordata(500,[1,7,13,19,24],[],[.05])
