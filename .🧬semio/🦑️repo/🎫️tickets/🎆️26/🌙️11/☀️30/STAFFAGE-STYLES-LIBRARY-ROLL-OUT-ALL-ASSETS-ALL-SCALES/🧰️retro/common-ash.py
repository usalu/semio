"""🌳 Mature ash with a three-way fork, long grey boughs and open foliage."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-17-study"
SLUG="common-ash"
BOUGHS=[
    ("t1-1",(.05,5.9,.03),(1.41,7.65,2.72),(2.83,9.40,5.22),2.02,1.80,2.02),
    ("t1-2",(.05,6.15,.04),(-3.04,7.96,-.43),(-6.13,9.67,-.89),2.18,2.07,1.91),
    ("t1-3",(.05,6.4,.04),(1.78,8.06,-2.24),(3.50,9.67,-4.43),2.10,2.28,1.96),
    ("t2-1",(.04,8,.05),(-1.24,9.96,2.21),(-2.63,11.86,4.52),2.21,2.36,2.03),
    ("t2-2",(.04,8.25,.05),(-1.15,10.29,-2.27),(-2.38,12.25,-4.61),2.29,2.52,2.13),
    ("t2-3",(.04,8.5,.05),(2.43,10.37,.06),(4.92,12.16,.11),2.51,2.24,2.19)]
CROWN=[
    ("lead-a-1",3.17,15.10,2.42,2.57,2.39,2.52),("lead-b-1",-4.89,15.24,1.72,2.76,2.55,2.59),
    ("lead-c-1",2.80,15.41,-4.81,2.50,2.59,2.52),("lead-a-2",4.48,18.55,2.50,2.49,2.32,2.65),
    ("lead-b-2",-3.49,18.00,3.10,2.56,2.41,2.49),("lead-c-2",-2.64,17.92,-4.46,2.48,2.62,2.42),
    ("lead-a-3",3.58,21.03,1.98,2.17,2.16,2.39),("lead-b-3",-4.36,20.32,2.29,2.44,2.26,2.47),
    ("lead-c-3",1.94,19.65,-4.05,2.21,2.40,2.34),("lead-a-b",2.09,22.94,1.15,2.09,2.03,2.66),
    ("lead-b-b",-2.59,21.47,1.82,2.27,2.17,2.64),("lead-c-b",-.44,20.45,-3.42,2.33,2.23,2.49)]


def fork(s,leaflets,highlights):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.18,100:.14,200:.1,500:.065}[s])
    f.stack("flared-foot","root-plate",[(0,0,.8,.67,3),(.48,.015,.48,.41,3)],"brown-black","ash-bark",1)
    f.stack("ash-trunk","trunk",[(.41,0,.5,.43,3),(2.7,.02,.4,.35,3),(5.62,.052,.32,.28,3)],"brown-black","ash-bark",1.2)
    f.stack("fork-base","s1",[(5.38,.05,.33,.29,3),(7.86,.035,.28,.25,3),(9.99,.034,.24,.21,3)],"burnt-orange-flat","ash-bark-young",1.3)
    for k,start,bend,tip in [
        ("a",(.03,9.55,.06),(1.29,15.49,.61),(3.15,21.26,1.58)),
        ("b",(.03,9.75,.06),(-1.55,14.93,.99),(-3.76,19.69,2.36)),
        ("c",(.03,9.9,.06),(-.18,14.62,-1.84),(-.38,18.73,-3.99))]:
        f.path("leader-"+k,"lead-"+k,[(*start,.255),(*bend,.166)],"burnt-orange-flat","ash-wood",1.45,slender=True)
        f.path("leader-tip-"+k,"lead-"+k+"-b",[(*bend,.168),(*tip,.068)],"brown-black","ash-wood",1.45,slender=True)
    for j,(b,start,elbow,tip,rx,rz,ry) in enumerate(BOUGHS):
        f.path("low-branch-"+b,b,[(*start,.199),(*elbow,.121)],"burnt-orange-flat","ash-wood",1.6,slender=True)
        f.path("low-fork-"+b,b+"-b",[(*elbow,.124),(*tip,.052)],"brown-black","ash-wood",1.6,slender=True)
        x,y,z=tip
        f.orb("low-foliage-"+b,b+"-b",(x,y,z),(rx,ry,rz),"teal-flat","ash-leaf-shade",2.1+j*.05,steps=9)
        if j in leaflets:
            f.orb("low-light-"+b,b+"-b",(x-.21*rx,y+.26*ry,z+.23*rz),(.67*rx,.61*ry,.63*rz),"mustard-flat","ash-leaf-sun",2.15+j*.05,steps=8)
    for i,(bone,x,y,z,rx,rz,ry) in enumerate(CROWN):
        f.stack("crown-"+str(i),bone,[(y-ry,x-.09,.25*rx,.23*rz,2),(y-.5*ry,x-.04,.82*rx,.77*rz,2),(y,x,rx,rz,3),(y+.51*ry,x+.09,.85*rx,.85*rz,3),(y+ry,x+.18,.22*rx,.2*rz,2)],"mustard-flat" if i%4==1 else "teal-flat","ash-leaf-shade",2.5+i*.06,zc=z)
        if i in highlights:
            f.orb("sunlit-crown-"+str(i),bone,(x+.21*rx,y+.25*ry,z+.18*rz),(.67*rx,.62*ry,.63*rz),"teal-flat" if i%4==1 else "mustard-flat","ash-leaf-sun",2.53+i*.06,steps=8)
    ch=decisions(("Mature ash with a high triple fork and a broad broken crown.","Ausgewachsene Esche mit hohem Dreifachzwiesel und breiter aufgelockerter Krone."),("Six low boughs open out below three tall leaders, leaving gaps between foliage islands.","Sechs untere Äste öffnen sich unter drei hohen Leittrieben mit Lücken im Laub."),(f"{len(leaflets)} lower and {len(highlights)} upper light shapes remain.",f"{len(leaflets)} untere und {len(highlights)} obere Lichtformen bleiben sichtbar."),("Individual black buds and fine leaflets are omitted.","Einzelne schwarze Knospen und kleine Fiederblättchen entfallen."))
    f.write(ch,ch,{"en":"Mature park ash drawn around its three-way scaffold.","de":"Alte Parkesche mit dreifach gegabeltem Astgerüst."} if s==50 else None)


if __name__=="__main__":
    fork(50,list(range(6)),list(range(12)))
    fork(100,[0,1,2,4,5],[0,1,3,4,6,8,9,10])
    fork(200,[1,4,5],[1,3,6,9])
    fork(500,[1],[3,9])
