"""🚧 Crawler excavator with arched boom, articulated wrist and open digging bucket."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-75-study"
def excavator(s,rollers,teeth,vents):
    f=Fig("excavator","🏗️machinery/excavator",s,pen={50:.004,100:.0035,200:.003,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    box("carbody","undercarriage",-1.05,1.05,.47,.86,-1.04,1.04,"teal-flat","paint-steel",1.01)
    f.turned("slew-bearing","slew-ring",[(0,0),(0,.66),(.12,.66),(.12,0)],"burnt-orange-flat","track-steel",1.05)
    track=[(-2.20,.34),(-2.16,.19),(-1.99,.083),(-1.42,.012),(1.42,.012),(1.95,.085),(2.14,.20),(2.20,.40),(2.17,.57),(2.04,.73),(1.84,.83),(.25,.735),(-1.83,.87),(-2.03,.79),(-2.17,.60)]
    for j,z in enumerate([-1.49,.89]):
        f.slab("crawler-"+str(j),"undercarriage",track,z,z+.60,"teal-flat","track-steel",1.09)
        for k,x in enumerate([-1.825,*rollers,1.825]):
            end=abs(x)>1.65;r=.30 if end else .12;y=.46 if end else .22
            profile=[(x+r*math.cos(i*math.pi/8),y+r*math.sin(i*math.pi/8)) for i in range(16)]
            f.slab(f"roller-{j}-{k}","undercarriage",profile,z+.002,z+.598,"burnt-orange-flat","cast-iron",1.11)
    box("slewing-deck","upper",-2.26,1.44,1.06,1.34,-1.37,1.37,"burnt-orange-flat","paint-steel",1.15)
    f.slab("engine-house","upper",[(-2.26,1.34),(-.38,1.34),(-.38,2.29),(-2.11,2.29),(-2.26,2.15)],-1.37,1.37,"mustard-flat","paint-steel",1.17)
    f.slab("rear-ballast","counterweight",[(-2.82,1.24),(-2.64,1.14),(-2.25,1.14),(-2.25,2.14),(-2.63,2.14),(-2.82,1.97)],-1.36,1.36,"burnt-orange-flat","cast-iron",1.19)
    for k,y in enumerate(vents):box("vent-"+str(k),"engine",-2.06,-1.34,y,y+.045,-1.385,-1.371,"teal-flat","engine-metal",1.20)
    box("tank","upper",-.39,.76,1.34,2.29,-1.37,-.58,"mustard-flat","paint-steel",1.17)
    box("toolbox","upper",.76,1.41,1.34,1.96,-1.37,-.58,"burnt-orange-flat","paint-steel",1.18)
    f.path("stack","engine",[(-1.7,2.24,-1.02,.051),(-1.7,2.75,-1.02,.051),(-1.64,2.8,-1.02,.051)],"teal-flat","exhaust-steel",1.21)
    f.slab("driver-cab","upper",[(-.38,1.34),(1.44,1.34),(1.43,1.99),(1.11,2.976),(-.28,2.976),(-.38,2.77)],.42,1.37,"mustard-flat","paint-steel",1.22)
    for k,z in enumerate([.409,1.37]):
        f.slab("cab-window-"+str(k),"upper",[(-.23,1.99),(1.29,1.99),(1.02,2.83),(-.23,2.83)],z,z+.01,"teal-flat","glass",1.23)
    f.slab("windshield","upper",[(1.43,2.01),(1.12,2.94),(1.13,2.94),(1.44,2.01)],.49,1.3,"teal-flat","glass",1.24)
    def plate(tag,b,xy,z,w,c,m,l):f.slab(tag,b,xy,z,w,c,m,l,world=False)
    plate("gooseneck","boom",[(0,-.20),(2.5,.15),(5.38,-.16),(5.7,-.11),(5.7,.12),(5.28,.29),(2.68,.874),(2.43,.855),(0,.2)],-.34,.18,"mustard-flat","paint-steel",1.28)
    plate("dipper","stick",[(-.20,-.08),(0,-.19),(2.90,-.13),(2.92,.13),(.36,.31),(-.20,.52)],-.245,.085,"burnt-orange-flat","paint-steel",1.30)
    for b,length,r,off in [("boom-cyl",1.61,.079,.30),("boom-rod",1.74,.043,.30),("stick-cyl",1.94,.085,-.08),("stick-rod",2.08,.054,-.08),("bucket-cyl",1.47,.077,-.08),("bucket-rod",1.60,.045,-.08)]:
        f.limb(b+"-body",b,[(0,0,r,r,2,off),(length,0,r,r,2,off)],"cream" if "rod" in b else "teal-flat","chrome" if "rod" in b else "paint-steel",1.34)
    for b,length in [("idler-link",.64),("bucket-link",.66)]:
        plate(b+"-strap",b,[(-.04,-.055),(length,-.055),(length+.05,0),(length,.055),(-.04,.055)],-.28,.12,"mustard-flat","paint-steel",1.36)
    shell=[(1.305,.145),(.92,.48),(.47,.71),(.32,.709),(-.046,.585),(-.138,.484),(-.186,.275),(-.136,-.052),(.06,-.11)]
    plate("scoop-floor","bucket",shell+[(.07,-.04),(-.07,.01),(-.11,.26),(-.07,.45),(.02,.53),(.34,.63),(.45,.63),(.86,.43),(1.25,.12)],-.60,.44,"teal-flat","wear-steel",1.38)
    for k,z in enumerate([-.61,.43]):plate("cheek-"+str(k),"bucket",shell,z,z+.026,"burnt-orange-flat","wear-steel",1.40)
    for k,z in enumerate(teeth):plate("tooth-"+str(k),"bucket",[(1.23,.155),(1.47,0),(1.286,.215)],z,z+.055,"cream","wear-steel",1.42)
    ch=decisions(("Arched boom above a low counterweighted crawler.","Gekröpfter Ausleger über tiefem Raupenfahrwerk mit Gegengewicht."),("Open bucket and contrasting hydraulic rods follow their own pivots.","Offener Löffel und helle Kolbenstangen folgen eigenen Drehpunkten."),(f"{len(teeth)} cutting teeth.",f"{len(teeth)} Schneidzähne."),("Individual crawler shoe bolts are omitted.","Einzelne Schrauben der Bodenplatten entfallen."))
    f.write(ch,ch,{"en":"Crawler excavator.","de":"Raupenbagger."} if s==50 else None)
if __name__=="__main__":
    excavator(50,[-1.42,-.95,-.47,0,.47,.95,1.42],[-.56,-.32,-.08,.16,.39],[1.60,1.74,1.88,2.02])
    excavator(100,[-1.40,-.70,0,.70,1.40],[-.55,-.24,.07,.38],[1.63,1.82,2.01])
    excavator(200,[-1.18,0,1.18],[-.54,-.08,.38],[1.68,1.94])
    excavator(500,[-.89,.89],[-.52,.36],[1.82])
