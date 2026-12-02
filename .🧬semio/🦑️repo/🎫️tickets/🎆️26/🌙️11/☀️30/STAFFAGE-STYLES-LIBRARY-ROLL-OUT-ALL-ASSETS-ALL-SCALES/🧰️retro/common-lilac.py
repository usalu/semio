"""💐 Multi-stem lilac stool with upright tapered flower panicles."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-17-study"
SLUG="common-lilac"
STOOLS=[
    (1,.10,.10,.45,1.70,.32,.98,2.85,.60,.77,.71),
    (2,-.10,.12,-.48,1.65,.58,-.72,2.80,1.05,.79,.72),
    (3,-.12,-.10,-.5,1.75,-.42,-1,2.90,-1,.81,.68),
    (4,.12,-.12,.48,1.72,-.46,.72,2.82,-.72,.80,.76),
    (5,0,0,.05,1.95,.03,.10,3.15,.06,.80,.78),
    (6,.16,.02,.62,1.68,.24,1.05,2.60,.30,.74,.72),
    (7,-.16,-.03,-.64,1.66,-.28,-1.08,2.58,-.34,.73,.68)]


def panicles(s,flowers,lobes):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.065}[s])
    f.stack("old-stool","root-plate",[(0,0,.23,.21,4),(.10,.008,.21,.18,4),(.22,.015,.159,.14,3)],"brown-black","lilac-bark",1)
    if s==500:
        f.stack("coarse-stool","root-plate",[(.16,.01,.16,.15,3),(.33,.015,.13,.12,3),(.61,.018,.14,.12,3),(.78,.037,.19,.15,3)],"brown-black","lilac-bark",1.3)
    for i,bx,bz,mx,my,mz,x,y,z,rx,rz in STOOLS:
        name="s"+str(i)
        if s!=500:
            f.path("stem-low-"+name,name+"-a",[(bx,.07,bz,.055),(mx,my,mz,.035)],"brown-black","lilac-bark",1.3,slender=True)
            f.path("stem-tip-"+name,name+("-b" if s<=100 else "-a"),[(mx,my,mz,.036),(x,y,z,.017)],"burnt-orange-flat","lilac-wood",1.4,slender=True)
        bone="f-"+name+"-top"
        f.stack("heart-leaf-crown-"+name,bone,[(y-.96,x-.15,.27*rx,.25*rz,2),(y-.5,x-.06,.82*rx,.82*rz,3),(y-.08,x,rx,rz,3),(y+.29,x+.045,.79*rx,.74*rz,3),(y+.53,x+.055,.32*rx,.3*rz,2)],"teal-flat","lilac-leaf-shade",2+i*.09,zc=z)
        if i in lobes:
            f.orb("leaf-highlight-"+name,bone,(x-.19*rx,y+.09,z+.16*rz),(.57*rx,.32,.56*rz),"mustard-flat","lilac-leaf-sun",2.05+i*.09,steps=8)
        for j,(dx,dz,dy) in enumerate(flowers):
            px=x+dx*rx;pz=z+dz*rz;h=y+.26+dy
            f.stack("panicle-"+name+str(j),bone,[(h,px,.083,.086,2),(h+.12,px+.022,.141,.129,3),(h+.29,px+.03,.114,.104,3),(h+.45,px+.042,.069,.061,2),(h+.57,px+.05,.012,.014,2)],"burnt-orange-flat" if j%2==0 else "cream","lilac-flower",3+i*.06,zc=pz,role="body" if j%2==0 else "detail")
    f.stack("inner-leaves","f-core-low",[(.55,0,.31,.29,2),(1.2,.015,.77,.69,3),(1.79,.035,.92,.78,3),(2.49,.045,.53,.49,2)],"teal-flat","lilac-leaf-shade",1.8)
    ch=decisions(("Lilac stool with upright cream and rust panicles above heart-shaped leaf clouds.","Fliederstock mit aufrechten cremefarbenen und rostroten Rispen über herzförmigem Laub."),("Seven canes fan from one stool and each terminal crown keeps its own flower cluster.","Sieben Triebe fächern aus einem Stock auf, jede Endkrone trägt ihre eigene Rispe."),(f"{len(flowers)} panicles per main crown and {len(lobes)} foliage highlights remain.",f"{len(flowers)} Rispen je Hauptkrone und {len(lobes)} Laublichter bleiben sichtbar."),("Four-lobed individual florets and leaf veins are omitted.","Einzelne vierlappige Blüten und Blattadern entfallen."))
    f.write(ch,ch,{"en":"Lilac panicles printed as upright ochre, cream and rust masses.","de":"Fliederrispen als aufrechte Formen in Ocker, Creme und Rost."} if s==50 else None)


if __name__=="__main__":
    panicles(50,[(-.47,.18,-.07),(-.13,-.31,.03),(.13,.21,.11),(.44,-.15,-.03)],list(range(1,8)))
    panicles(100,[(-.39,.18,-.06),(.02,.21,.11),(.39,-.15,-.04)],[1,2,4,5,7])
    panicles(200,[(-.23,.16,.01),(.22,-.12,.11)],[2,4,6])
    panicles(500,[(.09,.12,.11)],[])
