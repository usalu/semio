"""🌧️ Willow with a split low trunk, sheltering cap and hanging leaf tresses."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-28-study"
SLUG="weeping-willow"
CURTAINS=[("w4",-6.81,8.35,.22,.46,1.31,1.16),("w4",-6.02,8.55,2.77,.68,1.38,1.21),("w3",-4.47,9.30,4.86,.34,1.47,1.33),("w2",-2.67,9.66,5.57,.82,1.48,1.35),("w1",-.66,9.13,5.60,.41,1.43,1.32),("e1",1.58,9.26,5.43,.57,1.44,1.38),("e2",3.55,9.53,4.87,.80,1.48,1.32),("e3",5.38,9.04,3.54,.34,1.41,1.28),("e4",6.60,8.41,.97,.56,1.35,1.24),("e4",6.40,8.48,-1.69,.75,1.35,1.27),("e3",5.02,9.07,-3.95,.36,1.40,1.32),("e2",3.08,9.61,-5.36,.63,1.46,1.42),("e1",.74,9.18,-5.59,.48,1.42,1.34),("w1",-1.56,9.19,-5.37,.77,1.43,1.45),("w2",-3.63,9.52,-4.75,.39,1.44,1.36),("w3",-5.49,8.97,-3.41,.68,1.39,1.28),("w4",-6.52,8.46,-1.80,.42,1.37,1.16)]

def tresses(s,printed,threads,inner):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.19,100:.145,200:.106,500:.065}[s])
    f.stack("river-foot","root-plate",[(0,0,.69,.59,4),(.16,.02,.56,.49,4),(.41,.026,.41,.38,4)],"brown-black","willow-bark",1)
    f.stack("low-trunk","trunk-1",[(.29,.018,.44,.40,4),(1.21,-.043,.39,.35,4),(2.28,.006,.33,.31,4)],"brown-black","willow-bark",1.3)
    f.stack("crooked-fork","trunk-2",[(2.15,0,.34,.31,4),(2.89,-.061,.31,.29,4),(3.68,-.10,.28,.26,4)],"burnt-orange-flat","willow-bark",1.45)
    for tag,sign in [("w",-1),("e",1)]:
        a="limb-"+tag+"-";p0=f.rest[a+"a"]["o"];kn=f.rest[a+"b"]["o"];top=f.rest[a+"c"]["o"]
        f.path("ascending-"+tag,a+"a",[(*p0,.32),((p0[0]+kn[0])*.5,5.40,.08,.23),(*kn,.19)],"burnt-orange-flat","willow-wood",1.6,slender=True)
        f.path("shoulder-"+tag,a+"b",[(*kn,.21),((kn[0]+top[0])*.5,9.21,.06,.15),(*top,.12)],"brown-black","willow-bark",1.75,slender=True)
        f.path("dipping-limb-"+tag,a+"c",[(*top,.13),(sign*5.36,9.10,0,.093),(sign*6.49,8.31,0,.057)],"burnt-orange-flat","willow-wood",1.8,slender=True)
        for j,z in enumerate([2.6,-2.8]):
            f.path(f"canopy-rib-{tag}-{j}",a+"b",[(kn[0],kn[1],0,.14),(sign*2.83,9.08,z*.52,.107),(sign*3.71,9.36,z,.069)],"brown-black","willow-wood",1.84,slender=True)
        f.orb("sheltering-cap-"+tag,"cap-"+tag,(sign*2.65,8.93,0),(4.33,2.15,5.45),"teal-flat","willow-leaf",2.0,steps=12 if s<=100 else 8)
    for i,(tag,x,h,z,lo,rx,rz) in enumerate(CURTAINS):
        b="curt-"+tag
        f.path("arch-spray-"+str(i),b,[(x*.73,h+.28,z*.66,.105),(x*.91,h+.20,z*.87,.083),(x,h-.08,z,.055)],"burnt-orange-flat","willow-wood",2.12,slender=True)
        f.stack("drooping-tress-"+str(i),b,[(lo,x+.10,.084,.085,3),(lo+.76,x+.08,.31*rx,.30*rz,3),(lo+(h-lo)*.43,x+.045,.73*rx,.71*rz,3),(h-1.10,x,rx,rz,3),(h-.19,x-.09,.79*rx,.80*rz,3),(h+.31,x-.14,.39*rx,.38*rz,3)],"mustard-flat" if i%4==1 else "teal-flat","willow-leaf",2.2+i*.041,zc=z)
        if i in printed:
            for j,u in enumerate(threads):
                f.path(f"pendant-switch-{i}-{j}",b,[(x+u*rx,h-.54,z+.62*rz,.049),(x+.76*u*rx,h-2.67,z+.68*rz,.041),(x+.55*u*rx,(h+lo)*.5,z+.65*rz,.03),(x+.20*u*rx,lo+.91,z+.24*rz,.014)],"burnt-orange-flat" if j%2 else "mustard-flat","willow-leaf",3.02,slender=True)
    for j,(x,z) in enumerate(inner):
        b="curt-"+("w1" if x<0 else "e1")
        f.path("inner-whip-"+str(j),b,[(x*.72,9.09,z*.70,.102),(x,8.61,z,.136),(x+.11,5.03,z+.04,.099),(x+.02,1.12,z+.08,.027)],"mustard-flat","willow-leaf",2.07,slender=True)
    ch=decisions(("Weeping willow with a low fork and long hanging curtains.","Trauerweide mit tiefer Stammgabel und langen hängenden Laubvorhängen."),("Two arching scaffold limbs spread beneath a wide sheltering cap.","Zwei bogenförmige Gerüstäste tragen eine breite schützende Kappe."),(f"{len(printed)} tresses carry {len(threads)} pendant switches.",f"{len(printed)} Laubsträhnen tragen je {len(threads)} hängende Ruten."),("Individual fine leaf teeth are omitted.","Einzelne feine Blattrandzähne entfallen."))
    f.write(ch,ch,{"en":"Long willow curtains sweep almost to the ground.","de":"Lange Weidenschleppen reichen fast bis zum Boden."} if s==50 else None)

if __name__=="__main__":
    tresses(50,list(range(17)),[-.33,.06,.42],[(-2.9,1.8),(2.4,1.5),(-1.7,-2.2),(3.1,-1.8)])
    tresses(100,[0,1,2,4,5,7,8,10,11,13,15,16],[-.26,.30],[(-2.8,1.8),(2.4,1.5),(-1.7,-2.2)])
    tresses(200,[0,2,4,6,8,10,12,14,16],[.13],[(-2.5,1.6),(2.4,-1.7)])
    tresses(500,[1,5,9,13],[.12],[])
