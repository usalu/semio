"""🐴 Two worn horse panels on a three-piece helical playground spring."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-49-study"
def pony(s,edge,coilsteps,bolts,mark):
    f=Fig("used-spring-rocker","🪑️objects/used-spring-rocker",s,pen={50:.013,100:.010,200:.007,500:.005}[s])
    f.stack("buried-footing","footing",[(-.4,0,.25,.25,18),(0,0,.25,.25,18)],"cream","concrete-c20-25",1.01)
    f.stack("anchor-plate","footing",[(0,0,.128,.123,10),(.015,0,.128,.123,10)],"burnt-orange-flat","steel-galvanised-weathered",1.07)
    for k in range(3):
        b="spring-"+str(k+1);y=.026+.09267*k
        stations=[]
        for j in range(coilsteps+1):
            t=j/coilsteps;a=2*math.pi*(1.75*(k+t))
            stations.append((.09*math.cos(a),y+.09267*t,.09*math.sin(a),.010))
        f.path("spring-winding-"+str(k),b,stations,"teal-flat" if k!=0 else "burnt-orange-flat","spring-steel-painted",1.12)
    f.stack("upper-clamp","body",[(.307,0,.11,.08,12),(.325,0,.11,.08,12)],"mustard-flat","steel-galvanised-weathered",1.17)
    for j,z in enumerate([-.099,.080]):
        prof=[(x,y-.024 if j==0 and x==.255 and y>.79 else y) for x,y in edge]
        f.slab("horse-panel-"+str(j),"body",prof,z,z+.019,"burnt-orange-flat","hdpe-red-faded",1.33 if j==0 else 1.24)
        f.orb("eye-"+str(j),"body",(.338,.714,z+(.020 if j else -.001)),(.014,.014,.003),"brown-black","hdpe-blue-faded",1.36)
    f.slab("saddle","body",[(-.130,.49),(.10,.49),(.10,.509),(-.13,.509)],-.081,.081,"mustard-flat","hdpe-blue-faded",1.29)
    f.slab("base-board","body",[(-.183,.320),(.173,.320),(.173,.341),(-.183,.341)],-.082,.082,"teal-flat","hdpe-green-faded",1.21)
    for tag,x,y,lo,hi in [("handle",.27,.660,-.181,.20),("footrest",.13,.345,-.197,.197)]:
        f.path(tag+"-axle","body",[(x,y,-.101,.013),(x,y,.101,.013)],"mustard-flat","steel-galvanised-weathered",1.39)
        for k,(a,b) in enumerate([(lo,-.099),(.099,hi)]):
            f.path(f"{tag}-grip-{k}","body",[(x,y,a,.016),(x,y,b,.017)],"teal-flat","hdpe-green-faded",1.40)
    for i,(x,y) in enumerate(bolts):
        f.path("panel-stud-"+str(i),"body",[(x,y,-.104,.006),(x,y,.104,.006)],"mustard-flat","steel-galvanised-weathered",1.37)
    if mark:f.slab("old-sticker","body",[(-.224,.412),(-.162,.420),(-.161,.443),(-.222,.435)],-.101,-.099,"cream","hdpe-red-faded",1.38)
    ch=decisions(("Faded red spring pony with a chipped ear and one shortened grip.","Verblasstes rotes Federpferd mit beschädigtem Ohr und einem verkürzten Griff."),("Two horse silhouettes flank the saddle, above three separately moving spring sections.","Zwei Pferdesilhouetten fassen den Sattel ein. Darunter bewegen sich drei getrennte Federabschnitte."),(f"{len(bolts)} visible panel studs.",f"{len(bolts)} sichtbare Plattenbolzen."),("Small scratches in the plastic are omitted.","Kleine Kratzer im Kunststoff entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used spring-mounted rocking horse.","de":"Gebrauchtes Federwipppferd."} if s==50 else None)
if __name__=="__main__":
    pony(50,[(-.450,.415),(-.413,.536),(-.367,.599),(-.298,.578),(-.242,.526),(-.144,.496),(-.056,.489),(.071,.493),(.128,.557),(.171,.668),(.212,.746),(.231,.794),(.255,.820),(.281,.761),(.304,.794),(.321,.779),(.325,.751),(.379,.737),(.431,.706),(.500,.668),(.493,.630),(.455,.607),(.384,.625),(.345,.633),(.298,.577),(.260,.482),(.212,.357),(.146,.320),(-.228,.324),(-.306,.366),(-.339,.472),(-.386,.475)],36,[(-.215,.365),(.168,.364),(-.103,.501),(.086,.497)],True)
    pony(100,[(-.450,.415),(-.411,.541),(-.363,.599),(-.293,.576),(-.213,.511),(-.085,.49),(.071,.493),(.14,.576),(.212,.746),(.255,.820),(.282,.762),(.308,.789),(.329,.749),(.401,.728),(.500,.668),(.484,.621),(.451,.608),(.345,.633),(.273,.514),(.210,.358),(.146,.320),(-.228,.324),(-.306,.366),(-.34,.472),(-.386,.475)],30,[(-.215,.365),(.168,.364)],True)
    pony(200,[(-.450,.415),(-.371,.598),(-.291,.574),(-.19,.504),(-.075,.49),(.071,.493),(.15,.60),(.255,.820),(.283,.762),(.321,.77),(.368,.738),(.500,.668),(.482,.615),(.348,.632),(.269,.502),(.210,.358),(.146,.320),(-.228,.324),(-.309,.373),(-.35,.476)],24,[(-.215,.365),(.168,.364)],False)
    pony(500,[(-.450,.415),(-.366,.597),(-.214,.518),(-.080,.49),(.071,.493),(.255,.820),(.292,.754),(.378,.736),(.500,.668),(.474,.616),(.349,.632),(.211,.358),(.146,.320),(-.228,.324),(-.349,.476)],18,[],False)
