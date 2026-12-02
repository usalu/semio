"""🪜 Graduated pine shelving ladder with rear prop, chipped second shelf and a moving blanket."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-38-study"

def steps(s,pins,cleats,chip,blanketstripe):
    f=Fig("used-folding-bookcase-ladder","🛋️furniture/used-folding-bookcase-ladder",s,pen={50:.026,100:.019,200:.014,500:.010}[s])
    f.slab("folded-pad","blanket",[(.550,0),(1.050,0),(1.050,.016),(1.042,.020),(.558,.020),(.550,.016)],-.450,.450,"teal-flat","felt-blanket",1.82)
    if blanketstripe:
        for i,z in enumerate([-.387,.387]):
            f.slab("woven-edge-"+str(i),"blanket",[(.551,.019),(1.049,.019),(1.049,.021),(.551,.021)],z-.006,z+.006,"mustard-flat","felt-blanket",1.90)
    for side,z in [("l",.286),("r",-.286)]:
        f.slab("raked-front-"+side,"ladder",[(.309,0),(.352,.007),(.080,1.782),(.035,1.775)],z-.014,z+.014,"burnt-orange-flat","pine-aged",2.05)
        f.slab("rear-prop-"+side,"rear",[(.001,0),(.034,0),(.034,1.794),(.029,1.800),(.005,1.800),(.001,1.792)],z-.014,z+.014,"mustard-flat","pine-aged",2.06)
        f.slab("pivot-strap-"+side,"rear",[(.007,1.738),(.068,1.742),(.073,1.763),(.011,1.784)],z-.018,z+.018,"teal-flat","steel-zinc",2.21)
        f.orb("hinge-"+side,"ladder",(.059,1.760,z),(.011,.011,.021),"brown-black","steel-zinc",2.28,steps=8)
    for i,(y,end) in enumerate([(.242,.303),(.602,.247),(.902,.200),(1.202,.154),(1.502,.107)],1):
        bone=f"shelf-{i}";far=-.243 if i==2 else -.268
        f.slab("graduated-board-"+str(i),bone,[(.005,y+.003),(.008,y),(end-.005,y),(end,y+.004),(end,y+.014),(end-.004,y+.018),(.005,y+.018)],far,.268,"mustard-flat" if i%2 else "burnt-orange-flat","pine-board",2.16)
        if i==2 and chip:
            f.slab("exposed-wood",bone,[(.007,y),(.165,y),(.211,y+.012),(.007,y+.017)],-.267,-.243,"cream","pine-raw",2.20)
        if i in cleats:
            for j,z in enumerate([-.258,.258]):
                f.slab(f"cleat-{i}-{j}",bone,[(.023,y-.019),(end-.025,y-.018),(end-.020,y),(.020,y)],z-.009,z+.009,"burnt-orange-flat","beech",2.13)
        if i in pins:
            for k,z in enumerate([-.271,.271]):f.orb(f"pin-{i}-{k}",bone,(end-.015,y+.009,z),(.007,.007,.012),"brown-black","steel-zinc",2.26,steps=8)
    f.slab("wall-anchor","wall-anchor",[(.001,1.700),(.019,1.700),(.022,1.755),(.017,1.760),(0,1.760)],.244,.272,"teal-flat","steel-zinc",2.22)
    ch=decisions(("Folding bookcase ladder with five graduated hinged shelves.","Klappbares Leiterregal mit fünf abgestuften klappbaren Böden."),("Front stiles lean back to meet the straight rear prop at steel hinges.","Die vorderen Holme neigen sich bis zu den Stahlscharnieren am geraden hinteren Gestell."),("A chipped edge marks the second shelf and a folded moving pad lies nearby.","Eine bestoßene Kante kennzeichnet den zweiten Boden, daneben liegt eine gefaltete Umzugsdecke."),("Pine growth rings are omitted.","Jahresringe des Kiefernholzes entfallen."))
    f.write(ch,ch,{"en":"Used folding pine ladder bookcase.","de":"Gebrauchtes klappbares Leiterregal aus Kiefer."} if s==50 else None)

if __name__=="__main__":
    steps(50,[1,2,3,4,5],[1,2,3,4,5],True,True)
    steps(100,[1,3,5],[1,2,3,4,5],True,True)
    steps(200,[1,5],[1,3,5],True,False)
    steps(500,[],[],False,False)
