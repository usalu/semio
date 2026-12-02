"""🪵 Hand-hewn salvaged oak beam with a sawn end, empty stud and brace mortises, and a half-lap tongue."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-66-study"
def oak(s,sockets,pegs,checks,arr):
    f=Fig("reclaimed-oak-beam","🧱️components/reclaimed-oak-beam",s,pen={50:.0040,100:.0033,200:.0025,500:.0018}[s])
    for name,x in [("left",1.05),("right",4.15)]:
        f.slab("bearer-"+name,"bearer-"+name,[(x-.050,0),(x+.050,0),(x+.050,.100),(x-.050,.100)],-.300,.300,"mustard-flat","softwood",1.06)
    side=[(0,.100),(4.900,.100),(4.900,.340),(.014,.340)]
    for tag,l,r in [("near",-.100,-.025),("far",.025,.100)]:
        f.slab(tag+"-cheek","beam",side,l,r,"burnt-orange-flat","oak-weathered",1.15)
    profile=[(0,.100),(4.900,.100),(4.900,.340)]
    for start,end,depth,splay in reversed(sockets):
        profile.extend([(end,.340),(end-splay,.340-depth),(start,.340-depth),(start,.340)])
    profile.append((.014,.340))
    for i,(start,end,depth,splay) in enumerate(sockets):
        y=.340-depth
        f.slab("mortise-bottom-"+str(i),"beam",[(start,y-.002),(end-splay,y-.002),(end-splay,y),(start,y)],-.024,.024,"brown-black","oak-weathered",1.17)
    f.slab("mortised-core","beam",profile,-.025,.025,"mustard-flat","oak-weathered",1.15)
    f.slab("half-lap","beam",[(4.900,.100),(5.200,.100),(5.200,.217),(5.195,.220),(4.900,.220)],-.100,.100,"mustard-flat","oak-fresh",1.17)
    f.slab("sawn-end","beam",[(0,.100),(.004,.100),(.018,.340),(.014,.340)],-.100,.100,"cream","oak-fresh",1.18)
    for i,x in enumerate(pegs):
        for j,z in enumerate([-.1005,.1005]):f.orb("peg-hole-"+str(i)+str(j),"beam",(x,.292,z),(.0125,.0125,.001),"brown-black","oak-weathered",1.19)
    for i,(x,y,span) in enumerate(checks):
        f.path("hewing-check-"+str(i),"beam",[(x,y,-.101,.0015),(x+.28*span,y+.003,-.101,.002),(x+.71*span,y-.004,-.101,.0015),(x+span,y+.002,-.101,.0015)],"brown-black","oak-weathered",1.19)
    for i,(x,w) in enumerate(arr):f.path("top-edge-scar-"+str(i),"beam",[(x,.341,-.072,.002),(x+w,.341,-.077,.002)],"cream","oak-fresh",1.19)
    ch=decisions(("Hewn oak from a dismantled timber frame, on two bearers.","Behauener Eichenbalken aus einem rückgebauten Fachwerk auf zwei Unterlegern."),("The old stud and brace pockets interrupt the top, and a half-lap survives at the far end.","Alte Ständer- und Strebenzapfenlöcher unterbrechen die Oberseite, am Ende bleibt eine Überblattung."),(f"{len(sockets)} mortises retained.",f"{len(sockets)} Zapfenlöcher dargestellt."),("Individual saw fibres are omitted.","Einzelne Sägefasern entfallen."))
    f.write(ch,ch,{"en":"Reclaimed oak beam with old joinery.","de":"Wiedergewonnener Eichenbalken mit alten Holzverbindungen."} if s==50 else None)
if __name__=="__main__":
    oak(50,[(.331,.469,.074,0),(1.581,1.719,.074,0),(2.831,2.969,.074,0),(3.422,3.620,.060,.061),(4.082,4.220,.075,0)],[.400,1.650,2.900,3.515,4.150],[(.64,.188,.48),(2.04,.254,.33),(3.79,.180,.47)],[(.15,.090),(2.22,.213)])
    oak(100,[(.330,.470,.074,0),(1.580,1.720,.074,0),(2.830,2.970,.074,0),(3.420,3.620,.060,.058),(4.080,4.220,.075,0)],[.400,1.650,2.900,4.150],[(.66,.188,.45),(3.80,.183,.42)],[(2.24,.201)])
    oak(200,[(.328,.472,.074,0),(1.578,1.722,.074,0),(2.828,2.972,.074,0),(3.420,3.621,.061,.055),(4.078,4.222,.075,0)],[.400,2.900,4.150],[(.68,.189,.43)],[])
    oak(500,[(.325,.475,.076,0),(1.575,1.725,.076,0),(2.825,2.975,.076,0),(3.418,3.623,.063,.050),(4.075,4.225,.076,0)],[],[],[])
