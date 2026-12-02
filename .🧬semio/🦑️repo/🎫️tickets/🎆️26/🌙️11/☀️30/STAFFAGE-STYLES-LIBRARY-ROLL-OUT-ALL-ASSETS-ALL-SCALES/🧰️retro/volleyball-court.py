"""🏟️ Sprung indoor volleyball court with contrasting free zone, service and attack marks."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-80-study"
def court(s,dashes,coach,covers):
    f=Fig("volleyball-court","🪑️objects/volleyball-court",s,pen=.001)
    def box(t,x,u,y,v,z,w,c,m,l):
        f.slab(t,"floor",[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
        f.body[-1]["sheet"]=True
    box("sprung-underlay",-15.5,15.5,-.040,-.025,-9.5,9.5,"mustard-flat","pu-foam-elastic",1.01)
    box("plywood",-15.5,15.5,-.025,-.007,-9.5,9.5,"cream","plywood-birch",1.02)
    for k,(x,u,z,w) in enumerate([(-15.5,-9,-9.5,9.5),(9,15.5,-9.5,9.5),(-9,9,-9.5,-4.5),(-9,9,4.5,9.5)]):
        box("apron-"+str(k),x,u,-.007,0,z,w,"teal-flat","pvc-free-zone",1.04)
    box("playing-surface",-9,9,-.007,0,-4.5,4.5,"burnt-orange-flat","pvc-court",1.05)
    for k,z in enumerate([-4.50,4.45]):box("touchline-"+str(k),-9,9,0,.0003,z,z+.05,"cream","line-paint",1.12)
    for k,x in enumerate([-9,-3,-.025,2.95,8.95]):box("cross-line-"+str(k),x,x+.05,0,.0003,-4.45,4.45,"cream","line-paint",1.13)
    for end,sign in enumerate([-1,1]):
        for side,sgn in enumerate([-1,1]):
            z=sgn*4.475
            box(f"service-{end}-{side}",min(sign*9.20,sign*9.35),max(sign*9.20,sign*9.35),0,.0003,z-.025,z+.025,"cream","line-paint",1.14)
            for k,off in enumerate(dashes):
                z=sgn*off
                box(f"attack-extension-{end}-{side}-{k}",sign*2.975-.025,sign*2.975+.025,0,.0003,z-.075,z+.075,"cream","line-paint",1.14)
        for k,off in enumerate(coach):
            x=sign*off;box(f"coach-{end}-{k}",x-.08,x+.08,0,.0003,-6.25,-6.20,"cream","line-paint",1.14)
    if covers:
        for j,z in enumerate([-5.5,5.5]):f.path("post-socket-"+str(j),"floor",[(0,-.002,z,.07),(0,.001,z,.07)],"mustard-flat","brass-cover",1.15)
    ch=decisions(("Orange playing floor within a teal free zone.","Orangefarbenes Spielfeld in einer petrolfarbenen Freizone."),("Two attack lines flank the centre line.","Die Angriffslinien flankieren die Mittellinie."),(f"{len(dashes)} attack extension dashes per side.",f"{len(dashes)} Striche je Angriffslinienverlängerung."),("Surface grain is omitted.","Die Oberflächenkörnung entfällt."))
    f.write(ch,ch,{"en":"Indoor volleyball court.","de":"Hallenvolleyballfeld."} if s==50 else None)
if __name__=="__main__":
    court(50,[4.775,5.125,5.475,5.825,6.175],[3.3,3.8,4.3,4.8,5.3,5.8,6.3,6.8,7.3,7.8,8.3,8.8],True)
    court(100,[4.775,5.125,5.475,5.825,6.175],[3.3,4.4,5.5,6.6,7.7,8.8],True)
    court(200,[4.775,5.475,6.175],[3.3,6.05,8.8],True)
    court(500,[4.775,6.175],[],False)
