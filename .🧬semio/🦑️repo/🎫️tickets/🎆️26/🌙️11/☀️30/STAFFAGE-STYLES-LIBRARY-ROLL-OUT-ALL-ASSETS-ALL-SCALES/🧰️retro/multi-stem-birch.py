"""🌿 Three white birch trunks with dark lenticels and drooping leaf clusters."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-23-study"
SLUG="multi-stem-birch"
STEMS=[("l",(-.11,.30,-.07),(-1.32,5.15,-.49),(-1.79,9.63,-.82)),("c",(0,.30,.13),(-.10,5.80,.85),(-.35,10.59,1.40)),("r",(.11,.30,-.06),(1.49,5.11,-.44),(1.96,9.58,-.74))]
SHOOTS=[("l-a",(-1.48,6.64,-.60),(-3.43,8.06,-.95),(1.14,1.32,1.14)),("l-b",(-.96,3.70,-.36),(-2.84,4.91,.09),(1.21,1.16,1.16)),("c-a",(-.16,7,.99),(-1.92,8.42,1.44),(1.39,1.36,1.45)),("c-b",(-.24,8.6,1.17),(1.37,10.18,1.52),(1.30,1.35,1.62)),("r-a",(1.64,6.60,-.54),(3.48,8.03,-.14),(1.12,1.34,1.16)),("r-b",(1.07,3.66,-.33),(2.90,5.02,-.83),(1.22,1.24,1.17))]


def silver(s,marks,catkins):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.132,100:.104,200:.072,500:.050}[s])
    f.stack("basal-stool","root-plate",[(0,0,.37,.31,3),(.30,0,.25,.23,3)],"brown-black","birch-bark-base",1)
    for k,b,m,t in STEMS:
        for j,(a,z,ra,rb) in enumerate([(b,m,.16,.105),(m,t,.105,.054)],1):
            bn="stem-"+k+"-"+str(j)
            f.path("silver-bole-"+k+str(j),bn,[(*a,ra),(*z,rb)],"cream","birch-bark",1.3,slender=True)
            for n,v in enumerate(marks):
                px=a[0]+v*(z[0]-a[0]);py=a[1]+v*(z[1]-a[1]);pz=a[2]+v*(z[2]-a[2]);r=ra+v*(rb-ra)
                f.slab(f"lenticel-{k}-{j}-{n}",bn,[(px-.7*r,py-.016),(px+.65*r,py+.012),(px+.43*r,py+.041),(px-.61*r,py+.025)],pz+r*.75,pz+r*.92,"brown-black","birch-bark-base",1.61)
        x,y,z=t;ry=1.39 if k=="c" else 1.33
        f.orb("leader-crown-"+k,"fol-"+k+"-top",(x,y+1.04,z),(1.33,ry,1.95 if k=="c" else 2.5),"mustard-flat" if k!="r" else "teal-flat","birch-leaf",2.63,steps=12 if s<=100 else 8)
    for i,(tag,base,t,r) in enumerate(SHOOTS):
        x,y,z=t;rx,ry,rz=r;b="fol-"+tag
        f.path("slant-bough-"+tag,"br-"+tag,[(*base,.087),(*t,.038)],"brown-black","birch-wood",1.7,slender=True)
        f.orb("hanging-crown-"+tag,b,t,r,"teal-flat","birch-leaf",2+i*.075,steps=12 if s<=100 else 8)
        f.orb("gold-side-"+tag,b,(x-.19*rx,y+.26*ry,z+.16*rz),(.67*rx,.71*ry,.63*rz),"mustard-flat","birch-leaf",2.04+i*.075,steps=8)
        for j,u in enumerate(catkins):
            px=x+u*rx
            f.path(f"pendant-spray-{i}-{j}",b,[(px,y-.42*ry,z+.65*rz,.05),(px+.034,y-.77*ry,z+.83*rz,.065),(px+.048,y-ry-.14,z+.88*rz,.02)],"mustard-flat","birch-leaf",2.93,slender=True)
    ch=decisions(("White birch trunks carry dark bark dashes under hanging foliage.","Weiße Birkenstämme tragen dunkle Borkenstriche unter hängendem Laub."),("Three inclined trunks spread from a common stool.","Drei geneigte Stämme spreizen sich aus einem gemeinsamen Stock."),(f"{len(marks)} bark dashes per trunk section and {len(catkins)} pendant sprays per branch.",f"{len(marks)} Borkenstriche je Stammabschnitt und {len(catkins)} hängende Triebe je Ast."),("Individual serrated leaves are omitted.","Einzelne gesägte Blätter entfallen."))
    f.write(ch,ch,{"en":"Three-stem birch with ink-marked ivory bark.","de":"Dreistämmige Birke mit dunkel gezeichneter elfenbeinfarbener Rinde."} if s==50 else None)


if __name__=="__main__":
    silver(50,[.13,.27,.39,.56,.71,.86],[-.38,-.11,.21,.39])
    silver(100,[.18,.39,.61,.83],[-.29,.03,.35])
    silver(200,[.23,.57,.79],[-.19,.21])
    silver(500,[.33,.68],[.07])
