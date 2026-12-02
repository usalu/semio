"""🏗 Painted wide-flange column with four cut anchors, stiffened base and wrapped lifting sling."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-68-study"
def column(s,rust,nuts,fillet):
    f=Fig("reclaimed-steel-column","🧱️components/reclaimed-steel-column",s,pen={50:.0040,100:.0035,200:.0028,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):
        f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    for b,x in [("bearer-a",.62),("bearer-b",2.82)]:box(b,b,x,x+.16,0,.16,-.5,.5,"mustard-flat","softwood-weathered",1.01)
    paint="steel-painted"
    box("bottom-flange","column",.025,3.58,.16,.193,-.10,.10,"teal-flat",paint,1.10)
    box("column-web","column",.025,3.58,.193,.327,-.0045,.0045,"teal-flat",paint,1.11)
    box("top-flange","column",.025,3.58,.327,.36,-.10,.10,"teal-flat",paint,1.14)
    box("base","base-plate",0,.025,.06,.46,-.15,.15,"burnt-orange-flat","steel-rusted",1.15)
    for i,(y,v) in enumerate([(.36,.46),(.16,.06)]):
        f.slab("base-rib-"+str(i),"base-plate",[(.025,y),(.175,y),(.025+fillet,v)],-.006,.006,"mustard-flat","steel-rusted",1.17)
    for j,y in enumerate([.105,.415]):
        for k,z in enumerate([-.09,.09]):
            f.run("anchor-"+str(j)+str(k),"base-plate",[(.025,y,.022,.022,2),(.068,y,.019,.019,2)],"mustard-flat","steel-rusted",1.18,zc=z)
            if nuts:f.run("nut-"+str(j)+str(k),"base-plate",[(.031,y,.026,.026,4),(.047,y,.025,.025,4)],"burnt-orange-flat","steel-rusted",1.19,zc=z)
    box("head","head-plate",3.58,3.6,.14,.38,-.11,.11,"burnt-orange-flat","steel-rusted",1.15)
    f.slab("cut-gusset","column",[(2.95,.36),(3.25,.36),(3.19,.408),(3.05,.44),(2.97,.425)],-.006,.006,"burnt-orange-flat","steel-rusted",1.16)
    for i,x in enumerate(rust):f.slab("paint-loss-"+str(i),"column",[(x,.239),(x+.07,.225),(x+.13,.238),(x+.115,.252),(x+.03,.257)],.0045,.005,"burnt-orange-flat","steel-rusted",1.12)
    for j,(y,v,z,w) in enumerate([(.135,.158,-.125,.125),(.36,.385,-.125,.125),(.158,.36,-.125,-.104),(.158,.36,.104,.125)]):box("sling-bight-"+str(j),"sling",1.645,1.695,y,v,z,w,"mustard-flat","polyester-sling",1.21)
    box("sling-tail","sling",1.669,2.683,.36,.385,-.0125,.0125,"mustard-flat","polyester-sling",1.22)
    ch=decisions(("Stockyard column lies on cross-bearers between its rust-red base and cap plates.","Lagernde Stahlstütze auf Querhölzern zwischen rostroter Fuß- und Kopfplatte."),("Web, flanges, cut gusset and four anchor stubs travel with the column.","Steg, Gurte, Knotenblechrest und vier Ankerstummel folgen der Stütze."),(f"{len(rust)} exposed rust scars.",f"{len(rust)} freiliegende Roststellen."),("Loose scale is omitted.","Lose Rostschuppen entfallen."))
    f.write(ch,ch,{"en":"Reclaimed steel column.","de":"Wiedergewonnene Stahlstütze."} if s==50 else None)
if __name__=="__main__":
    column(50,[.32,.81,1.45,2.46,3.23],True,.012)
    column(100,[.42,1.45,2.49],True,.016)
    column(200,[.56,2.46],False,.021)
    column(500,[],False,.029)
