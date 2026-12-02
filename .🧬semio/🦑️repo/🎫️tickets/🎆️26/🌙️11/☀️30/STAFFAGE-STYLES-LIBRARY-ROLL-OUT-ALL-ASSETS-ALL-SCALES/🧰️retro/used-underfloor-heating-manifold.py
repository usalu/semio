"""♨ Eight-circuit manifold in an open steel cabinet lying face up inside its shipping crate."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-74-study"
def distributor(s,rings,clips):
    f=Fig("used-underfloor-heating-manifold","🧱️components/used-underfloor-heating-manifold",s,pen={50:.0036,100:.0031,200:.0025,500:.0018}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for i,z in enumerate([-.465,-.04,.385]):box("skid-"+str(i),"crate",0,.855,0,.08,z,z+.08,"burnt-orange-flat","spruce-crate",1.01)
    box("crate-floor","crate",.022,.833,.08,.102,-.443,.443,"mustard-flat","spruce-crate",1.02)
    for j,x in enumerate([0,.833]):box("crate-end-"+str(j),"crate",x,x+.022,.080,.262,-.465,.465,"burnt-orange-flat","spruce-crate",1.11)
    for j,z in enumerate([-.465,.443]):box("crate-side-"+str(j),"crate",.022,.833,.080,.262,z,z+.022,"mustard-flat","spruce-crate",1.12)
    box("cabinet-back","cabinet",.075,.780,.102,.105,-.390,.390,"cream","cabinet-steel",1.04)
    for j,x in enumerate([.075,.777]):box("cabinet-end-"+str(j),"cabinet",x,x+.003,.105,.227,-.39,.39,"teal-flat","cabinet-steel",1.09)
    for j,z in enumerate([-.390,.387]):box("cabinet-side-"+str(j),"cabinet",.075,.780,.105,.227,z,z+.003,"teal-flat","cabinet-steel",1.09)
    box("terminal-box","cabinet",.325,.525,.103,.142,-.37,-.30,"mustard-flat","pa-white",1.08)
    for j,(tag,x,y) in enumerate([("supply",.295,.182),("return",.475,.147)]):
        f.path(tag+"-bar","manifold",[(x,y,-.29,.0175),(x,y,.25,.0175)],"teal-flat","stainless-steel",1.16+j*.001)
        f.path(tag+"-valve","manifold",[(x,y,.245,.023),(x,y,.308,.023)],"mustard-flat","brass-nickel",1.17)
        box(tag+"-lever","manifold",x-.040,x+.040,y+.018,y+.030,.27,.29,"burnt-orange-flat" if j==0 else "teal-flat","lever-red" if j==0 else "lever-blue",1.19)
        f.path(tag+"-main-stub","manifold",[(x,y,.29,.012),(x+.071,y,.325,.012),(x+.13,y,.325,.012)],"burnt-orange-flat","copper-oxidised",1.11)
    for j in range(8):
        z=-.175+.050*j
        for k,(x,y) in enumerate([(.295,.182),(.475,.147)]):
            f.run(f"branch-{j}-{k}","manifold",[(x+.016,y,.012,.012,4),(x+.046,y,.012,.012,4),(x+.048,y,.0085,.0085,2),(.695,y,.0085,.0085,2)],"mustard-flat" if k==0 else "cream","pex-white",1.10+k*.003,zc=z)
        f.run("flow-meter-"+str(j),"manifold",[(.195,.182,.010,.010,2),(.211,.182,.013,.013,2),(.278,.182,.012,.012,2)],"mustard-flat","psu-clear",1.17,zc=z)
        f.run("actuator-"+str(j),"manifold",[(.407,.147,.016,.016,4),(.443,.147,.018,.018,4),(.457,.147,.011,.011,4)],"teal-flat","pa-white",1.17,zc=z)
        if j in rings:f.run("flow-mark-"+str(j),"manifold",[(.221,.182,.013,.013,2),(.226,.182,.013,.013,2)],"burnt-orange-flat","lever-red",1.18,zc=z)
    for j,z in enumerate(clips):box("cross-bracket-"+str(j),"manifold",.255,.50,.110,.121,z,z+.022,"mustard-flat","galvanised-steel",1.07)
    for shape in f.views["elevation"]+f.views["front"]:
        if shape["id"].startswith("crate-") and not shape["id"].endswith("floor"):shape["z"]=1.24
    ch=decisions(("Eight metered circuits remain in their doorless cabinet laid flat inside a spruce crate.","Acht gemessene Kreise liegen im türlosen Schrank flach in der Fichtenholzkiste."),("Two parallel manifold bars carry separate flow meters and return actuators above sixteen clipped tube stubs.","Zwei Verteilerbalken tragen Durchflussmesser und Rücklaufantriebe über sechzehn gekappten Rohrstutzen."),(f"{len(rings)} meter graduation bands.",f"{len(rings)} Markierungen an den Durchflussmessern."),("Individual scale numerals are omitted.","Einzelne Skalenwerte entfallen."))
    f.write(ch,ch,{"en":"Used underfloor heating manifold.","de":"Gebrauchter Fußbodenheizungsverteiler."} if s==50 else None)
if __name__=="__main__":
    distributor(50,list(range(8)),[-.24,.22])
    distributor(100,[0,2,4,6],[-.24,.22])
    distributor(200,[0,7],[-.24,.22])
    distributor(500,[],[])
