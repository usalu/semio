"""🪜 Graduated pine ladder shelves with worn indexing pins and folded felt."""
from ra33_joinery import pages,pool,board
INK={"wood":("pine-aged","burnt-sienna-pale",.85),"shelf":("pine-board","yellow-ochre-pale",.84),"dark":("pine-aged","burnt-sienna",.76),"metal":("steel-zinc","ultramarine",.70),"felt":("felt-blanket","ultramarine-pale",.68)}
def paint(p,r,pins,chip):
    board(p,"folded-pad","blanket","felt",1,.550,1.05,0,.020,-.45,.45)
    for side,z in [("near",-.286),("far",.286)]:
        p.branch(side+"-raked-post","ladder","wood",2.5,(.327,.008,z,r),(.217,.760,z,r),( .061,1.776,z,r))
        board(p,side+"-rear-post","rear","dark",2,.001,.035,0,1.800,z-r*.72,z+r*.72)
        p.dab(side+"-pin","ladder","metal",3,(.060,1.756,z),(.014,.014,.019))
    for j,(y,x) in enumerate([(.242,.303),(.602,.247),(.902,.201),(1.202,.154),(1.502,.108)],1):
        b="shelf-"+str(j)
        board(p,b+"-board",b,"shelf",3,.005,x,y,y+.020,-.267,.267)
        if j in pins:p.dab(b+"-peg",b,"metal",3.3,(x-.021,y+.011,-.270),(.009,.009,.009))
    if chip:board(p,"worn-shelf-edge","shelf-2","dark",3.4,.022,.20,.602,.613,-.269,-.262)
    board(p,"wall-plate","wall-anchor","metal",2,0,.054,1.682,1.722,-.018,.018)
    pool(p,{"worn-shelf-edge"})
pages("used-folding-bookcase-ladder","ground",INK,[["Graduated pine ladder bookcase beside folded felt.","Kiefernregalleiter mit gestaffelten Böden neben gefaltetem Filz."],["Five shelves taper toward the hinged crown.","Fünf Böden verjüngen sich zur gelenkigen Spitze."]],[0.52,0,0.49,0.39,0],[
    (lambda p:paint(p,.021,[1,2,3,4,5],True),0.025,["One pin per shelf and a worn lower edge.","Ein Stift je Boden und eine abgenutzte Kante."],["Tool scratches disappear.","Werkzeugspuren entfallen."]),
    (lambda p:paint(p,.024,[1,3,5],True),0.048,["Three shelf pins remain.","Drei Bodenstifte bleiben."],["The other fittings merge.","Weitere Beschläge gehen auf."]),
    (lambda p:paint(p,.029,[3],False),0.09,["The middle pin remains as a spot.","Der mittlere Stift bleibt als Fleck."],["The chipped edge merges.","Die Schadkante geht auf."]),
    (lambda p:paint(p,.037,[],False),0.165,["Five pale bars between two rich uprights.","Fünf helle Striche zwischen kräftigen Holmen."],["Shelf pins disappear.","Bodenstifte entfallen."]),
])
