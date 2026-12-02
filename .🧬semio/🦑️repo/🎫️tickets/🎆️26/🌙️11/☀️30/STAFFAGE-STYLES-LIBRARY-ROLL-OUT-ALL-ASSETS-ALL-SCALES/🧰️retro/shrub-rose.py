"""🌹 Arching shrub rose canes, toothed leaflets and cupped rosettes."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-26-study"
SLUG="shrub-rose"
FLOWERS=[("c",.15,1.39,0),("1",.64,1.17,.23),("2",.41,1.14,.55),("3",.01,1.06,.65),("4",-.40,1.14,.55),("5",-.65,1.17,.22),("6",-.67,1.16,-.22),("7",-.40,1.11,-.54),("8",0,1.07,-.66),("9",.40,1.16,-.56),("10",.66,1.14,-.23)]

def rosettes(s,petals,serrations,thorns):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.023,100:.019,200:.014,500:.009}[s])
    f.stack("woody-crown","root-crown",[(0,0,.074,.064,3),(.04,0,.084,.075,4),(.095,0,.064,.057,3)],"brown-black","rose-wood",1)
    for i,(tag,x,y,z) in enumerate(FLOWERS):
        k="cane-"+tag+"-";a=f.rest[k+"1"]["o"];b=f.rest[k+"2"]["o"];c=f.rest[k+"3"]["o"];tone="teal-flat" if i%3!=2 else "mustard-flat"
        f.path("basal-cane-"+tag,k+"1",[(*a,.026),(*b,.019)],"brown-black","rose-wood",1.3,slender=True)
        f.path("bending-cane-"+tag,k+"2",[(*b,.021),(*c,.015)],"burnt-orange-flat","rose-cane",1.5,slender=True)
        f.path("peduncle-"+tag,k+"3",[(*c,.016),(x,y,z,.009)],"burnt-orange-flat","rose-cane",1.7,slender=True)
        for j,(px,py,pz,rx,ry,rz) in enumerate([(b[0],b[1]+.045,b[2],.235,.19,.228),(c[0],c[1]-.047,c[2],.29,.21,.277),(x*.95,y-.16,z*.96,.20,.14,.21)]):
            f.orb(f"leaf-spray-{tag}-{j}",k+str(j+1),(px,py,pz),(rx,ry,rz),tone,"rose-leaf",2+.03*i,steps=12 if s<=100 else 8)
        f.orb("petal-bowl-"+tag,k+"3",(x,y,z),(.14,.08,.133),"burnt-orange-flat","rose-petal",2.8+.02*i,steps=12 if s<=100 else 8)
        for j,(dx,dz,dh) in enumerate(petals):
            f.orb(f"cupped-petal-{tag}-{j}",k+"3",(x+dx,y+dh,z+dz),(.068,.045,.059),"cream" if j%3==0 else "mustard-flat","rose-petal",2.83+.02*i,steps=8)
        if i in serrations:
            px=c[0];py=c[1];pz=c[2]+.187
            f.slab("toothed-leaf-"+tag,k+"2",[(px-.095,py-.072),(px-.088,py+.014),(px-.055,py+.013),(px-.051,py+.048),(px-.019,py+.041),(px+.074,py+.11),(px+.063,py+.048),(px+.036,py+.018),(px+.040,py-.005),(px+.014,py-.016),(px+.001,py-.049)],pz,pz+.014,"mustard-flat","rose-leaf",2.76)
        if i in thorns:
            px=b[0]*.63;py=b[1]*.63;pz=b[2]*.63
            f.slab("hooked-prickle-"+tag,k+"1",[(px-.009,py),(px+.030,py+.019),(px+.055,py+.007),(px+.014,py+.050),(px-.009,py+.045)],pz-.009,pz+.009,"mustard-flat","rose-cane",1.75)
    ch=decisions(("Shrub rose with arching prickled canes and open rosettes.","Strauchrose mit bogigen bestachelten Trieben und offenen Rosetten."),("Eleven terminal flowers rise over toothed compound leaf sprays.","Elf endständige Blüten stehen über gezähnten Fiederblattbüscheln."),(f"{len(petals)} raised petal marks per bowl and {len(thorns)} large prickles.",f"{len(petals)} erhabene Blütenblattmarken je Schale und {len(thorns)} große Stacheln."),("The fine central stamens are omitted.","Die feinen zentralen Staubfäden entfallen."))
    f.write(ch,ch,{"en":"Flowering shrub rose with printed leaf teeth.","de":"Blühende Strauchrose mit gedruckten Blattzähnen."} if s==50 else None)

if __name__=="__main__":
    rosettes(50,[(-.065,.025,.060),(.034,.051,.056),(.062,-.023,.054),(-.024,-.052,.051),(.003,.002,.071)],[0,1,2,3,4,5,6,7,8,9,10],[1,2,3,4,5,6,7,8,9,10])
    rosettes(100,[(-.054,.031,.06),(.054,.031,.056),(.003,-.039,.061)],[1,2,4,6,8,10],[2,4,6,8,10])
    rosettes(200,[(-.049,.021,.06),(.042,-.011,.058)],[2,6,9],[3,7])
    rosettes(500,[(.011,.006,.062)],[],[])
