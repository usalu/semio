"""🍁 Broad sycamore crown with pendulous paired samaras and flaking bole."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-27-study"
SLUG="sycamore-maple"
FORKS=[("1a",7.29,8.73,1.55,3.10,3.08),("1b",1.84,8.81,7.05,3.11,3.38),("1c",-6.71,9.01,3,3.64,3.19),("1d",-5.47,8.9,-4.64,3.30,3.25),("1e",3.73,8.88,-6.32,3.10,3.26),("2a",5.39,13.26,4.58,3.36,3.53),("2b",-4.95,13.63,4.66,3.40,3.45),("2c",-5.13,13.42,-4.86,3.38,3.52),("2d",5.16,13.93,-4.42,3.41,3.38),("3a",5.5,17.92,.32,3.20,3.25),("3b",.10,18.18,5.29,3.23,3.16),("3c",-5.48,18.02,-.46,3.13,3.12),("3d",-.10,18.38,-5.25,3.08,3.19),("4a",1.81,21.97,3.16,2.50,2.49),("4b",-3.55,22.16,.23,2.52,2.53),("4c",1.82,22.07,-3.20,2.52,2.50)]

def greatmaple(s,keys,bark,shoulders):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.26,100:.20,200:.15,500:.095}[s])
    f.stack("buttress","root-plate",[(0,0,.70,.65,4),(.16,.019,.61,.55,4),(.42,.035,.47,.45,4)],"brown-black","maple-bark",1)
    for k,a,b,r in [("stem",.29,4.68,.49),("leader-1",4.56,11.06,.40),("leader-2",10.96,17.07,.31),("leader-3",16.94,22.27,.20)]:
        f.stack("bole-"+k,k,[(a,.021,r,r*.94,4),((a+b)*.5,-.05,r*.87,r*.84,4),(b,.04,r*.73,r*.71,4)],"brown-black","maple-bark",1.3)
    for j,(x,y) in enumerate(bark):
        f.slab("peeling-bark-"+str(j),"stem" if y<4.6 else "leader-1",[(x-.13,y),(x-.18,y+.31),(x-.01,y+.52),(x+.12,y+.37),(x+.1,y+.14),(x+.045,y+.08)],.32,.39,"mustard-flat" if j%2 else "burnt-orange-flat","maple-bark-young",1.44)
    for i,(tag,x,y,z,rx,rz) in enumerate(FORKS):
        b="limb-"+tag;leaf=b if s==500 else "fol-"+b;base=f.rest[b]["o"]
        f.path("sweeping-fork-"+tag,b,[(*base,.34),(x*.31,base[1]+.45,z*.34,.28),(x*.69,y-1.10,z*.73,.15),(x,y,z,.083)],"burnt-orange-flat","maple-wood",1.65,slender=True)
        ry=2.82 if i<9 else 2.64 if i<13 else 2.42
        f.orb("dome-"+tag,leaf,(x,y,z),(rx,ry,rz),"teal-flat" if i%4!=3 else "mustard-flat","maple-leaf-shade",2+i*.043,steps=12 if s<=100 else 8)
        if i in shoulders:
            f.orb("sunny-lobe-"+tag,leaf,(x-.28*rx,y+.28*ry,z+.23*rz),(.66*rx,.65*ry,.66*rz),"mustard-flat","maple-leaf-sun",2.015+i*.043,steps=8)
        if i in keys:
            px=x-.13*rx;py=y-.12*ry;pz=z+.87*rz
            for j,du in enumerate([-.17,.13] if s==50 else [0]):
                f.path(f"key-stalk-{tag}-{j}",leaf,[(px+du,py+.32,pz,.037),(px+du-.02,py+.03,pz+.014,.021)],"brown-black","maple-wood",3.01,slender=True)
                for k,sign in enumerate([-1,1]):
                    f.slab(f"winged-key-{tag}-{j}-{k}",leaf,[(px+du,py+.07),(px+du+sign*.09,py+.06),(px+du+sign*.31,py-.25),(px+du+sign*.27,py-.38),(px+du+sign*.13,py-.30)],pz-.026,pz+.026,"burnt-orange-flat" if k else "cream","maple-leaf-sun",3.15)
    for k,cy,ry,rx in [("low",8.0,3.74,4.27),("high",14.8,4.55,4.40),("top",22.2,2.89,3.11)]:
        leaf=("leader-1" if k=="low" else "leader-2" if k=="high" else "leader-3") if s==500 else ("fol-top" if k=="top" else "fol-core-"+k)
        f.orb("central-canopy-"+k,leaf,(0,cy,0),(rx,ry,rx*.97),"teal-flat","maple-leaf-shade",2.42,steps=12 if s<=100 else 8)
    ch=decisions(("Mature sycamore maple with broad domes, flaking bark and paired samaras.","Alter Bergahorn mit breiten Kuppeln, Schuppenborke und paarigen Flügelfrüchten."),("Four branching levels spread into a rounded high crown.","Vier Astebenen breiten sich zu einer hohen runden Krone aus."),(f"{len(keys)} fruit-bearing boughs and {len(bark)} exposed bark plates.",f"{len(keys)} fruchttragende Äste und {len(bark)} freiliegende Borkenplatten."),("Fine leaf venation is omitted.","Die feine Blattaderung entfällt."))
    f.write(ch,ch,{"en":"Broad sycamore with paired hanging keys.","de":"Breiter Bergahorn mit paarig hängenden Flügelfrüchten."} if s==50 else None)

if __name__=="__main__":
    greatmaple(50,list(range(16)),[(-.11,.8),(.11,1.52),(-.08,2.31),(.10,3.01),(-.13,3.78),(.03,4.83),(-.11,5.71)],list(range(16)))
    greatmaple(100,[0,1,3,5,7,9,11,13,15],[(-.09,1.21),(.11,2.29),(-.06,3.45),(.01,4.91)],[0,1,3,4,5,7,9,11,13,15])
    greatmaple(200,[0,3,6,9,12],[(-.08,1.79),(.03,3.42)],[0,2,5,7,10,13])
    greatmaple(500,[1,7],[(-.03,2.51)],[0,4,8,13])
