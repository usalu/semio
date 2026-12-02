"""🪟 Sandstone sill, corniced lintel and two rebated jambs on a crane-fork pallet."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-67-study"
def surround(s,chip,relief,patch,deck):
    f=Fig("reclaimed-sandstone-window-surround","🧱️components/reclaimed-sandstone-window-surround",s,pen={50:.004,100:.0035,200:.003,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):
        f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    timber="softwood-weathered"
    stone="sandstone-weathered"
    steel="steel-painted"
    for j,z in enumerate([-.885,-.535]):box("runner-"+str(j),"pallet",0,1.8,0,.1,z,z+.1,"burnt-orange-flat",timber,1)
    for j,(x,u) in enumerate(deck):box("deck-"+str(j),"pallet",x,u,.1,.122,-.885,-.085,"mustard-flat",timber,1.01)
    for j,x in enumerate([.3085,1.4115]):
        box("bearer-"+str(j),"pallet",x,x+.08,.122,.202,-.845,-.125,"burnt-orange-flat",timber,1.02)
        for tag,y,z,w in [("a",.362,-.805,-.545),("b",.502,-.415,-.165)]:box("spacer-"+tag+str(j),"spacers-"+tag,x,x+.08,y,y+.08,z,w,"mustard-flat",timber,1.16)
    box("sill-bed","sill",.1,1.7,.202,.315,-.788,-.55,"cream",stone,1.11)
    f.slab("sill-drip","sill",[(.1,.270),(1.7,.270),(1.7,.318),(1.68,.326),(.1,.326)],-.8,-.772,"mustard-flat",stone,1.12)
    box("sill-shoulder","sill",.1,1.7,.315,.347,-.772,-.55,"cream",stone,1.13)
    for j,(x,u) in enumerate([(.1,.4),(1.4,1.7)]):box("sill-seat-"+str(j),"sill",x,u,.347,.362,-.772,-.55,"cream",stone,1.14)
    box("lintel-bed","lintel",.1,1.7,.202,.242,-.370,-.170,"cream",stone,1.11)
    f.slab("lintel-field","lintel",[(.1,.242),(1.7,.242),(1.7,.45-chip),(1.7-chip,.45),(.1,.45)],-.39,-.17,"cream",stone,1.12)
    f.slab("lintel-cornice","lintel",[(.1,.45),(1.7-chip,.45),(1.7-chip*1.6,.502),(.1,.502)],-.41,-.170,"mustard-flat",stone,1.14)
    if relief:box("lintel-bead","lintel",.1,1.7-chip,.428,.442,-.401,-.389,"mustard-flat",stone,1.13)
    for b,y,z in [("jamb-left",.442,-.75),("jamb-right",.582,-.37)]:
        box(b+"-shaft",b,.15,1.65,y,y+.174,z,z+.2,"cream",stone,1.23)
        f.slab(b+"-rebate",b,[(.15,y+.174),(1.65,y+.174),(1.65,y+.22-chip),(1.65-chip,y+.22),(.15,y+.22)],z,z+.093,"mustard-flat",stone,1.24)
        for j,x in enumerate([.44,1.34]):box(b+"-pintle-"+str(j),b,x,x+.02,y+.180,y+.2,z+.093,z+.116,"teal-flat","wrought-iron",1.25)
    for b,x,y,z,length in [("sill",.35,.245,-.55,.50),("lintel",.65,.311,-.17,.60),("jamb-right",.26,.603,-.17,.37)]:
        if patch:f.slab(b+"-old-mortar",b,[(x,y+.01),(x+length*.27,y),(x+length,y+.02),(x+length*.91,y+.058),(x+length*.34,y+.051),(x+.012,y+.067)],z,z+.009,"mustard-flat","lime-mortar",1.26)
    for j,x in enumerate([.55,1.15]):box("tine-"+str(j),"fork",x,x+.1,0,.05,-.085,.765,"teal-flat",steel,1.31)
    box("carriage","fork",.55,1.25,0,.15,.765,.885,"teal-flat",steel,1.32)
    box("mast","fork",.84,.96,.15,.98,.765,.885,"teal-flat",steel,1.33)
    box("arm","fork",.84,.96,.98,1.1,.3366,.885,"burnt-orange-flat",steel,1.34)
    for j,(z,w,y,v) in enumerate([(.347,.447,1.10,1.117),(.347,.363,1.117,1.182),(.431,.447,1.117,1.182),(.347,.447,1.182,1.20)]):box("hoist-eye-"+str(j),"fork",.89,.91,y,v,z,w,"mustard-flat",steel,1.35)
    ch=decisions(("Four salvaged sandstone window members travel on two padded rows.","Vier geborgene Sandsteinwerkstücke liegen in zwei abgepolsterten Reihen."),("The sill, corniced lintel and rebated jambs assemble around the window opening.","Fensterbank, profilierter Sturz und gefälzte Gewände fügen sich um die Fensteröffnung."),(f"Chipped stone arris drawn with a {int(chip*1000)} mm break.",f"Abgeplatzte Steinkante mit {int(chip*1000)} mm Ausbruch."),("Stone grit is omitted.","Einzelne Sandkörner entfallen."))
    f.write(ch,ch,{"en":"Reclaimed sandstone window surround.","de":"Geborgenes Sandsteinfenstergewände."} if s==50 else None)
if __name__=="__main__":
    surround(50,.012,True,True,[(0,.145),(.27,.415),(.54,.685),(.827,.973),(1.115,1.260),(1.385,1.53),(1.655,1.8)])
    surround(100,.017,True,True,[(0,.15),(.28,.42),(.55,.69),(.83,.97),(1.11,1.25),(1.38,1.52),(1.65,1.8)])
    surround(200,.024,False,True,[(0,.18),(.39,.55),(.8,1.0),(1.25,1.41),(1.62,1.8)])
    surround(500,.033,False,False,[(0,.22),(.53,.73),(1.07,1.27),(1.58,1.8)])
