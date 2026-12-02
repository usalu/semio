"""🫒 Ancient olive with a folded trunk, low silver-green clouds and black olives."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-24-study"
SLUG="olive-tree"
ARMS=[("w1",1.37,(-1.72,2.82,-.27),(-3.23,3.14,-.51),(-2.61,3.23,-.42),(1.49,1.10,1.94)),("e1",1.41,(1.87,2.87,.30),(3.37,3.19,.53),(2.62,3.31,.41),(1.43,1.14,1.97)),("w2",1.89,(-1.22,4.18,.92),(-2.05,5.01,1.54),(-1.89,4.88,1.43),(1.65,1.17,2.41)),("e2",2.08,(1.18,4.52,-.90),(1.97,5.39,-1.49),(1.78,5.14,-1.32),(1.63,1.18,2.53))]


def orchard(s,olives,leaves):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.106,100:.083,200:.061,500:.045}[s])
    f.stack("buttress","root-plate",[(0,-.015,.605,.47,3),(.18,.02,.51,.40,3),(.37,-.055,.42,.33,3)],"brown-black","olive-bark",1)
    f.stack("gnarled-trunk","trunk",[(.26,-.063,.44,.33,3),(.53,-.115,.35,.29,3),(.87,.014,.29,.26,3),(1.15,.095,.35,.28,3),(1.47,.012,.39,.33,3)],"burnt-orange-flat","olive-bark",1.3)
    f.path("twisted-bark","trunk",[(-.22,.19,.28,.117),(-.28,.6,.21,.103),(-.08,.94,.22,.077),(.10,1.18,.21,.079),(.15,1.42,.24,.059)],"brown-black","olive-bark",1.45,slender=True)
    f.path("heart-stem","ld",[(0,1.37,0,.24),(-.15,2.14,-.06,.20),(-.02,3.55,0,.14)],"brown-black","olive-wood",1.53,slender=True)
    f.path("rising-stub","ld" if s==500 else "ld-b",[(-.02,3.48,0,.143),(-.04,4.76,.04,.074)],"burnt-orange-flat","olive-bark-young",1.57,slender=True)
    for i,(tag,h,kn,tip,cloud,r) in enumerate(ARMS):
        x,y,z=cloud;rx,ry,rz=r;xa,ya,za=kn;b="ld" if s==500 else "fol-"+tag
        f.path("crooked-arm-"+tag,"ld" if s==500 else "sc-"+tag+"a",[(.01,h,0,.192),(.40*xa,h+.28*(ya-h),za*.32,.156),(*kn,.125)],"brown-black","olive-wood",1.64,slender=True)
        f.path("fruit-spur-"+tag,"ld" if s==500 else "sc-"+tag+"b",[(*kn,.126),(*tip,.053)],"burnt-orange-flat","olive-twig",1.7,slender=True)
        f.orb("silver-crown-"+tag,b,cloud,r,"teal-flat","olive-leaf-shade",2+i*.095,steps=12 if s<=100 else 8)
        f.orb("sunward-cloud-"+tag,b,(x-.19*rx,y+.26*ry,z+.13*rz),(.71*rx,.61*ry,.72*rz),"mustard-flat","olive-leaf-sun",2.035+i*.095,steps=8)
        for j,(u,v) in enumerate(olives):
            f.orb(f"olive-{tag}-{j}",b,(x+u*rx,y+v*ry,z+.90*rz),(.067,.098,.052),"brown-black","olive-fruit",2.9,steps=8)
        for j,(u,v) in enumerate(leaves):
            px=x+u*rx;py=y+v*ry
            f.slab(f"silver-leaf-{i}-{j}",b,[(px-.16,py-.08),(px-.12,py+.038),(px+.17,py+.19),(px+.15,py+.08),(px+.03,py-.015)],z+.89*rz,z+.91*rz,"cream","olive-leaf-sun",3.1)
    for k,b,y,rx,ry,rz in [("low","fol-core-low",3.62,1.59,1.09,1.78),("upper","fol-core-up",4.56,1.54,1.15,1.67),("top","fol-top",5.69,1.30,1.19,1.41)]:
        f.orb("heart-cloud-"+k,"ld" if s==500 else b,(-.03,y,.02),(rx,ry,rz),"teal-flat" if k!="top" else "mustard-flat","olive-leaf-sun",2.56,steps=12 if s<=100 else 8)
    ch=decisions(("Ancient olive with a folded bole and silvery lance leaves.","Alter Olivenbaum mit gefaltetem Stamm und silbernen Lanzettblättern."),("Four low scaffold arms hold the broad uneven clouds.","Vier niedrige Gerüstäste tragen die breiten unregelmäßigen Laubwolken."),(f"{len(olives)} olives and {len(leaves)} silver leaf prints per outer crown.",f"{len(olives)} Oliven und {len(leaves)} silberne Blattdrucke je äußerem Kronenteil."),("Small bark cracks are omitted.","Kleine Borkenrisse entfallen."))
    f.write(ch,ch,{"en":"Gnarled olive with black fruit and silver leaf flashes.","de":"Knorrige Olive mit schwarzen Früchten und silbernen Blattlichtern."} if s==50 else None)


if __name__=="__main__":
    orchard(50,[(-.33,-.28),(-.16,-.31),(.13,-.24),(.25,-.35)],[(-.30,.26),(.05,.34),(.31,.19)])
    orchard(100,[(-.26,-.29),(.17,-.26)],[(-.21,.23),(.22,.31)])
    orchard(200,[(.06,-.29)],[(.09,.24)])
    orchard(500,[],[])
