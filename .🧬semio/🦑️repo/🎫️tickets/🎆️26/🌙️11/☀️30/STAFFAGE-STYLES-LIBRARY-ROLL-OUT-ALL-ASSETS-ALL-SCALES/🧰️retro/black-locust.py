"""🌼 Crooked black locust with open leaf arches and pendant flower racemes."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-17-study"
SLUG="black-locust"
ARMS=[
    (1,4.74,(-1.45,7.88,-.47),(-3.53,10.31,-1.06),2.24,2.01,1.66),
    (2,4.04,(1.31,5.34,1.99),(2.54,6.17,4.04),2.02,1.94,1.43),
    (3,4.44,(1.33,5.53,-1.97),(2.49,6.21,-4.01),2.09,1.88,1.42),
    (4,5.99,(-.94,7.43,1.96),(-2.41,8.48,4.0),2.13,1.93,1.52),
    (5,7.19,(2.56,8.45,.49),(4.85,9.24,1.01),2.06,1.85,1.49),
    (6,8.39,(-.59,9.93,-1.96),(-1.52,10.99,-4.02),2.06,1.88,1.62),
    (7,10.09,(-1.66,11.76,.75),(-3.73,12.95,1.62),2.05,1.88,1.63),
    (8,11.28,(2.07,12.81,-.73),(4.06,13.89,-1.58),1.96,1.80,1.56),
    (9,12.48,(.49,14.1,1.66),(.75,15.29,3.54),1.94,1.75,1.53),
    (10,14.28,(-.67,15.73,-.81),(-1.92,16.9,-1.83),1.72,1.52,1.37),
    (11,15.48,(1.32,16.81,.53),(2.59,17.92,1.17),1.49,1.39,1.34)]


def racemes(s,lobes,flowers):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.18,100:.14,200:.1,500:.065}[s])
    f.stack("root-collar","root-plate",[(0,0,.53,.47,3),(.48,.04,.32,.28,3)],"brown-black","locust-bark",1)
    for k,stations in [
        ("trunk",[(.41,.03,.35,.29,3),(2.53,.09,.26,.23,3),(5.07,.32,.23,.21,3)]),
        ("ld1",[(4.9,.31,.23,.20,3),(7.22,.19,.19,.16,3),(9.57,.16,.155,.14,3)]),
        ("ld2",[(9.42,.16,.16,.14,3),(11.64,.25,.13,.12,3),(13.75,.38,.108,.094,3)]),
        ("ld3",[(13.61,.38,.11,.095,3),(15.51,.34,.083,.072,3),(17.61,.27,.055,.047,3)])]:
        f.stack("wood-"+k,k,stations,"brown-black","locust-bark",1.3)
    for i,y0,(mx,my,mz),(x,y,z),rx,rz,ry in ARMS:
        b="l"+str(i)
        f.path("limb-base-"+str(i),b+"-a",[(.25,y0,0,.18),(mx*.49+.1,(my+y0)*.5,mz*.53,.123),(mx,my,mz,.093)],"burnt-orange-flat","locust-wood",1.4,slender=True)
        f.path("limb-elbow-"+str(i),b+"-b",[(mx,my,mz,.095),(mx*.5+x*.5,my*.44+y*.56,mz*.5+z*.5,.062),(x,y,z,.035)],"brown-black","locust-wood",1.45,slender=True)
        bone="fol-"+b
        f.stack("leaf-arch-"+str(i),bone,[(y-ry,x-.09,.25*rx,.27*rz,2),(y-.5*ry,x-.06,.82*rx,.8*rz,3),(y,x,rx,rz,3),(y+.53*ry,x+.09,.83*rx,.84*rz,3),(y+ry,x+.16,.23*rx,.22*rz,2)],"teal-flat","locust-leaf-shade",2+i*.09,zc=z)
        if i in lobes:
            f.orb("pinnate-light-"+str(i),bone,(x+.18*rx,y+.26*ry,z-.18*rz),(.67*rx,.62*ry,.67*rz),"mustard-flat","locust-leaf-sun",2.05+i*.09,steps=9)
        if i in flowers:
            for j,(dx,dz,dy) in enumerate(((-.33,.16,0),(.04,.04,-.2),(.35,-.11,.12))):
                px=x+dx*rx;pz=z+dz*rz;h=y-.5*ry+dy
                f.stack(f"raceme-{i}-{j}","raceme-"+b,[(h-.85,px,.052,.045,2),(h-.71,px-.03,.13,.11,2),(h-.52,px,.18,.16,3),(h-.27,px+.03,.17,.14,3),(h,px+.02,.08,.07,2)],"cream","locust-flower",3.3,zc=pz,role="detail")
    f.stack("top-leaflets","fol-top",[(17.65,.27,.48,.41,2),(18.34,.3,1.15,1.06,3),(19.11,.29,.88,.84,3),(19.78,.23,.13,.12,2)],"teal-flat","locust-leaf-sun",3.6)
    ch=decisions(("Crooked black locust with open arches of leaflets and cream flower racemes.","Krumme Robinie mit offenen Fiederlaub-Bögen und cremefarbenen Blütentrauben."),("The leaders kink gently and each flower cluster hangs below a spreading limb.","Die Leittriebe knicken leicht; jede Blütentraube hängt unter einem ausladenden Ast."),(f"{len(lobes)} sunlit lobes and {3*len(flowers)} racemes remain.",f"{len(lobes)} Lichtlappen und {3*len(flowers)} Trauben bleiben sichtbar."),("Individual leaflet margins and flower stamens are omitted.","Einzelne Fiederblattränder und Staubblätter entfallen."))
    f.write(ch,ch,{"en":"Flowering locust in warm cream, gold and petrol.","de":"Blühende Robinie in warmem Creme, Gold und Petrol."} if s==50 else None)


if __name__=="__main__":
    racemes(50,list(range(1,12)),list(range(2,10)))
    racemes(100,[1,2,3,4,5,7,9,10],[2,3,4,5,7,9])
    racemes(200,[1,3,5,7,10],[2,4,7])
    racemes(500,[3,7],[2,5])
