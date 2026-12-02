"""⚽ Welded municipal goal with worn sockets, sagging crossbar and rigid mesh."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-47-study"
def goal(s,columns,tiers,roofribs,patches):
    f=Fig("used-football-goal","🪑️objects/used-football-goal",s,pen={50:.023,100:.019,200:.015,500:.011}[s])
    f.stack("worn-goalmouth","goal-mouth",[(-.10,0,1.08,1.90,2),(-.012,0,1.25,2.20,2),(.000,0,1.23,2.18,2)],"mustard-flat","soil-compacted",1.01)
    for side,z in [("right",-2.54),("left",2.54)]:
        f.stack("concrete-socket-"+side,"ground",[(-.60,0,.20,.20,16),(0,0,.20,.20,16)],"cream","concrete-c20",1.04,zc=z)
        f.stack("rear-footing-"+side,"ground",[(-.40,-1.50,.15,.15,14),(0,-1.50,.15,.15,14)],"cream","concrete-c20",1.04,zc=z)
        f.stack("upright-"+side,"post-"+side,[(-.45,0,.032,.032,10),(.018,0,.040,.040,14),(2.040,0,.040,.040,14)],"cream","steel-white-coated",1.29,zc=z)
        f.stack("rusted-foot-"+side,"post-"+side,[(.001,0,.043,.043,12),(.068,0,.042,.042,12)],"burnt-orange-flat","steel-rusted",1.31,zc=z)
        b="side-"+side
        f.path("ground-strut-"+side,b,[(0,.032,z,.024),(-1.50,.032,z,.024)],"teal-flat","steel-galvanised-weathered",1.22)
        f.path("raked-leg-"+side,b,[(-1.50,.032,z,.024),(-.80,1.976,z,.024)],"teal-flat","steel-galvanised-weathered",1.22)
        f.path("top-strut-"+side,b,[(-.80,1.976,z,.024),(0,2.038,z,.024)],"teal-flat","steel-galvanised-weathered",1.23)
    f.path("bent-crossbar","crossbar",[(0,2.04,-2.58,.040),(0,2.025,-1.37,.040),(0,2.01,0,.040),(0,2.025,1.37,.040),(0,2.04,2.58,.040)],"cream","steel-white-coated",1.32,n=12)
    for b,x,y in [("rear-bottom",-1.50,.032),("rear-top",-.80,1.976)]:
        f.path(b,b,[(x,y,-2.54,.024),(x,y,2.54,.024)],"teal-flat","steel-galvanised-weathered",1.24)
    for i in range(columns+1):
        z=-2.54+i*5.08/columns;dent=.05*(1-min(1,abs(z-.65)/1.5))
        f.path("rear-wire-"+str(i),"mesh",[(-1.50,.035,z,.007),(-1.17-dent,.96,z,.007),(-.8,1.977,z,.007)],"teal-flat","steel-mesh-galvanised",1.15)
        f.path("roof-wire-"+str(i),"mesh",[(-.80,1.976,z,.006),(0,2.025,z,.006)],"teal-flat","steel-mesh-galvanised",1.16)
    for i in range(1,tiers+1):
        t=i/(tiers+1);y=.032+1.944*t;x=-1.5+.7*t
        f.path("back-crosswire-"+str(i),"mesh",[(x,y,-2.54,.006),(x-.04*math.sin(math.pi*t),y,.60,.006),(x,y,2.54,.006)],"burnt-orange-flat","steel-mesh-galvanised",1.16)
        for side,z in enumerate([2.54,-2.54]):
            f.path(f"side-crosswire-{side}-{i}","mesh",[(x,y,z,.006),(-.025,y,z,.006)],"teal-flat","steel-mesh-galvanised",1.17)
    for i in range(1,roofribs+1):
        t=i/(roofribs+1)
        f.path("roof-crosswire-"+str(i),"mesh",[(-.8*t,2.026-.05*t,-2.54,.006),(-.8*t,2.026-.05*t,2.54,.006)],"burnt-orange-flat","steel-mesh-galvanised",1.18)
        for side,z in enumerate([2.54,-2.54]):
            f.path(f"side-upright-{side}-{i}","mesh",[(-1.50*t,.032,z,.007),(-.8*t,1.976,z,.007)],"teal-flat","steel-mesh-galvanised",1.17)
    f.orb("football","ball",(-.9,.110,1.6),(.109,.110,.109),"cream","football-pu",1.38)
    for i,(dx,dy,dz) in enumerate(patches):
        f.orb("ball-panel-"+str(i),"ball",(-.9+dx,.110+dy,1.60+dz),(.023,.022,.021),"brown-black","football-pu",1.40)
    ch=decisions(("Five-metre municipal goal with welded side bows and a football in the worn goalmouth.","Fünf Meter breites Bolzplatztor mit geschweißten Seitenbügeln und Ball im abgetretenen Torraum."),("The white crossbar dips at midspan; the coloured steel grid bows behind it.","Die weiße Latte hängt mittig durch. Das farbige Stahlgitter wölbt sich dahinter."),(f"{columns} rear mesh bays across the goal.",f"{columns} Gitterfelder über die Torbreite."),("Individual coating flakes are omitted.","Einzelne Lackabplatzer entfallen."))
    f.write(ch,ch,{"en":"Used steel playground football goal.","de":"Gebrauchtes Stahl-Bolzplatztor."} if s==50 else None)
if __name__=="__main__":
    goal(50,42,16,7,[(.080,.030,.052),(-.065,.048,.061),(.035,.084,-.044),(-.056,-.043,-.071)])
    goal(100,30,12,5,[(.080,.030,.052),(-.065,.048,.061),(.035,.084,-.044)])
    goal(200,20,8,3,[(.080,.030,.052),(-.065,.048,.061)])
    goal(500,12,5,2,[(.080,.030,.052)])
