"""🍼 Used lacquered beech cot with a sliding bar group and a repaired slatted base."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-35-study"

def nursery(s,pickets,endbars,laths,chips):
    f=Fig("used-baby-cot","🛋️furniture/used-baby-cot",s,pen={50:.023,100:.018,200:.013,500:.009}[s])
    wood="beech-lacquered-aged"
    for end,x in [("head",.020),("foot",1.270)]:
        for side,z in [("l",.325),("r",-.325)]:
            f.stack("square-post-"+end+"-"+side,"frame",[(.070,x,.020,.020,8),(.860,x,.020,.020,8),(.879,x,.014,.014,5)],"burnt-orange-flat",wood,2.24,zc=z)
            b="castor-"+end[0]+side;w="wheel-"+end[0]+side;xw=.030 if end=="head" else 1.260
            f.path("castor-fork-"+end+side,b,[(x,.080,z,.009),(x,.050,z,.011),(xw,.029,z,.010)],"mustard-flat","steel-zinc",2.10,slender=True)
            f.orb("wheel-"+end+side,w,(xw,.025,z),(.024,.025,.014),"brown-black","castor-rubber",2.14,steps=12 if s<=100 else 8)
            if s<=100:f.orb("wheel-hub-"+end+side,w,(xw,.025,z+(.012 if z>0 else -.012)),(.008,.008,.003),"cream" if end=="head" and side=="l" else "mustard-flat","castor-polyamide",2.19,steps=8)
        for tag,y0,y1 in [("upper",.815,.861),("lower",.139,.180)]:
            f.slab(f"{end}-{tag}-rail","frame",[(x-.015,y0),(x+.015,y0),(x+.015,y1),(x-.015,y1)],-.313,.313,"burnt-orange-flat",wood,2.30)
        for j,z in enumerate(endbars):
            f.stack(f"end-picket-{end}-{j}","bars-"+end,[(.165,x,.010,.010,3),(.829,x,.010,.010,3)],"mustard-flat",wood,2.22,zc=z)
    for side,z in [("right",-.325),("left",.325)]:
        for tag,y0,y1 in [("upper",.815,.860),("lower",.139,.182)]:
            f.slab(f"{side}-{tag}-rail","frame",[(.038,y0),(1.252,y0),(1.252,y1),(.038,y1)],z-.015,z+.015,"burnt-orange-flat",wood,2.31)
        for j in pickets:
            x=.107+.07687*j;bone="slip-bars" if side=="right" and j in [6,7,8] else "bars-"+side
            f.stack(f"side-picket-{side}-{j}",bone,[(.165,x,.010,.010,3),(.829,x,.010,.010,3)],"teal-flat" if bone=="slip-bars" else "mustard-flat",wood,2.25,zc=z)
    for i,x in enumerate(laths):
        material="pine-slat-replacement" if abs(x-.641)<.002 else "beech-slat"
        f.slab("rebuilt-lath-"+str(i),"base",[(x-.022,.439),(x+.022,.439),(x+.022,.464),(x-.022,.464)],-.306,.306,"cream" if material.startswith("pine") else "mustard-flat",material,2.37)
    for j,z in enumerate([-.299,.299]):
        f.slab("base-side-"+str(j),"base",[(.045,.418),(1.245,.418),(1.245,.442),(.045,.442)],z-.014,z+.014,"burnt-orange-flat","beech-slat",2.35)
    f.stack("mattress","mattress",[(.469,.645,.588,.290,5),(.480,.645,.600,.300,5),(.555,.645,.600,.300,5),(.570,.645,.586,.291,5)],"cream","mattress-cover",2.41)
    for j,(x,z) in enumerate(chips):
        f.path("lacquer-chip-"+str(j),"frame",[(x-.013,.853,z,.0025),(x+.003,.853,z,.003),(x+.017,.850,z,.001)],"cream",wood,2.49,slender=True)
    ch=decisions(("Used beech cot with removable bars and a replaced pine base slat.","Gebrauchtes Buchenbett mit herausnehmbaren Stäben und ersetzter Kieferlatte."),("Four castors, end pickets, paired side rails and an independent mattress base retain the cot outline.","Vier Rollen, Gitterstäbe, Seitenholme und separater Matratzenboden bewahren die Bettform."),(f"{len(pickets)} side pickets, {len(endbars)} end pickets and {len(chips)} lacquer chips.",f"{len(pickets)} Seitenstäbe, {len(endbars)} Endstäbe und {len(chips)} Lackabplatzer."),("Fine scratches between the rails are omitted.","Feine Kratzer zwischen den Holmen entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used beech cot with three teal slip bars.","de":"Gebrauchtes Buchenbett mit drei petrolfarbenen Schlupfstäben."} if s==50 else None)

if __name__=="__main__":
    nursery(50,list(range(15)),[-.252,-.168,-.084,0,.084,.168,.252],[.112,.190,.268,.346,.424,.502,.580,.641,.720,.798,.876,.954,1.032,1.110,1.188],[(.220,-.339),(.360,.339),(.819,-.339),(1.144,-.339)])
    nursery(100,[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14],[-.245,-.124,0,.124,.245],[.127,.254,.380,.508,.641,.770,.898,1.026,1.154],[(.220,-.339),(.819,-.339)])
    nursery(200,[0,2,4,6,7,8,10,12,14],[-.225,0,.225],[.150,.395,.641,.888,1.135],[(.819,-.339)])
    nursery(500,[0,3,6,8,11,14],[-.212,0,.212],[.192,.641,1.096],[])
