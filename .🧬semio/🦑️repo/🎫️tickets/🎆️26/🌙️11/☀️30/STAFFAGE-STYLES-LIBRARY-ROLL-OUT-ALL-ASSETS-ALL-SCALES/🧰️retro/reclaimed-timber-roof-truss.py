"""🏠 Upright salvaged Fink truss with seven bolted steel nodes, chain bridle and timber stillages."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-68-study"
def truss(s,bolts,stub,plate):
    f=Fig("reclaimed-timber-roof-truss","🧱️components/reclaimed-timber-roof-truss",s,pen={50:.0040,100:.0035,200:.0027,500:.002}[s])
    def box(tag,b,x,u,y,v,z,w,c,m,l):
        f.slab(tag,b,[(x,y),(u,y),(u,v),(x,v)],z,w,c,m,l)
    old="softwood-weathered";new="softwood-sawn"
    for b,x in [("trestle-l",2.0),("trestle-r",7.4)]:
        box(b+"-sleeper",b,x-.06,x+.06,0,.12,-.75,.75,"burnt-orange-flat",new,1.02)
        for k,sign in enumerate([-1,1]):
            z,w=sorted([.075*sign,.175*sign])
            box(b+"-upright-"+str(k),b,x-.05,x+.05,.12,1.16,z,w,"mustard-flat",new,1.18)
            f.path(b+"-brace-"+str(k),b,[(x,.14,.71*sign,.032),(x,.83,.183*sign,.032)],"burnt-orange-flat",new,1.19,n=12)
    box("tie","truss",0,9.4,.12,.30,-.04,.04,"mustard-flat",old,1.08)
    for b,profile in [("top-chord-l",[(.25,.30),(.62,.30),(4.70,2.31),(4.70,2.51)]),("top-chord-r",[(4.70,2.31),(8.78,.30),(9.15,.30),(4.70,2.51)]),("web-bf",[(3.07,.30),(3.20,.30),(2.56,1.259),(2.447,1.211)]),("web-fc",[(3.2,.30),(3.34,.30),(4.70,2.31),(4.56,2.25)]),("web-gc",[(6.06,.30),(6.20,.30),(4.84,2.25),(4.70,2.31)]),("web-gd",[(6.20,.30),(6.33,.30),(6.953,1.211),(6.84,1.259)])]:
        f.slab(b,b,profile,-.04,.04,"mustard-flat" if b.startswith("top") else "burnt-orange-flat",old,1.09)
    nodes=[("a","truss",.34,.25,[(-.31,-.12),(.36,-.12),(.36,.14),(.11,.29),(-.31,.09)]),("b","top-chord-l",2.46,1.30,[(-.315,-.06),(-.23,-.19),(.03,-.31),(.28,.02),(.29,.20)]),("c","truss",4.70,2.25,[(-.36,.06),(0,.25),(.36,.06),(.19,-.17),(-.17,-.20)]),("d","top-chord-r",6.94,1.30,[(-.29,.20),(-.28,.02),(-.03,-.31),(.23,-.19),(.315,-.06)]),("e","truss",9.06,.25,[(-.36,-.12),(.31,-.12),(.31,.09),(-.11,.29),(-.36,.14)]),("f","truss",3.20,.26,[(-.30,-.13),(.30,-.13),(.30,.08),(.12,.30),(-.11,.30),(-.30,.08)]),("g","truss",6.20,.26,[(-.30,-.13),(.30,-.13),(.30,.08),(.12,.30),(-.11,.30),(-.30,.08)])]
    for tag,b,x,y,points in nodes:
        for j,(z,w) in enumerate([(-.046,-.04),(.04,.046)]):
            f.slab("gusset-"+tag+str(j),b,[(x+dx*plate,y+dy*plate) for dx,dy in points],z,w,"teal-flat","steel-primed",1.14)
            for k,dx in enumerate(bolts):box("bolt-"+tag+str(j)+str(k),b,x+dx-.012,x+dx+.012,y-.015,y+.015,z-.004,w+.004,"mustard-flat","steel-primed",1.15)
    for side,x,dx in [("l",2.72,1),("r",6.68,-1)]:
        b="eye-"+side
        f.slab("choke-"+side,"top-chord-"+side,[(x-.044,1.535),(x+.012,1.569),(x+.098,1.397),(x+.036,1.371)],-.049,.049,"burnt-orange-flat","polyester-sling",1.17)
        f.path("eye-"+side,b,[(x,1.545,0,.014),(x-.035*dx,1.568,0,.014)],"mustard-flat","chain-steel",1.18)
        f.path("chain-"+side,"chain-"+side,[(x-.036*dx,1.56,0,.010),(4.7,2.543,0,.010)],"burnt-orange-flat","chain-steel",1.19)
        if stub:box("sawn-brace-"+side,"top-chord-"+side,x+.12,x+.21,1.365,1.398,-.078,.04,"burnt-orange-flat",new,1.12)
    f.slab("master-link","master-link",[(4.699,2.529),(4.776,2.490),(4.818,2.514),(4.78,2.564)],-.034,.034,"mustard-flat","chain-steel",1.20)
    ch=decisions(("A nine-metre Fink truss stands between timber stillages with a two-leg chain bridle.","Ein neun Meter langer Finkbinder steht in Holzböcken unter zweisträngigem Kettengehänge."),("Four webs meet seven bolted panel points, with the original bottom chord projecting beyond the heels.","Vier Diagonalen treffen auf sieben verbolzte Knoten, der Untergurt steht über die Traufpunkte hinaus."),(f"{len(bolts)} bolt marks per gusset face.",f"{len(bolts)} Schraubenmarken je Knotenblechseite."),("Batten nail holes are omitted.","Lattennagellöcher entfallen."))
    f.write(ch,ch,{"en":"Reclaimed timber Fink roof truss.","de":"Wiedergewonnener Fink-Dachbinder aus Holz."} if s==50 else None)
if __name__=="__main__":
    truss(50,[-.11,.005,.12],True,1)
    truss(100,[-.1,.10],True,1.01)
    truss(200,[0],False,1.02)
    truss(500,[],False,1.035)
