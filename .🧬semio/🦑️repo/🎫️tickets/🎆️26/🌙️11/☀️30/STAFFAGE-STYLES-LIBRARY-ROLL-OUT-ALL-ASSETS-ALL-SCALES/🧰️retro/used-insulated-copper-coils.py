"""➰ Thirty-nine articulated spans of paired insulated refrigerant tubing, coiled upright on timber."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-72-study"
def linepair(s,liquid,suction,scuffs,tail):
    f=Fig("used-insulated-copper-coils","🧱️components/used-insulated-copper-coils",s,pen={50:.0030,100:.0027,200:.0022,500:.0016}[s])
    def box(tag,x,u,y,v,z,w,c):
        f.slab(tag,"pallet",[(x,y),(u,y),(u,v),(x,v)],z,w,c,"pallet-spruce",1.01+y*.1)
    for i,z in enumerate([-.30,-.05,.20]):
        box("runner-"+str(i),0,.8,0,.022,z,z+.10,"burnt-orange-flat")
        for j,x in enumerate([0,.328,.655]):box("block-"+str(i)+str(j),x,x+.145,.022,.1,z,z+.1,"mustard-flat")
    for j,x in enumerate([0,.328,.655]):box("crossrail-"+str(j),x,x+.145,.1,.122,-.3,.3,"burnt-orange-flat")
    for j,z in enumerate([-.30,-.0725,.155]):box("deck-"+str(j),0,.80,.122,.144,z,z+.145,"mustard-flat")
    for j,z in enumerate([-.0755,.0324]):box("coil-stop-"+str(j),.25,.55,.144,.194,z,z+.04,"burnt-orange-flat")
    for i in range(39):
        b=f"seg-{i:02}";start=tail if i==0 else -.002;end=.13-tail if i==38 else .132
        for tag,z,r in [("liquid",.0162,liquid),("suction",-.0178,suction)]:
            f.limb(b+"-"+tag,b,[(start,0,r,r,2,z),(end,0,r,r,2,z)],"teal-flat" if tag=="liquid" else "burnt-orange-flat","elastomer-foam",1.13+i*.0002)
            if i in scuffs:f.limb(b+"-wrap-"+tag,b,[(.058,0,r+.001,r+.001,2,z),(.070,0,r+.001,r+.001,2,z)],"mustard-flat","elastomer-foam",1.16+i*.0002)
            if i in [0,38]:
                x,u=(-.011,tail) if i==0 else (.13-tail,.144)
                f.limb(b+"-cut-"+tag,b,[(x,0,r*.31,r*.29,2,z),(u,0,r*.31,r*.29,2,z)],"mustard-flat","copper-oxidised",1.18)
    ch=decisions(("Two insulated refrigerant lines form a standing coil in a half-pallet cradle.","Zwei gedämmte Kältemittelleitungen bilden eine stehende Rolle auf einer Halbpalette."),("All thirty-nine paired segments can unfold. Exposed copper ends mark the cut pipes.","Alle neununddreißig Segmentpaare lassen sich abwickeln. Offene Kupferenden markieren die Schnittstellen."),(f"{len(scuffs)} worn bands distinguish successive turns.",f"{len(scuffs)} Gebrauchsspuren unterscheiden die Windungen."),("Foam pores are omitted.","Schaumporen entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Used insulated twin copper coil.","de":"Gebrauchte gedämmte Kupferdoppelrolle."} if s==50 else None)
if __name__=="__main__":
    linepair(50,.0162,.0178,[3,9,16,24,31,36],.021)
    linepair(100,.0164,.0178,[5,16,27,36],.023)
    linepair(200,.0166,.0178,[8,28],.026)
    linepair(500,.017,.018,[],.029)
