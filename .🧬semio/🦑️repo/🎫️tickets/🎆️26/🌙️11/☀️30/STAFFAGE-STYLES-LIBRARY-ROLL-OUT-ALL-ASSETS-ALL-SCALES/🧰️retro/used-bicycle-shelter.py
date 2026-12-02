"""🚲 Four-panel cantilever shelter with four stands and a locked city bicycle."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-44-study"
def shelter(s,spokes,ribs,moss):
    f=Fig("used-bicycle-shelter","🪑️objects/used-bicycle-shelter",s,pen={50:.023,100:.019,200:.014,500:.010}[s])
    def rod(tag,b,stations,c,m,z):
        f.path(tag,b,stations,c,m,z)
    for letter,z in zip("abc",[-2.4,0,2.4]):
        post,beam,brace=["post-"+letter,"beam-"+letter,"brace-"+letter]
        f.stack(post+"-plate",post,[(0,-.8,.115,.115,14),(.018,-.8,.115,.115,14)],"burnt-orange-flat","steel-rusted",1.01,zc=z)
        f.stack(post+"-column",post,[(.017,-.8,.050,.05,12),(2.32,-.8,.050,.05,12)],"teal-flat","galv-weathered",1.08,zc=z)
        f.run(beam+"-rafter",beam,[(-1.05,2.278,.060,.030,10),(1.05,2.462,.060,.030,10)],"teal-flat","galv-weathered",1.12,zc=z)
        rod(brace,brace,[(-.78,1.676,z,.030),(.239,2.361,z,.030)],"burnt-orange-flat","steel-rusted",1.11)
    for i,x in enumerate([-.98,.008,.986]):
        y=2.348+.0875*(x+1.05)
        rod("roof-purlin-"+str(i),"ground",[(x,y,-2.496,.030),(x,y,2.496,.030)],"mustard-flat","alu-weathered",1.18)
    for i,z in enumerate([-1.875,-.625,.625,1.875]):
        b="panel-"+str(i+1)
        f.board(b+"-sheet",b,[(-.03,-.615),(2.138,-.615),(2.138,.615),(-.03,.615)],0,.015,"cream" if i!=2 else "mustard-flat","pc-yellowed" if i!=2 else "pc-clear",1.21)
        for j,w in enumerate(ribs):
            f.board(b+"-channel-"+str(j),b,[(-.03,w-.004),(2.138,w-.004),(2.138,w+.004),(-.03,w+.004)],.015,.026,"mustard-flat","alu-weathered",1.24)
        if moss and i in (0,1,3):
            f.board(b+"-moss",b,[(-.026,-.32),(.10,-.29),(.072,-.20),(.014,-.15),(-.026,-.11)],.015,.022,"teal-flat","moss-litter",1.25)
    for j,z in enumerate([-2.50,-1.25,0,1.25,2.50]):
        rod("roof-bar-"+str(j),"panel-"+str(min(j+1,4)),[(-1.075,2.41,z,.025),(1.053,2.59,z,.025)],"teal-flat","alu-weathered",1.27)
    for i,(x,y) in enumerate([(-1.170,2.313),(-1.116,2.274),(-1.061,2.313)]):
        rod("gutter-fold-"+str(i),"gutter",[(x,y,-2.52,.012),(x,y,2.52,.012)],"burnt-orange-flat","galv-sheet",1.29)
    rod("rainwater-pipe","downpipe",[(-1.116,.035,2.4,.038),(-1.116,2.27,2.4,.038)],"teal-flat","galv-weathered",1.15)
    for i,z in enumerate([-1.8,-.6,.6,1.8]):
        b="stand-"+str(i+1)
        rod(b+"-loop",b,[(-.301,0,z,.024),(-.301,.595,z,.024),(-.279,.685,z,.024),(-.211,.756,z,.024),(-.142,.776,z,.024),(.239,.776,z,.024),(.333,.741,z,.024),(.393,.659,z,.024),(.401,.596,z,.024),(.401,0,z,.024)],"burnt-orange-flat","galv-worn",1.44)
        rod(b+"-crossbar",b,[(-.300,.36,z,.018),(.40,.36,z,.018)],"mustard-flat","galv-worn",1.45)
    for i,x in enumerate([-.55,.55]):
        pts=[(x+.335*math.cos(j*2*math.pi/28),.351+.335*math.sin(j*2*math.pi/28),-.38,.016) for j in range(29)]
        rod("tyre-"+str(i),"bike",pts,"brown-black","rubber-weathered",1.51)
        for j in range(spokes):
            a=math.pi*j/spokes;dx=.318*math.cos(a);dy=.318*math.sin(a)
            rod(f"spoke-{i}-{j}","bike",[(x-dx,.351-dy,-.38,.003),(x+dx,.351+dy,-.38,.003)],"mustard-flat","bike-steel",1.48)
    nodes=[(-.55,.351),(-.31,.865),(.208,.815),(-.089,.311),(-.55,.351)]
    for j,(a,b) in enumerate(zip(nodes,nodes[1:])):
        rod("bicycle-tube-"+str(j),"bike",[(*a,-.380,.017),(*b,-.380,.017)],"teal-flat","bike-steel",1.57)
    for tag,a,b in [("seat-tube",(-.089,.311),(-.34,.944)),("fork",(.208,.815),(.55,.351)),("stem",(.208,.815),(.239,.987)),("rear-carrier",(-.75,.738),(-.36,.738))]:
        rod(tag,"bike",[(*a,-.380,.015),(*b,-.380,.015)],"burnt-orange-flat","bike-steel",1.59)
    f.orb("saddle","bike",(-.34,.947,-.38),(.096,.028,.064),"brown-black","rubber-weathered",1.60)
    rod("handlebar","bike",[(.215,.991,-.60,.013),(.244,1.008,-.53,.014),(.244,1.008,-.23,.014),(.215,.991,-.16,.013)],"brown-black","rubber-weathered",1.60)
    for sh in f.views["plan"]:
        if sh["id"].startswith(("panel-","roof-bar")):sh["z"]+=1
    ch=decisions(("Open municipal bicycle shelter with a single parked bicycle under four roof sheets.","Offener städtischer Radunterstand mit abgestelltem Fahrrad unter vier Dachplatten."),("Three cantilever frames hold the sloping canopy and rear gutter over four rounded parking hoops.","Drei Kragrahmen tragen das geneigte Dach mit rückseitiger Rinne über vier gerundeten Anlehnbügeln."),(f"{spokes} pairs of spokes per wheel.",f"{spokes} Speichenpaare pro Rad."),("Small fasteners are omitted.","Kleine Befestigungsteile entfallen."))
    f.write(ch,ch,{"en":"Weathered bicycle shelter and city bicycle.","de":"Verwitterter Fahrradunterstand mit Stadtrad."} if s==50 else None)
if __name__=="__main__":
    shelter(50,9,[-.42,-.22,0,.22,.42],True)
    shelter(100,6,[-.36,0,.36],True)
    shelter(200,4,[-.25,.25],False)
    shelter(500,2,[],False)
