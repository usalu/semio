"""🌺 Rhododendron with leathery leaf whorls and funnel-shaped trusses."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-25-study"
SLUG="rhododendron"
TIPS=[(.14,2.55,.10),(.88,2.12,.51),(.25,2.18,.95),(-.60,2.10,.85),(-.98,2.16,.17),(-.89,2.08,-.52),(-.26,2.15,-.96),(.51,2.11,-.88),(.97,2.17,-.26)]


def trusses(s,blooms,veins):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.044,100:.034,200:.024,500:.015}[s])
    f.stack("root-stool","root-plate",[(0,0,.187,.17,3),(.08,0,.23,.197,3),(.17,.011,.158,.144,3)],"brown-black","rhododendron-bark",1)
    for i,(x,y,z) in enumerate(TIPS):
        tag="s"+str(i);mid="f-"+tag+"-mid" if i else "f-s0-top";top="f-"+tag+"-top"
        if s==500:
            mid="f-s1-mid" if x>=0 else "f-s4-mid";top="f-s0-top" if i==0 else mid
        f.path("cane-"+tag,("root-plate" if s==500 else tag+"-a"),[(x*.105,.08,z*.105,.065),(x*.43,.54,z*.41,.05),(x*.74,1.29,z*.73,.039),(x,y,z,.021)],"brown-black","rhododendron-wood",1.3,slender=True)
        f.orb("leathery-whorl-"+tag,mid,(x*.91,y-.67,z*.92),(.77,.71,.76),"teal-flat","rhododendron-leaf-shade",2+i*.043,steps=12 if s<=100 else 8)
        f.orb("top-leaves-"+tag,top,(x,y-.13,z),(.53,.36,.53),"mustard-flat" if i%4==0 else "teal-flat","rhododendron-leaf-sun",2.4+i*.045,steps=8)
        f.orb("truss-centre-"+tag,top,(x,y+.135,z),(.256,.19,.244),"burnt-orange-flat","rhododendron-flower",2.91+i*.031,steps=8)
        for j,(u,v,dh) in enumerate(blooms):
            px=x+u;pz=z+v;h=y+.035+dh
            f.stack(f"bell-corolla-{i}-{j}",top,[(h,px,.042,.044,3),(h+.083,px,.081,.078,3),(h+.165,px+.011,.118,.10,3),(h+.214,px+.014,.132,.113,3),(h+.244,px+.015,.104,.09,3)],"burnt-orange-flat" if j%2==0 else "cream","rhododendron-flower",3+i*.038,zc=pz)
            if s<=100:
                f.orb(f"flower-throat-{i}-{j}",top,(px+.015,h+.237,pz),(.07,.013,.059),"mustard-flat","rhododendron-flower",3.01+i*.038,steps=8)
        for j,u in enumerate(veins):
            px=x*.91+u;py=y-.64
            f.slab(f"blade-print-{i}-{j}",mid,[(px-.12,py-.05),(px-.15,py+.025),(px-.08,py+.096),(px+.115,py+.158),(px+.136,py+.089),(px+.04,py+.001)],z*.92+.637,z*.92+.655,"mustard-flat","rhododendron-leaf-sun",2.93)
    ch=decisions(("Rhododendron with dark glossy whorls and rust-and-cream flower bells.","Rhododendron mit dunklen glänzenden Blattquirlen und rost- bis cremefarbenen Blütenglocken."),("Nine woody shoots carry separate terminal trusses.","Neun holzige Triebe tragen einzelne endständige Blütendolden."),(f"{len(blooms)} flower bells and {len(veins)} leaf prints per shoot.",f"{len(blooms)} Blütenglocken und {len(veins)} Blattdrucke je Trieb."),("Individual stamens are omitted.","Einzelne Staubblätter entfallen."))
    f.write(ch,ch,{"en":"Broad evergreen rhododendron with visible bell-shaped trusses.","de":"Breiter immergrüner Rhododendron mit glockigen Blütendolden."} if s==50 else None)


if __name__=="__main__":
    trusses(50,[(-.19,.12,.02),(.18,.09,.04),(.06,-.16,.07),(-.04,-.01,.243)],[-.21,.09,.24])
    trusses(100,[(-.18,.11,.015),(.16,.04,.05),(-.01,-.05,.239)],[-.14,.18])
    trusses(200,[(-.12,.11,.044),(.07,-.04,.238)],[.06])
    trusses(500,[(.013,.018,.235)],[])
