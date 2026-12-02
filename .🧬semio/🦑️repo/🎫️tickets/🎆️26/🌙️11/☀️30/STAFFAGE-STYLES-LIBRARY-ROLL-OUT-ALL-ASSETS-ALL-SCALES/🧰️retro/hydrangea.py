"""💐 Mophead hydrangea with ten cane tips and cross-shaped sepal prints."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-21-study"
SLUG="hydrangea"
CANE=[(.08,1.30,.06),(.53,1.12,.15),(.30,1.16,.44),(-.06,1.10,.56),(-.39,1.14,.38),(-.55,1.12,.04),(-.43,1.15,-.31),(-.14,1.11,-.54),(.24,1.13,-.49),(.51,1.15,-.24)]


def mopheads(s,highlight,sepals):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.035,100:.028,200:.021,500:.014}[s])
    f.stack("crown-stool","root-plate",[(0,.0,.088,.083,3),(.08,.013,.081,.069,3),(.145,.006,.059,.06,3)],"brown-black","hydrangea-bark",1)
    f.orb("core-leaves","f-core",(-.01,.70,-.012),(.67,.47,.68),"teal-flat","hydrangea-leaf-shade",2.0,steps=12 if s<=100 else 8)
    for i,(x,y,z) in enumerate(CANE):
        tag="c"+str(i); b=tag+"-a" if s!=500 else "root-plate";top="f-"+tag+"-top" if s!=500 or i==0 else "f-core"
        f.path("cane-"+tag,b,[(x*.09,.05,z*.09,.031),(x*.55,.72,z*.55,.024),(x,y,z,.014)],"burnt-orange-flat","hydrangea-wood",1.3,slender=True)
        if i:
            f.orb("broad-leaves-"+tag,("f-"+tag+"-low" if s<=100 else ("f-core" if s==500 else b)),(x*1.1,.78,z*1.11),(.34,.26,.34),"mustard-flat" if i%4==0 else "teal-flat","hydrangea-leaf-sun",2.18+i*.02,steps=12 if s<=100 else 8)
        f.orb("flower-head-"+tag,top,(x,y+.065,z),(.249,.229,.255),"cream" if i%3 else "mustard-flat","hydrangea-sepal",2.6+i*.035,steps=12 if s<=100 else 8)
        if i in highlight:
            f.orb("sepal-lobe-"+tag,top,(x-.081,y+.148,z+.109),(.15,.128,.145),"mustard-flat" if i%3 else "cream","hydrangea-sepal",2.62+i*.035,steps=8)
        for j,(u,v) in enumerate(sepals):
            px=x+u;py=y+v
            marks=[(-.032,-.006),(-.046,.029),(-.018,.046),(.004,.023),(.025,.046),(.050,.027),(.035,.001),(.048,-.02),(.022,-.041),(.002,-.018),(-.022,-.044),(-.044,-.026)]
            f.slab(f"four-sepals-{i}-{j}",top,[(px+a,py+c) for a,c in marks],z+.222,z+.228,"burnt-orange-flat","hydrangea-sepal",3.3)
    ch=decisions(("Mophead hydrangea with cream flowers over dark leaves.","Bauernhortensie mit cremefarbenen Blüten über dunklem Laub."),("Ten globular heads are carried by a fan of woody canes.","Zehn kugelige Blütenstände sitzen auf fächerförmigen Holztrieben."),(f"{len(highlight)} split heads and {len(sepals)} four-sepal prints per head.",f"{len(highlight)} geteilte Köpfe und {len(sepals)} vierblättrige Drucke je Kopf."),("Individual fertile flowers are omitted.","Einzelne fertile Blüten entfallen."))
    f.write(ch,ch,{"en":"Cream and ochre mopheads over a teal shrub.","de":"Cremefarbene und ockerfarbene Blütenbälle über einem petrolfarbenen Strauch."} if s==50 else None)


if __name__=="__main__":
    mopheads(50,list(range(10)),[(-.075,.061),(.04,.137),(.093,.026)])
    mopheads(100,[0,1,3,5,7,9],[(-.054,.06),(.076,.109)])
    mopheads(200,[0,2,5,8],[(.035,.089)])
    mopheads(500,[0,5],[])
