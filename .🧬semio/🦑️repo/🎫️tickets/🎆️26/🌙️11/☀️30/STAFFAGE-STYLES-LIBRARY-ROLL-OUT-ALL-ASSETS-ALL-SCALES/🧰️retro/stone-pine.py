"""🌂 An Italian stone pine with a deep, continuous umbrella canopy."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-27-study"
SLUG="stone-pine"
LOBES=[("w3",-2.97,14.14,2.30,3.54,2.83),("e3",3.30,14.70,-2.70,3.59,2.60),("w1",-3.19,16.13,-2.65,3.95,2.65),("e1",3.41,16.67,2.79,3.90,2.50),("w2",-1.55,17.28,2.38,3.42,2.56),("e2",1.75,17.78,-2.77,3.58,2.53),("top",-.10,18.05,0,3.08,2.71)]

def umbrella(s,seams,cones,bark):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.24,100:.20,200:.15,500:.095}[s])
    f.stack("basal-flare","trunk-1" if s==500 else "root-plate",[(0,0,.49,.43,4),(.16,.01,.42,.37,4),(.49,-.02,.36,.33,4)],"brown-black","stone-pine-bark",1)
    for k,start,end,dx,w,tip,mat in [("trunk-1",.37,10.96,.008,.36,.267,"stone-pine-bark"),("trunk-2",10.84,14.24,-.05,.29,.215,"stone-pine-bark-upper"),("trunk-3",14.14,16.56,-.11,.22,.151,"stone-pine-bark-upper"),("leader",16.46,18.21,-.07,.154,.064,"stone-pine-bark-upper")]:
        f.stack("column-"+k,k,[(start,dx,w,w*.94,4),((start+end)*.5,dx-.055,w*.88,w*.84,4),(end,dx-.014,tip,tip*.94,4)],"brown-black" if k=="trunk-1" else "burnt-orange-flat",mat,1.3)
    for i,y in enumerate(bark):
        f.slab("bark-plate-"+str(i),"trunk-1",[(-.17,y),(-.21,y+.52),(-.06,y+.73),(.10,y+.47),(.07,y+.10)],.19,.25,"burnt-orange-flat","stone-pine-bark",1.35)
    for k,x,y in [("w",-.88,8.2),("e",.82,9.7)]:
        f.path("stub-"+k,"stub-"+k,[(0,y,0,.14),(x*.60,y+.19,.07,.111),(x,y+.32,.1,.047)],"brown-black","stone-pine-wood",1.45,slender=True)
    for i,(tag,x,y,z,rx,rz) in enumerate(LOBES):
        fol="pl-"+tag
        if tag!="top":
            branch="limb-"+tag;foot=f.rest[branch]["o"]
            f.path("outstretched-arm-"+tag,branch,[(*foot,.248),(x*.43,foot[1]+.17,z*.41,.18),(x*.83,y-.24,z*.80,.122),(x,y+.09,z,.065)],"burnt-orange-flat","stone-pine-wood",1.7,slender=True)
        f.stack("needle-dome-"+tag,fol,[(y-.32,x,.26*rx,.29*rz,3),(y-.13,x-.06,.72*rx,.67*rz,3),(y+.40,x,rx,rz,4),(y+1.10,x+.07,.93*rx,.91*rz,3),(y+1.74,x+.14,.71*rx,.69*rz,3),(y+(2.39 if tag=="top" else 2.03),x+.19,.27*rx,.26*rz,3)],"teal-flat" if i%4!=3 else "mustard-flat","stone-pine-needles-shade",2+i*.08,zc=z)
        if i in seams:
            f.stack("sun-cap-"+tag,fol,[(y+.91,x-.20*rx,.51*rx,.53*rz,3),(y+1.20,x-.17*rx,.70*rx,.62*rz,3),(y+1.61,x-.13*rx,.61*rx,.56*rz,3),(y+1.86,x-.09*rx,.30*rx,.28*rz,3)],"mustard-flat","stone-pine-needles-sun",2.01+i*.08,zc=z+.22*rz)
        if i in cones:
            for j,u in enumerate([-.29,.19] if s==50 else [.12]):
                f.orb(f"pine-cone-{tag}-{j}",fol,(x+u*rx,y+.09,z+.72*rz),(.18,.28,.16),"burnt-orange-flat","stone-pine-wood",2.91,steps=8)
    ch=decisions(("Italian stone pine with a long clean trunk and an umbrella crown.","Pinie mit langem freiem Schaft und schirmförmiger Krone."),("Six spreading boughs carry broad, shallow needle domes.","Sechs ausladende Äste tragen breite flache Nadelkuppeln."),(f"{len(seams)} ochre canopy caps and {len(cones)} cone-bearing plates.",f"{len(seams)} ockerfarbene Kronenkappen und {len(cones)} zapfentragende Kronenteller."),("Fine needle pairs are omitted.","Feine Nadelpaare entfallen."))
    f.write(ch,ch,{"en":"Umbrella pine with rusty bark plates and squat cones.","de":"Schirmpinie mit rostroten Borkenplatten und gedrungenen Zapfen."} if s==50 else None)

if __name__=="__main__":
    umbrella(50,[0,1,2,3,4,5,6],[0,1,2,3,4,5],[1.3,2.62,3.94,5.15,6.51,7.79,9.07,10.12])
    umbrella(100,[0,1,2,3,5,6],[0,2,4,5],[2.04,3.72,5.46,7.15,8.80])
    umbrella(200,[0,2,4,6],[1,4],[3.04,6.01,8.92])
    umbrella(500,[2,6],[],[5.41])
