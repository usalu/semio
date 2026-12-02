"""🛋️ Faded rose corner sofa with loose cushions, a detached chaise and bagged feet."""
from ra33_joinery import pages,pool,board
INK={"cloth":("fabric-worn","burnt-sienna-pale",.85),"light":("fabric-faded","yellow-ochre-pale",.83),"pool":("fabric-worn","burnt-sienna",.78),"felt":("moving-blanket","ultramarine-pale",.67),"tote":("pp-woven","ultramarine",.74),"foot":("beech-lacquered","burnt-sienna",.69)}
def paint(p,tufts,hem,feet):
    board(p,"main-sheet","blanket-main","felt",1,-.125,1.675,0,.008,-1.50,.50)
    board(p,"chaise-sheet","blanket-chaise","felt",1,1.825,2.725,0,.016,-1.475,.525)
    for b,x0,x1,z0,z1,a0,a1 in [("main",.18,1.65,-.475,.475,0,.18),("chaise",1.80,2.57,-1.425,.475,2.57,2.75)]:
        board(p,b+"-plinth",b,"cloth",2,x0,x1,.015,.211,z0,z1)
        board(p,b+"-back-frame",b,"pool",2.4,x0,x1,.197,.628,.306,.474)
        board(p,b+"-arm",b,"cloth",3,a0,a1,.020,.536,z0,z1)
    for b,x,r,z,w in [("seat-1",.548,.365,-.191,.282),("seat-2",1.283,.365,-.191,.282),("chaise-seat",2.185,.385,-.666,.759)]:
        p.cloud(b+"-cushion",b,"light",4,(x,.21,z,r*.95,w*.95,6),(x,.249,z,r,w,7),(x,.323,z,r,w,7),(x,.354,z,r*.93,w*.96,6))
        if hem:p.branch(b+"-binding",b,"pool",4.4,(x-r+.041,.309,z-w,.004),(x,.305,z-w,.005),(x+r-.041,.307,z-w,.004))
    for b,x,r in [("back-1",.548,.365),("back-2",1.283,.365),("chaise-back",2.185,.385)]:
        p.cloud(b+"-pillow",b,"cloth",4,(x,.219,.19,r*.92,.082,5),(x,.36,.19,r,.119,6),(x,.643,.249,r,.103,6),(x,.764,.279,r*.91,.070,5))
        for j,u in enumerate(tufts):p.dab(b+"-tuft"+str(j),b,"pool",4.5,(x+u,.50,.088),(.028,.018,.009))
    board(p,"bag","tote","tote",3,.671,.929,.01,.154,-1.071,-1.061)
    for j in range(8):
        x=[.709,.770,.830,.891][j%4];z=-.97 if j<4 else -1.03
        p.dab("loose-foot"+str(j),"foot-"+str(j+1),"foot",2.8,(x,.06,z),(feet,.049,feet))
    pool(p,{b+"-tuft"+str(j) for b in ["back-1","back-2","chaise-back"] for j in range(len(tufts))})
pages("used-corner-sofa","ground",INK,[["Rose-upholstered sofa and separate long chaise.","Rosafarbenes Sofa und separate lange Récamiere."],["Three loose seat pads sit in front of three softly tilted backs.","Drei lose Sitzpolster liegen vor drei weich geneigten Lehnen."]],[1.3,-0.4,1.28,0.85,0],[
    (lambda p:paint(p,[-.13,.14],True,.025),0.025,["Paired tufts and wet cushion bindings.","Gepaarte Heftungen und feuchte Polsterkanten."],["Fabric fibres disappear.","Stofffasern entfallen."]),
    (lambda p:paint(p,[.11],True,.028),0.048,["One tuft on each cushion.","Eine Heftung je Polster."],["The seam stitches dissolve.","Nahtstiche entfallen."]),
    (lambda p:paint(p,[],True,.029),0.09,["Bindings define the seat fronts.","Einfassungen zeichnen die Sitzfronten."],["Tufts disappear.","Heftungen entfallen."]),
    (lambda p:paint(p,[],False,.031),0.165,["Three pale seats and rose back cushions.","Drei helle Sitze und rosa Rückenkissen."],["Bindings merge with the seat edges.","Einfassungen gehen in den Kanten auf."]),
])
