"""🍁 Compact field maple over three leaders with five-lobed leaf prints."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-19-study"
SLUG="field-maple"
ARMS=[
    ("low",(.03,1.56,.01),(-.58,2.52,2.4),1.36,1.36,1.24),
    ("a1",(.49,3.3,.33),(3.00,4.62,.65),1.27,1.23,1.35),
    ("a2",(.90,5,.61),(1.34,6.36,2.43),1.32,1.32,1.43),
    ("b1",(-.52,3.1,.16),(-2.78,4.42,-.95),1.21,1.42,1.41),
    ("b2",(-1.06,4.8,.30),(-2.16,6.17,1.74),1.37,1.32,1.43),
    ("c1",(.1,3.7,-.23),(-1.07,5.02,-2.61),1.41,1.33,1.44),
    ("c2",(.17,5.9,-.46),(1.62,7.36,-1.54),1.33,1.42,1.46),
    ("c3",(.19,7.3,-.54),(-.95,8.48,-.35),1.28,1.20,1.43)]


def hedgemaple(s,prints,knuckles):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.065}[s])
    f.stack("flared-stool","root-plate",[(0,0,.37,.31,3),(.33,.01,.23,.21,3)],"brown-black","maple-bark",1)
    f.stack("short-trunk","stem",[(.25,.01,.25,.22,3),(.92,-.012,.202,.18,3),(1.97,.04,.173,.16,3)],"brown-black","maple-bark",1.3)
    for k,m,t in [("a",(.69,4.08,.46),(1.45,7.21,1.03)),("b",(-.74,3.91,.24),(-1.57,6.89,.44)),("c",(.13,4.69,-.34),(.21,8.96,-.59))]:
        f.path("leader-"+k,"stem-"+k,[(.04,1.86,.01,.174),(*m,.112),(*t,.049)],"burnt-orange-flat","maple-bark-young",1.45,slender=True)
    for i,(tag,start,tip,rx,rz,ry) in enumerate(ARMS):
        x,y,z=tip;bone="limb-"+tag;fol=bone if s==500 else "fol-"+bone
        f.path("twig-"+tag,bone,[(*start,.116),((start[0]+x)*.5,(start[1]+y)*.5-.14,(start[2]+z)*.5,.081),(*tip,.044)],"brown-black","maple-wood",1.6,slender=True)
        f.orb("compact-crown-"+tag,fol,(x,y,z),(rx,ry,rz),"teal-flat" if i%3!=1 else "mustard-flat","maple-leaf-shade",2+i*.11,steps=12 if s<=100 else 8)
        if i in knuckles:
            f.orb("sunward-cloud-"+tag,fol,(x-.2*rx,y+.28*ry,z+.16*rz),(.65*rx,.61*ry,.63*rz),"mustard-flat","maple-leaf-sun",2.05+i*.11,steps=8)
        if i in prints:
            for j,(ox,oz) in enumerate(((-.19,.76),(.34,-.67)) if s==50 else ((-.19,.76),)):
                px=x+ox*rx;py=y+.22*ry;pz=z+oz*rz
                outline=[(-.26,.04),(-.14,.11),(-.19,.33),(-.04,.23),(.01,.5),(.10,.24),(.22,.31),(.19,.13),(.36,.14),(.23,-.025),(.045,-.107),(.015,-.24),(-.029,-.22),(-.028,-.095),(-.21,-.073)]
                f.slab(f"maple-print-{tag}-{j}",fol,[(px+u,py+v) for u,v in outline],pz-.015,pz+.014,"burnt-orange-flat","maple-leaf-sun",3.1+i*.06)
    for k,cy,rx,ry,rz in [("low",3.69,1.97,1.9,1.82),("high",6.52,1.87,1.94,1.75),("top",9.05,1.09,1.2,1.03)]:
        bone=("stem-c" if s==500 else ("fol-top" if k=="top" else "fol-core-"+k))
        f.orb("core-"+k,bone,(.16,cy,-.49 if k!="low" else -.18),(rx,ry,rz),"mustard-flat" if k=="top" else "teal-flat","maple-leaf-sun",2.3,steps=12 if s<=100 else 8)
    ch=decisions(("Field maple over a short forked stem with gold and rust leaf prints.","Feldahorn über kurzem Gabelstamm mit goldenen und rostroten Blattdrucken."),("Eight compact branch crowns spread around the three rising leaders.","Acht kompakte Astkronen verteilen sich um die drei aufsteigenden Leittriebe."),(f"{len(prints)} printed crowns and {len(knuckles)} sunlit lobes remain.",f"{len(prints)} bedruckte Kronen und {len(knuckles)} belichtete Lappen bleiben sichtbar."),("Corky ridges and winged seeds are omitted.","Korkleisten und Flügelfrüchte entfallen."))
    f.write(ch,ch,{"en":"Hedgerow maple with small five-lobed prints.","de":"Heckenahorn mit kleinen fünflappigen Blattdrucken."} if s==50 else None)


if __name__=="__main__":
    hedgemaple(50,list(range(8)),list(range(8)))
    hedgemaple(100,[0,1,2,4,5,7],[0,2,3,5,7])
    hedgemaple(200,[1,4,7],[0,3,6])
    hedgemaple(500,[],[2,5])
