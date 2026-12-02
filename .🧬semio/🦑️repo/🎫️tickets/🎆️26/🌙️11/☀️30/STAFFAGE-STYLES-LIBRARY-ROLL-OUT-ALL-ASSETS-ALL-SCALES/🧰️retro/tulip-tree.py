"""🌷 Tall tulip tree with a clear straight trunk and notched four-lobed leaves."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-28-study"
SLUG="tulip-tree"
CUPS=[(3.81,8.55,1.37,2.52,2.34),(-3.99,10.17,1.71,2.57,2.49),(1.96,11.61,-4.13,2.53,2.49),(1.48,13.23,4.41,2.64,2.69),(-3.90,14.58,-2.28,2.56,2.63),(4.39,15.83,-1,2.51,2.49),(-2.47,17.18,3.58,2.43,2.42),(-.55,18.48,-4.15,2.40,2.55),(3.10,19.76,2.57,2.35,2.40),(-3.70,20.97,.20,2.33,2.33),(2.47,22.34,-2.44,2.22,2.21),(-.09,23.61,3.18,2.14,2.05),(-1.79,24.77,-2.16,1.91,1.94),(2.46,25.89,.30,1.77,1.73),(-1.61,27.14,1.14,1.51,1.48),(.37,27.86,-1.60,1.32,1.34),(.67,28.54,1.10,1.15,1.18)]
NOTCH=[(-.025,-.67),(-.055,-.34),(-.36,-.21),(-.57,.025),(-.36,.063),(-.59,.48),(-.36,.55),(-.03,.39),(.37,.54),(.58,.47),(.39,.075),(.58,.016),(.36,-.20),(.05,-.36),(.027,-.67)]

def liriodendron(s,leaves,blooms,core):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.26,100:.20,200:.15,500:.095}[s])
    f.stack("basal-ridge","root-plate",[(0,0,.60,.54,4),(.28,.019,.46,.43,4),(.68,.011,.38,.35,4)],"brown-black","tulip-bark",1)
    for k,lo,hi,r in [("trunk",.58,7.07,.39),("ld1",6.97,13.05,.32),("ld2",12.96,19.05,.25),("ld3",18.96,24.55,.18),("ld4",24.45,28.16,.122)]:
        f.stack("shaft-"+k,k,[(lo,.022,r,r*.94,4),((lo+hi)*.5,.012,r*.90,r*.84,4),(hi,.04,r*.78,r*.74,4)],"brown-black" if k=="trunk" else "burnt-orange-flat","tulip-bark",1.3)
    for i,(x,y,z,rx,rz) in enumerate(CUPS,1):
        a=f"l{i}-a";b=f"l{i}-b";leaf=f"fol-l{i}" if s<=100 else b;base=f.rest[a]["o"];kn=f.rest[b]["o"]
        f.path("ascending-"+a,a,[(*base,.21),(*kn,.14)],"brown-black","tulip-wood",1.55,slender=True)
        f.path("cup-stem-"+b,b,[(*kn,.145),(x,y,z,.082)],"burnt-orange-flat","tulip-bark-young",1.65,slender=True)
        h=2.24 if i<9 else 1.94 if i<14 else 1.54
        f.stack("blunt-cup-"+str(i),leaf,[(y-.79*h,x-.12,.33*rx,.30*rz,3),(y-.38*h,x-.08,.79*rx,.77*rz,3),(y+.12*h,x,rx,rz,4),(y+.57*h,x+.09,.85*rx,.81*rz,4),(y+.88*h,x+.13,.45*rx,.42*rz,3)],"teal-flat" if i%4!=3 else "mustard-flat","tulip-leaf-shade",2+i*.05,zc=z)
        if i in leaves:
            px=x-.19*rx;py=y+.13*h;pz=z+.72*rz
            f.slab("saddle-leaf-"+str(i),leaf,[(px+u,py+v) for u,v in NOTCH],pz-.12,pz+.21*rz,"mustard-flat","tulip-leaf-sun",3.17)
        if i in blooms:
            px=x+.23*rx;py=y+.29*h;pz=z+.66*rz
            f.stack("tulip-flower-"+str(i),leaf,[(py,px,.09,.08,3),(py+.09,px,.22,.20,3),(py+.30,px,.34,.29,3),(py+.43,px,.31,.26,3)],"burnt-orange-flat","tulip-leaf-sun",3.2,zc=pz)
    for j,(cy,rx,ry) in enumerate(core):
        b="ld1" if cy<13 else "ld2" if cy<19 else "ld3" if cy<24.5 else "ld4"
        f.orb("central-tuft-"+str(j),b,(.031,cy,0),(rx,ry,rx*.97),"teal-flat","tulip-leaf-shade",2.3,steps=12 if s<=100 else 8)
    f.stack("terminal-spire","fol-top" if s<=100 else "ld4",[(27.2,.03,.87,.82,3),(28.02,.04,1.28,1.21,3),(28.93,.06,1.19,1.13,3),(29.76,.08,.71,.67,3),(30.29,.061,.17,.15,3)],"mustard-flat","tulip-leaf-sun",2.93)
    ch=decisions(("Tulip tree with an upright crown and saddle-notched leaves.","Tulpenbaum mit aufrechter Krone und sattelförmig eingekerbten Blättern."),("Seventeen spreading boughs rise above the clear straight trunk.","Siebzehn ausladende Äste stehen über dem freien geraden Stamm."),(f"{len(leaves)} notched leaf stamps and {len(blooms)} orange flower cups.",f"{len(leaves)} gekerbte Blattdrucke und {len(blooms)} orangefarbene Blütenbecher."),("Individual stamens are omitted.","Einzelne Staubblätter entfallen."))
    f.write(ch,ch,{"en":"Tall tulip tree with notched leaves and orange flower cups.","de":"Hoher Tulpenbaum mit gekerbten Blättern und orangefarbenen Blütenbechern."} if s==50 else None)

if __name__=="__main__":
    liriodendron(50,list(range(1,18)),[1,3,4,6,8,10,12,14,16],[(9.1,2.7,2.9),(13.1,3.35,3.0),(17.2,3.40,3.0),(21.2,2.84,2.91),(25,2.13,2.70),(27.5,1.47,1.71)])
    liriodendron(100,[1,2,3,5,7,9,11,13,15,17],[2,4,7,10,13,16],[(9.3,2.81,3.21),(14.1,3.42,3.35),(18.7,3.13,3.30),(23.2,2.52,3.03),(26.8,1.69,2.31)])
    liriodendron(200,[1,3,6,9,12,15],[3,8,14],[(9.8,2.94,3.42),(15.1,3.43,3.70),(20.3,2.95,3.47),(25.1,1.99,3.02)])
    liriodendron(500,[2,7,13],[],[(10.4,3.03,3.84),(16.4,3.27,3.98),(22.15,2.65,3.67),(26.7,1.62,2.57)])
