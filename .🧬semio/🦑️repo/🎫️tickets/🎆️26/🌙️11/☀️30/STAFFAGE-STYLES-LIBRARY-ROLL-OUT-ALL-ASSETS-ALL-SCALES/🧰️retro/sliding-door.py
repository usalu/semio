"""🚪 Glazed sliding leaf suspended from two trolleys inside a slotted steel header."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-69-study"
def slider(s,glints,trolleys,bead):
    f=Fig("sliding-door","🧱️components/sliding-door",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):
        f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for j,x in enumerate([-.05,2.95]):
        box("rebated-jamb-"+str(j),"track",x,x+.10,0,2.05,-.05,.05,"teal-flat","steel",1.14)
        box("jamb-wipe-"+str(j),"track",x+.04,x+.06,.008,2.05,.048,.050,"mustard-flat","seal",1.15)
    for j,(y,v,z,w) in enumerate([(2.140,2.15,-.05,.05),(2.05,2.14,-.05,-.042),(2.05,2.14,.042,.05),(2.05,2.057,-.042,-.010),(2.05,2.057,.010,.042)]):
        box("header-channel-"+str(j),"track",-.05,3.05,y,v,z,w,"mustard-flat","steel",1.24)
    box("floor-guide","track",1.965,2.0,0,.045,-.020,.020,"teal-flat","steel",1.17)
    for j,x in enumerate([1,1.95]):box("leaf-stile-"+str(j),"leaf",x,x+.05,.03,2,-.025,.025,"teal-flat","steel",1.18)
    for j,(y,v) in enumerate([(.03,.13),(1.95,2)]):box("leaf-rail-"+str(j),"leaf",1.05,1.95,y,v,-.025,.025,"teal-flat","steel",1.18)
    box("single-glazing","leaf",1.05,1.95,.13,1.95,-.005,.005,"cream","glass",1.12)
    for j,(x,y,lenx) in enumerate(glints):f.slab("glazing-glint-"+str(j),"leaf",[(x,y),(x+lenx,y+lenx*.81),(x+lenx+.012,y+lenx*.81),(x+.012,y)],.005,.0056,"mustard-flat","glass",1.13)
    if bead:
        for j,x in enumerate([1.05,1.935]):box("glazing-bead-"+str(j),"leaf",x,x+.015,.13,1.95,.005,.012,"mustard-flat","steel",1.15)
    for j,x in enumerate([1.15,1.85]):
        box("trolley-"+str(j),"leaf",x-.045,x+.045,2.062,2.106,-.022,.022,"teal-flat","steel",1.19)
        box("suspension-"+str(j),"leaf",x-.008,x+.008,2.0,2.071,-.008,.008,"burnt-orange-flat","steel",1.20)
        if trolleys:
            for k,dx in enumerate([-.025,.025]):f.path("wheel-"+str(j)+str(k),"leaf",[(x+dx,2.069,-.037,.015),(x+dx,2.069,.037,.015)],"mustard-flat","steel",1.21)
    for j,z in enumerate([-.038,.038]):
        f.path("pull-"+str(j),"leaf",[(1.91,.92,z,.008),(1.91,1.22,z,.008)],"burnt-orange-flat","steel",1.22)
        for k,y in enumerate([.960,1.18]):f.path("pull-stud-"+str(j)+str(k),"leaf",[(1.91,y,.004 if z>0 else -.004,.007),(1.91,y,z,.007)],"burnt-orange-flat","steel",1.22)
    ch=decisions(("A single glass leaf hangs within the three-metre track opening.","Ein gläserner Flügel hängt in der drei Meter breiten Laufschienenöffnung."),("Two trolley chassis, paired pulls and a fixed floor guide describe the sliding action.","Zwei Laufwagen, beidseitige Griffe und eine feste Bodenführung zeigen die Schiebebewegung."),(f"{len(glints)} highlights identify the pane.",f"{len(glints)} Reflexstreifen kennzeichnen das Glas."),("Fine brush bristles are omitted.","Einzelne Bürstenborsten entfallen."))
    f.write(ch,ch,{"en":"Steel-framed sliding glass door.","de":"Stahlgerahmte Glasschiebetür."} if s==50 else None)
if __name__=="__main__":
    slider(50,[(1.16,.52,.39),(1.18,.59,.22),(1.52,1.30,.26)],True,True)
    slider(100,[(1.18,.55,.37),(1.54,1.32,.22)],True,True)
    slider(200,[(1.21,.66,.37)],False,True)
    slider(500,[(1.26,.79,.31)],False,False)
