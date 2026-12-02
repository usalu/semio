"""♟️ Weathered granite chess table and facing stools on a common slab."""
from ra33_joinery import pages,pool,board
INK={"cement":("concrete-weathered","ultramarine-pale",.68),"stone":("granite-grey","ultramarine-pale",.87),"shadow":("granite-dark","sepia",.77),"pale":("granite-light","paper",.95),"moss":("granite-grey","sap-green-pale",.65)}
def paint(p,n,stains,base):
    board(p,"paving","footing","cement",1,-1,1,-.16,.038,-.45,.45)
    p.cloud("pedestal","column","stone",2,(0,.04,0,.160,.160,7),(0,.12,0,.138,.138,6),(0,.62,0,.140,.140,6),(0,.663,0,.19,.19,7))
    for label,x in [("white",-.680),("black",.680)]:
        b="stool-"+label
        p.cloud(label+"-plinth",b,"stone",2.4,(x,.04,0,.143,.143,7),(x,.069,0,.132,.132,7),(x,.356,0,.131,.131,7))
        p.cloud(label+"-cap",b,"pale" if x<0 else "shadow",3,(x,.355,0,.134,.134,6),(x,.395,0,.18,.18,7),(x,.45,0,.167,.167,7))
    board(p,"stone-top","top","stone",4,-.35,.35,.660,.72,-.35,.35)
    board(p,"inlaid-board","top","pale",4.4,-.201,.201,.720,.74,-.201,.201)
    for row in range(n):
        for col in range(row%2,n,2):
            x=-.20+row*.40/n;z=-.20+col*.40/n
            board(p,f"inlay-{row}-{col}","top","shadow",4.8,x,x+.40/n,.738,.742,z,z+.40/n)
    if base:board(p,"top-edge-pool","top","shadow",4.2,-.33,.342,.664,.688,-.351,-.345)
    for j,(x,z) in enumerate(stains):p.dab("weathering-"+str(j),"top","moss",4.6,(x,.721,z),(.028,.004,.014))
    pool(p,{"top-edge-pool",*["weathering-"+str(i) for i in range(len(stains))]})
pages("used-chess-table","footing",INK,[["A stone chess table with two facing seats.","Ein steinerner Schachtisch mit zwei gegenüberliegenden Sitzen."],["A pale inlay sits on the square blue-grey slab.","Eine helle Einlage liegt auf der quadratischen blaugrauen Platte."]],[0,0,0.91,0.4,0],[
    (lambda p:paint(p,8,[(-.25,.25),(.26,-.18)],True),0.025,["Eight ranks and a green weathering touch.","Acht Reihen und ein grüner Verwitterungsfleck."],["Mineral flecks disappear.","Mineralkörner entfallen."]),
    (lambda p:paint(p,8,[(-.25,.25)],False),0.048,["A complete board on a grained wash.","Ein ganzes Schachbrett auf lasiertem Stein."],["Edge tooling disappears.","Werkspuren an den Kanten entfallen."]),
    (lambda p:paint(p,4,[],False),0.09,["Four large ranks suggest the inlaid grid.","Vier große Reihen deuten das eingelegte Raster an."],["Weathering separates into the first wash.","Verwitterung geht in der ersten Lasur auf."]),
    (lambda p:paint(p,2,[],False),0.165,["Two dark blocks identify the chessboard.","Zwei dunkle Felder bezeichnen das Schachbrett."],["Separate squares merge.","Einzelfelder gehen ineinander über."]),
])
