"""🌳 Black alder with scalloped leaves in a narrow, ascending crown."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-16-study"
SLUG="black-alder"
CLUSTERS=[
    (1,2.50,5.86,1.05,1.46,1.08,1.72,4.0),(2,-2.62,6.42,1.16,1.36,1.21,1.69,4.6),
    (3,.64,7.44,-2.72,1.35,1.02,1.96,5.3),(4,1.96,8.52,2.24,1.56,1.48,1.97,6.2),
    (5,-2.75,9.33,-.67,1.23,1.65,2.04,7.1),(6,1.76,10.43,-2.32,1.67,1.41,2.17,8.0),
    (7,.10,11.38,2.57,1.91,1.16,2.10,9.0),(8,-1.84,12.37,-1.66,1.81,1.63,2.13,10.0),
    (9,2.07,13.43,-.45,1.48,1.57,2.04,11.2),(10,-.82,14.74,1.61,1.65,1.45,1.98,12.5),
    (11,-.32,15.87,-1.5,1.54,1.34,1.91,13.75),(12,.94,17.4,.51,1.17,1.09,1.58,15.5),
    (13,-.76,18.48,.10,.96,.96,1.34,17.0)]


def riverside(s,edges,lights):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.065}[s])
    f.stack("base-flare","root-plate",[(0,0,.49,.42,3),(.55,.015,.32,.28,3),(1.2,.008,.26,.23,3)],"brown-black","alder-bark",1)
    f.stack("trunk","stem-1",[(.49,.011,.31,.28,3),(2.3,-.033,.237,.21,3),(5.58,.018,.193,.18,3)],"brown-black","alder-bark",1)
    f.stack("central-stem","stem-2",[(5.39,.018,.20,.18,3),(8.44,-.011,.169,.15,3),(11.11,.013,.126,.112,3)],"burnt-orange-flat","alder-bark-young",1.1)
    upper="stem-2" if s==500 else "stem-3"
    f.stack("upper-stem",upper,[(10.9,.013,.13,.117,3),(13.7,-.026,.111,.095,3),(16.13,.003,.073,.066,3)],"burnt-orange-flat","alder-bark-young",1.1)
    f.stack("ascending-leader","stem-2" if s==500 else "leader",[(15.91,.003,.08,.07,3),(17.65,.016,.06,.053,3),(19.68,-.011,.022,.021,3)],"brown-black","alder-wood",1.1)
    for i,x,y,z,rx,rz,ry,y0 in CLUSTERS:
        branch="stem-2" if s==500 else "limb-"+str(i);bone="stem-2" if s==500 else "fol-"+str(i)
        f.path("ascending-branch-"+str(i),branch,[(0,y0,0,.12),(x*.43,y0+.26,z*.43,.092),(x*.8,y-.9,z*.78,.06),(x,y-.45,z,.036)],"brown-black","alder-wood",1.3,slender=True)
        ink="teal-flat" if i%4!=3 else "mustard-flat"
        f.stack("leaf-cloud-"+str(i),bone,[(y-ry,x-.09,.21*rx,.24*rz,2),(y-.55*ry,x-.02,.76*rx,.77*rz,3),(y+.02*ry,x,rx,rz,3),(y+.58*ry,x+.09,.81*rx,.79*rz,3),(y+ry,x+.11,.27*rx,.23*rz,2)],ink,"alder-leaf-shade",2+i*.09,zc=z)
        if i in edges:
            f.orb("scallop-"+str(i),bone,(x+.29*rx,y+.28*ry,z-.23*rz),(.67*rx,.71*ry,.67*rz),"teal-flat","alder-leaf-shade",2.05+i*.09,steps=9)
        if i in lights:
            f.orb("sunfleck-"+str(i),bone,(x-.19*rx,y+.41*ry,z+.16*rz),(.57*rx,.53*ry,.53*rz),"mustard-flat","alder-leaf-sun",2.07+i*.09,steps=8)
    f.stack("tip-cloud","stem-2" if s==500 else "fol-top",[(18.21,-.03,.47,.42,2),(19.08,-.05,.82,.72,3),(19.64,.01,.58,.52,3),(20,0,.11,.09,2)],"teal-flat","alder-leaf-sun",3.5)
    ch=decisions(("Black alder with a dark flared trunk and narrow, scalloped crown.","Schwarzerle mit dunklem Stammfuss und schmaler gelappter Krone."),("Ascending branches carry vertically overlapping leaf masses; the trunk stays visible below.","Aufsteigende Äste tragen senkrecht überlappende Laubmassen über dem sichtbaren Stamm."),(f"Thirteen crown masses retain {len(edges)} scallops and {len(lights)} sun flecks.",f"Dreizehn Kronenmassen behalten {len(edges)} Randlappen und {len(lights)} Lichtflecken."),("Catkin scales, small leaves and bark lenticels are omitted.","Kätzchenschuppen, kleine Blätter und Borkenporen entfallen."))
    f.write(ch,ch,{"en":"Riverside alder printed as an ascending chain of scalloped crowns.","de":"Ufererle als aufsteigende Kette gelappter Kronenformen."} if s==50 else None)


if __name__=="__main__":
    riverside(50,list(range(1,14)),[1,2,4,5,6,7,9,10,12,13])
    riverside(100,[1,2,4,5,6,7,9,10,12],[2,4,6,7,10,12])
    riverside(200,[1,4,6,9,12],[2,6,10])
    riverside(500,[4,7],[])
