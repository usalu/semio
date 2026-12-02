"""📦 Three reused cartons with hinged top flaps on a flattened fourth box."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-47-study"
def cartons(s,creases,labels,strokes):
    f=Fig("used-moving-boxes","🪑️objects/used-moving-boxes",s,pen={50:.012,100:.009,200:.007,500:.005}[s])
    def box(tag,bone,x0,x1,y0,y1,z0,z1,c,m,order):
        f.stack(tag,bone,[(y0,(x1+x0)/2,(x1-x0)/2,(z1-z0)/2,25),(y1,(x1+x0)/2,(x1-x0)/2,(z1-z0)/2,25)],c,m,order,zc=(z1+z0)/2)
    box("flattened-carton","flat-box",-.480,.480,0,.014,-.350,.350,"mustard-flat","kraft-board-worn",1.01)
    for i,x in enumerate(creases):
        box("fold-"+str(i),"flat-box",x-.002,x+.002,.014,.0145,-.344,.342,"burnt-orange-flat","kraft-board-worn",1.03)
    for n,(lo,hi) in enumerate([(.014,.356),(.356,.710),(.710,1.064)],1):
        bone="box-"+str(n);c=["mustard-flat","burnt-orange-flat","mustard-flat"][n-1]
        box("sole-"+str(n),bone,-.303,.303,lo,lo+.007,-.167,.167,c,"kraft-board",1.12)
        for k,z in enumerate([-.169,.169]):
            box(f"long-wall-{n}-{k}",bone,-.307,.307,lo,hi,z-.003,z+.003,c,"kraft-board",1.20)
        for k,x in enumerate([-.303,.303]):
            box(f"end-wall-{n}-{k}",bone,x-.004,x+.004,lo,hi,-.165,.165,c,"kraft-board",1.21)
            f.orb(f"handgrip-{n}-{k}",bone,(x+(.0045 if x>0 else -.0045),hi-.079,0),(.001,.013,.047),"brown-black","kraft-board-worn",1.27)
        if n<3:
            for k,z in enumerate([-.0825,.0825]):
                box(f"lid-{n}-{k}",bone,-.306,.306,hi-.007,hi,z-.082,z+.082,c,"kraft-board",1.24)
            box("packing-strip-"+str(n),bone,-.307,.307,hi,hi+.0003,-.023,.023,"teal-flat","packing-tape",1.31)
        if n in labels:
            f.slab("old-address-"+str(n),bone,[(-.170,lo+.120),(.03,lo+.120),(.03,lo+.220),(-.170,lo+.220)],-.173,-.172,"cream","paper-label",1.30)
            if strokes:
                for i,y in enumerate([.143,.161,.183]):
                    f.path(f"old-ink-{n}-{i}",bone,[(-.145,lo+y,-.174,.0015),(-.008+i*.006,lo+y,-.174,.0015)],"brown-black","paper-label",1.33)
                f.path("cancelled-"+str(n),bone,[(-.153,lo+.133,-.174,.002),(.011,lo+.201,-.174,.002)],"burnt-orange-flat","paper-label",1.34)
    for b,x0,x1,z0,z1,y in [("flap-r",-.307,.307,-.165,0,1.057),("flap-l",-.307,.307,0,.165,1.057),("flap-f",.135,.3,-.165,.165,1.050),("flap-b",-.3,-.135,-.165,.165,1.050)]:
        box(b,b,x0,x1,y,y+.007,z0,z1,"mustard-flat" if b[-1] in "rl" else "burnt-orange-flat","kraft-board",1.28)
        if b[-1] in "rl":
            za,zb=(-.024,0) if b.endswith("r") else (0,.024)
            box(b+"-tape",b,x0,x1,1.064,1.0643,za,zb,"teal-flat","packing-tape",1.32)
    f.slab("grip-repair","box-2",[(-.076,.565),(-.061,.547),(.084,.59),(.068,.606)],.172,.173,"teal-flat","packing-tape",1.31)
    ch=decisions(("Three used cartons stand on a fourth folded flat.","Drei gebrauchte Umzugskartons stehen auf einem vierten, flach gefalteten Karton."),("The compressed lower box, crossed-out old labels and patched handhold distinguish the stack. The upper carton has four separate flaps.","Der gestauchte untere Karton, durchgestrichene Altetiketten und der geflickte Griff kennzeichnen den Stapel. Der oberste Karton hat vier einzelne Klappen."),(f"{len(labels)} old paper labels at this scale.",f"{len(labels)} alte Papieretiketten in diesem Maßstab."),("Fine corrugation lines are omitted.","Feine Wellpappenlinien entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Reused moving boxes with taped seams.","de":"Wiederverwendete Umzugskartons mit Klebebandnähten."} if s==50 else None)
if __name__=="__main__":
    cartons(50,[-.324,-.181,.175,.332],[1,2,3],True)
    cartons(100,[-.325,.332],[1,2,3],True)
    cartons(200,[.332],[1,3],False)
    cartons(500,[],[1],False)
