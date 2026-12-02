"""🏖️ Striped blue canvas draped between two intersecting beech frames."""
from ra33_joinery import pages,pool
INK={"wood":("beech-timber","yellow-ochre-pale",.85),"grain":("beech-timber","burnt-sienna",.76),"linen":("cotton-canvas","paper",.94),"stripe":("cotton-canvas","ultramarine-pale",.88),"hem":("cotton-canvas","ultramarine",.80),"pin":("steel-hardware","sepia",.73)}
def lounger(p,r,lanes,hem,pins):
    for side,j in [("near",-1),("far",1)]:
        p.branch(side+"-seat","seat","wood",2,(.003,.015,j*.224,r),(.515,.236,j*.224,r),(.945,.419,j*.224,r))
        p.branch(side+"-back","back","grain" if j<0 else "wood",3,(-.045,.922,j*.253,r),(.521,.231,j*.253,r),(.704,.012,j*.253,r))
        p.branch(side+"-prop","strut","wood",4,(.169,.092,j*.276,r*.82),(.209,.375,j*.276,r*.89),(.234,.589,j*.276,r*.82))
        if pins:p.dab(side+"-pin","strut","pin",5,(.233,.583,j*.292),(.012,.012,.007))
    for name,b,x,y,w in [("top","back",-.029,.907,.26),("front","seat",.928,.416,.239),("heel","back",.674,.045,.258)]:
        p.branch(name+"-crossbar",b,"wood",2,(x,y,-w,.016),(x,y,0,.017),(x,y,w,.016))
    for b,L in [("canvas-a",.481),("canvas-a2",.290),("canvas-b",.267),("canvas-b2",.227)]:
        p.soft(b+"-linen",b,[(0,0,0,.007,.213,14),(L*.54,-.003,0,.008,.214,14),(L,0,0,.007,.211,14)],"paper","cotton-canvas",.96,4.2,cap=(.0005,.0005),flow=0)
        for k,(w,h) in enumerate(lanes):
            p.soft(b+"-blue-"+str(k),b,[(0,.008,w,.002,h,15),(L*.51,.005,w,.002,h*1.04,15),(L,.009,w,.002,h,15)],"ultramarine-pale","cotton-canvas",.88,4.4,line=False,cap=(.0005,.0005),flow=0)
    if hem:p.branch("hem-pool","seat","hem",5,(.897,.419,-.211,.008),(.902,.418,0,.010),(.897,.420,.211,.008))
    pool(p,{"hem-pool"})
def fine(p):lounger(p,.016,[(-.154,.025),(-.052,.024),(.052,.024),(.155,.025)],True,True)
def study(p):lounger(p,.018,[(-.122,.046),(.117,.047)],True,True)
def small(p):lounger(p,.021,[(-.116,.054),(.114,.052)],False,False)
def distant(p):lounger(p,.025,[(-.074,.095)],False,False)
pages("folding-deck-chair","ground",INK,[("Blue striped cotton hung between beech rails.","Blau gestreifte Baumwolle zwischen Buchenholmen."),("Two crossing frames and a narrow third prop hold a deeply slung seat.","Zwei gekreuzte Rahmen und eine schmale Stütze tragen den tiefen Sitz.")],[.46,0,.45,.24,0],[(fine,.025,("Four blue bands follow each canvas fold.","Vier blaue Bahnen folgen jeder Tuchfalte."),("The weave is bare paper.","Das Gewebe bleibt Papier.")),(study,.048,("Two broad bands flank a white centre.","Zwei breite Bahnen fassen eine weiße Mitte."),("Individual seams disappear.","Einzelnähte entfallen.")),(small,.09,("Two bands follow the folding frames.","Zwei Bahnen folgen dem Klappgestell."),("Hardware vanishes into the rails.","Beschläge gehen in den Holmen auf.")),(distant,.165,("A single blue pool marks the sling.","Eine blaue Lasur zeichnet das Tuch."),("The separate hem disappears.","Der einzelne Saum entfällt."))])
