"""🌳 Mature beech with smooth boles and a deep skirt of overlapping leaf curtains."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-19-study"
SLUG="european-beech"
CROWNS=[
    ("t1-1",3.1,(4.42,4.75,1.12),(8.44,6.12,2.38),2.65,2.72,3.39),
    ("t1-2",3.3,(.47,4.84,4.23),(.86,6.02,7.99),3.12,2.57,3.43),
    ("t1-3",3.5,(-3.79,5.01,1.54),(-7.52,6.21,3.08),2.69,2.98,3.47),
    ("t1-4",3.7,(-2.79,5.33,-3.45),(-5.41,6.56,-6.82),2.95,3.05,3.71),
    ("t1-5",3.9,(2.24,5.49,-3.75),(4.36,6.61,-7.41),3.13,2.88,3.72),
    ("t2-1",5.0,(2.54,7.71,2.79),(5.05,10.03,5.55),3.35,3.50,3.94),
    ("t2-2",5.2,(-1.93,7.74,2.88),(-3.82,10.03,5.78),3.69,3.60,3.78),
    ("t2-3",5.4,(-3.19,7.88,-1.02),(-6.34,10.16,-2.14),3.51,3.62,3.92),
    ("t2-4",5.6,(-.14,8.29,-3.69),(-.32,10.56,-7.16),3.73,3.01,3.99),
    ("t2-5",5.8,(3.36,8.41,-1.42),(6.61,10.69,-2.88),3.62,3.53,4.04),
    ("t3-1",7.6,(2.60,12.30,.15),(5.29,16.56,.36),3.64,3.55,4.07),
    ("t3-2",7.8,(-.09,12.2,2.37),(-.19,16.34,4.74),3.85,3.67,4.04),
    ("t3-3",8,(-2.30,12.30,-.07),(-4.62,16.27,-.21),3.65,3.84,4.22),
    ("t3-4",8.2,(.14,12.86,-2.56),(.31,17.19,-5.07),3.72,3.57,3.98),
    ("t4-1",11.6,(2.07,14.79,1.60),(4.53,19.12,3.11),3.34,3.25,3.72),
    ("t4-2",11.8,(-.99,14.79,2.24),(-2.23,18.99,4.40),3.63,3.24,3.75),
    ("t4-3",12,(-2.43,14.92,-.18),(-4.85,19.11,-.39),3.46,3.52,3.82),
    ("t4-4",12.2,(-.90,15.36,-2.51),(-1.9,19.45,-4.76),3.34,3.22,3.69),
    ("t4-5",12.4,(1.97,15.48,-1.64),(3.94,19.70,-3.22),3.40,3.21,3.72)]
TOP=[("t5-1",3.03,22.63,2.26,3.21),("t5-2",-2.82,23.05,2.89,3.26),("t5-3",-2.71,23.44,-2.39,3.18),
     ("t5-4",2.63,23.83,-2.62,3.25),("t6-1",1.94,25.89,.57,3.02),("t6-2",-1.19,26.15,1.84,2.97),("t6-3",-.72,26.59,-1.41,3.01)]


def canopy(s,windows,caps):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.18,100:.14,200:.1,500:.065}[s])
    f.stack("broad-root","root-plate",[(0,0,.91,.77,3),(.48,.015,.53,.49,3)],"brown-black","beech-bark",1)
    for bone,y0,y1,r0,r1 in [("trunk",.4,3.07,.56,.45),("s1",2.94,7.58,.46,.38),("s2",7.4,12.09,.39,.3),("s3",11.9,17.12,.31,.23),("s4",16.91,22.10,.24,.15),("leader",21.9,27.62,.16,.058)]:
        f.stack("smooth-"+bone,bone,[(y0,.014,r0,r0*.94,2),(y1,.006,r1,r1*.93,2)],"mustard-flat","beech-bark-young",1.3)
    for i,(tag,y0,elbow,tip,rx,rz,rise) in enumerate(CROWNS):
        x,y,z=tip
        f.path("limb-"+tag,tag,[(.013,y0,0,.209),(*elbow,.127)],"brown-black","beech-wood",1.5,slender=True)
        f.path("limb-tip-"+tag,tag+"-b",[(*elbow,.128),(*tip,.053)],"burnt-orange-flat","beech-wood",1.55,slender=True)
        f.stack("leaf-curtain-"+tag,tag+"-b",[(y-rise,x-.04,.24*rx,.21*rz,2),(y-.5*rise,x-.07,.77*rx,.8*rz,3),(y,x,rx,rz,3),(y+.55*rise,x+.13,.83*rx,.79*rz,3),(y+rise,x+.18,.25*rx,.23*rz,2)],"teal-flat" if i%4!=3 else "mustard-flat","beech-leaf-shade",2+i*.05,zc=z)
        if i in windows:
            f.orb("light-gap-"+tag,tag+"-b",(x+.19*rx,y+.26*rise,z+.15*rz),(.67*rx,.6*rise,.63*rz),"mustard-flat","beech-leaf-sun",2.03+i*.05,steps=9)
    for j,(tag,x,y,z,r) in enumerate(TOP):
        f.orb("upper-dome-"+tag,tag,(x,y,z),(r,.99*r,r*.93),"teal-flat","beech-leaf-shade",3.1+j*.05,steps=12 if s<=100 else 8)
        if j in caps:
            f.orb("upper-light-"+tag,tag,(x-.2*r,y+.26*r,z+.13*r),(.62*r,.62*r,.65*r),"mustard-flat","beech-leaf-sun",3.13+j*.05,steps=8)
    ch=decisions(("Mature beech with smooth warm boles beneath deep, curtained foliage.","Ausgewachsene Rotbuche mit glatten warmen Stämmen unter tief herabhängendem Laub."),("Long low boughs sweep outward beneath overlapping high domes.","Lange untere Äste schwingen unter den überlappenden hohen Kuppeln nach aussen."),(f"{len(windows)} light windows and {len(caps)} upper highlights remain.",f"{len(windows)} Lichtfenster und {len(caps)} obere Lichter bleiben sichtbar."),("Bud scales and individual serrations are omitted.","Knospenschuppen und einzelne Blattrandzähne entfallen."))
    f.write(ch,ch,{"en":"Park beech composed as a deep curtain of petrol and gold.","de":"Parkbuche als tiefer Vorhang aus Petrol und Gold."} if s==50 else None)


if __name__=="__main__":
    canopy(50,list(range(19)),list(range(7)))
    canopy(100,[0,1,2,4,5,7,9,10,12,13,15,17,18],[0,2,4,6])
    canopy(200,[0,2,5,7,10,12,15],[1,4,6])
    canopy(500,[1,5,10,15],[4])
