"""🍎 Low orchard crab apple with four fruiting scaffolds and bright small pomes."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-18-study"
SLUG="crab-apple"
SCAFFOLDS=[(1,1.22,(1.65,2.76,.61),(2.71,3.35,1.29),1.19,1.13,1.39),
           (2,1.26,(-.32,2.89,1.55),(-.46,3.68,2.69),1.13,1.08,1.46),
           (3,1.31,(-1.65,2.79,-.4),(-2.51,3.38,-.88),1.04,1.24,1.40),
           (4,1.36,(.31,2.94,-1.69),(.2,3.75,-2.61),1.31,1.09,1.47)]


def orchard(s,fruits,clusters):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.065}[s])
    f.stack("root-flare","root-plate",[(0,0,.4,.32,3),(.37,.02,.22,.21,3)],"brown-black","crab-bark",1)
    f.stack("short-trunk","trunk",[(.31,.02,.24,.21,3),(.85,.055,.18,.16,3),(1.4,.08,.157,.142,3)],"brown-black","crab-bark",1.3)
    f.path("skew-leader","ld",[(.08,1.33,-.03,.15),(.01,2.5,-.05,.13),(-.33,4.14,-.05,.088),(-.71,6.14,-.06,.04)],"burnt-orange-flat","crab-bark-young",1.4,slender=True)
    for i,y0,elbow,tip,rx,rz,ry in SCAFFOLDS:
        a="sc-"+str(i)+"a";b="sc-"+str(i)+"b" if s<500 else a
        f.path("scaffold-"+str(i),a,[(.07,y0,-.03,.155),(*elbow,.089)],"brown-black","crab-wood",1.5,slender=True)
        f.path("spurwood-"+str(i),b,[(*elbow,.089),(*tip,.034)],"burnt-orange-flat","crab-twig",1.55,slender=True)
        x,y,z=tip;bone="fol-"+str(i) if s<500 else "ld"
        f.stack("fruiting-cloud-"+str(i),bone,[(y-ry,x-.09,.21*rx,.25*rz,2),(y-.5*ry,x-.03,.81*rx,.84*rz,3),(y,x,rx,rz,3),(y+.56*ry,x+.04,.81*rx,.75*rz,3),(y+ry,x+.09,.26*rx,.2*rz,2)],"teal-flat","crab-leaf-shade",2+i*.12,zc=z)
        if i in clusters:
            f.orb("sunny-spray-"+str(i),bone,(x+.18*rx,y+.28*ry,z+.16*rz),(.67*rx,.68*ry,.63*rz),"mustard-flat","crab-leaf-sun",2.05+i*.12,steps=9)
        for j,(dx,dz,dy) in enumerate(fruits):
            px=x+rx*dx;pz=z+rz*dz;h=y+dy*ry
            fruitbone="spur-"+str(i) if s<=100 else bone
            f.orb(f"crabapple-{i}-{j}",fruitbone,(px,h,pz),(.105,.103,.101),"burnt-orange-flat","crab-fruit",3.1+i*.06,steps=7)
            if s==50:
                f.path(f"fruit-stalk-{i}-{j}",fruitbone,[(px,h+.083,pz,.008),(px+.031,h+.158,pz+.014,.008)],"brown-black","crab-twig",3.14+i*.06,slender=True)
    for name,x,y,z,rx,rz,ry in [("core",-.35,4.27,-.055,2.12,2.09,1.80),("top",-.69,5.92,-.04,1.49,1.43,1.05)]:
        bone="fol-"+name if s<500 else "ld"
        f.orb("centre-"+name,bone,(x,y,z),(rx,ry,rz),"teal-flat" if name=="core" else "mustard-flat","crab-leaf-sun",2.9,steps=12 if s<=100 else 8)
    ch=decisions(("Low crab apple with four spreading scaffolds and rust-coloured fruit.","Niedriger Zierapfel mit vier ausladenden Leitästen und rostroten Früchten."),("The short trunk forks beneath a rounded canopy; clusters of pomes mark the lower crown.","Der kurze Stamm gabelt sich unter der Rundkrone; Fruchtbüschel zeichnen den unteren Rand."),(f"{4*len(fruits)} fruit marks and {len(clusters)} sunlit sprays remain.",f"{4*len(fruits)} Fruchtmarken und {len(clusters)} belichtete Büschel bleiben sichtbar."),("Individual seeds and apple skin speckles are omitted.","Einzelne Kerne und Sprenkel der Fruchthaut entfallen."))
    f.write(ch,ch,{"en":"Orchard vignette in teal leaves, ochre highlights and russet apples.","de":"Obstgartenszene mit petrolfarbenem Laub, Ockerlichtern und rostroten Äpfeln."} if s==50 else None)


if __name__=="__main__":
    orchard(50,[(-.61,.53,-.42),(-.34,.71,-.51),(.04,.77,-.43),(.35,.68,-.54),(.56,-.56,-.37),(-.45,-.66,-.48)],[1,2,3,4])
    orchard(100,[(-.56,.54,-.42),(-.18,.74,-.5),(.32,.68,-.48),(.52,-.53,-.36)],[1,2,4])
    orchard(200,[(-.44,.62,-.43),(.34,.67,-.49)],[2,4])
    orchard(500,[(.23,.7,-.45)],[])
