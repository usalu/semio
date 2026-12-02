"""🏓 Precast outdoor table with worn paintwork and a perforated steel net."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-45-study"
def table(s,holes,breaks,caps):
    f=Fig("used-concrete-table-tennis","🪑️objects/used-concrete-table-tennis",s,pen={50:.017,100:.014,200:.010,500:.008}[s])
    def box(tag,bone,x0,x1,y0,y1,z0,z1,c,m,order):
        f.stack(tag,bone,[(y0,(x1+x0)/2,(x1-x0)/2,(z1-z0)/2,20),(y1,(x1+x0)/2,(x1-x0)/2,(z1-z0)/2,20)],c,m,order,zc=(z1+z0)/2)
    for tag,x in [("a",-.78),("b",.78)]:
        foot="foot-"+tag;ground="footing-"+tag
        box(ground,ground,x-.20,x+.20,-.8,0,-.65,.65,"burnt-orange-flat","concrete-footing",1.01)
        f.stack(foot,foot,[(0,x,.060,.55,10),(.10,x,.060,.55,12),(.23,x,.060,.43,10),(.56,x,.060,.36,9),(.70,x,.06,.45,10)],"cream","concrete-precast",1.08)
        f.stack("haunch-"+tag,foot,[(.620,x,.060,.39,10),(.7,x,.110,.45,12)],"mustard-flat","concrete-precast",1.11)
        for k,z in enumerate([-.38,.38]):
            f.path(f"dowel-{tag}-{k}",foot,[(x,.63,z,.010),(x,.752,z,.010)],"brown-black","stainless-dowel",1.13)
            if caps:f.orb(f"flush-cap-{tag}-{k}","table",(x,.7605,z),(.028,.0015,.028),"brown-black","epdm-cap",1.48)
    box("underslab","table",-1.354,1.354,.700,.725,-.749,.749,"mustard-flat","concrete-precast",1.25)
    box("bevelled-edge","table",-1.370,1.370,.725,.758,-.7625,.7625,"cream","concrete-precast",1.28)
    box("playing-surface","table",-1.370,1.370,.758,.760,-.7625,.7625,"teal-flat","coating-acrylic",1.33)
    for i,(l,r) in enumerate(breaks):
        for j,z in enumerate([-.748,0,.748]):
            w=.009 if j!=1 else .003
            box(f"paint-{j}-{i}","table",l,r,.760,.761,z-w,z+w,"cream","paint-white",1.43)
    for j,x in enumerate([-1.357,1.357]):
        box("baseline-"+str(j),"table",x-.010,x+.010,.760,.761,-.750,.750,"cream","paint-white",1.43)
    box("steel-net","net",-.003,.003,.760,.9125,-.7625,.7625,"burnt-orange-flat","steel-net",1.54)
    for j in range(holes):
        z=-.71+1.42*j/max(holes-1,1)
        for k,y in enumerate([.797,.865]):
            f.orb(f"perforation-{j}-{k}","net",(.004,y,z+(.012 if k else 0)),(.001,.012,.018),"brown-black","steel-net",1.56)
    for j,z in enumerate([-.7675,.7675]):
        box("net-post-"+str(j),"net",-.040,.040,.705,.9125,z-.006,z+.006,"mustard-flat","steel-net",1.59)
        f.orb("fixing-"+str(j),"net",(0,.728,z),(.012,.012,.013),"brown-black","stainless-dowel",1.60)
    ch=decisions(("Outdoor table-tennis table with a permanent perforated net.","Tischtennisplatte im Freien mit festem Lochblechnetz."),("Two precast feet support the teal playing surface above separate buried footings.","Zwei Betonfüße tragen das petrolfarbene Spielfeld über getrennten Fundamenten."),(f"{holes*2} dark perforations across the net.",f"{holes*2} dunkle Lochungen im Netz."),("Small chips in the concrete aggregate are omitted.","Kleine Abplatzungen im Betonzuschlag entfallen."))
    f.write(ch,ch,{"en":"Used precast table tennis table.","de":"Gebrauchte Tischtennisplatte aus Betonfertigteilen."} if s==50 else None)
if __name__=="__main__":
    table(50,27,[(-1.35,-.84),(-.83,-.27),(-.25,.44),(.46,1.35)],True)
    table(100,17,[(-1.35,-.28),(-.25,.44),(.46,1.35)],True)
    table(200,9,[(-1.35,-.26),(-.25,1.35)],False)
    table(500,5,[(-1.35,1.35)],False)
