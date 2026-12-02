"""🍼 Infant's beech chair with adjustable footboard, curved safety bow and foam mat."""
from ra33_joinery import pages,pool,board
INK={"wood":("beech-lacquered","burnt-sienna-pale",.87),"shadow":("beech-lacquered","burnt-sienna",.76),"ply":("beech-plywood","yellow-ochre-pale",.87),"bow":("polypropylene","ultramarine-pale",.83),"mat":("eva-foam","ultramarine-pale",.72),"pin":("zinc-steel","sepia",.73)}
def paint(p,r,holes,back):
    board(p,"foam-tile","mat","mat",1,-.307,.300,0,.012,-.297,.309)
    for side,z in [("r",-.216),("l",.216)]:
        board(p,side+"-rocker","runner-"+side,"wood",2,-.270,.220,.018,.069,z-r*.60,z+r*.60)
        p.branch(side+"-diagonal","upright-"+side,"shadow" if z<0 else "wood",2.4,(.091,.055,z,r),(-.052,.424,z,r),(-.189,.787,z,r))
        for j,y in enumerate(holes):p.dab(side+"-hole"+str(j),"upright-"+side,"pin",3,(.091-(y-.055)*.386,y,z+(-.020 if z<0 else .020)),(.007,.007,.003))
    for j,(x,y) in enumerate(back):board(p,"back-slat"+str(j),"backrest","ply",3,x-.014,x+.014,y-.035,y+.035,-.21,.21)
    for b,x0,x1,y in [("seat",-.069,.132,.464),("footplate",-.016,.209,.244)]:board(p,b+"-panel",b,"ply",3,x0,x1,y,y+.020,-.210,.210)
    p.branch("stretcher","stretcher","wood",2.4,(.067,.111,-.214,.014),(.067,.111,.214,.014))
    p.branch("curved-bow","bow","bow",3.4,(-.10,.492,-.194,.012),(.119,.500,-.194,.015),(.143,.507,-.143,.016),(.148,.507,.142,.016),(.121,.500,.194,.015),(-.10,.492,.194,.012))
pages("used-high-chair","ground",INK,[["Adjustable beech high chair on a pale foam mat.","Verstellbarer Hochstuhl aus Buche auf heller Schaummatte."],["Two raked side posts carry a stepped seat and footplate.","Zwei schräge Holme tragen gestuften Sitz und Fußbrett."]],[0,0,0.27,0.25,0],[
    (lambda p:paint(p,.024,[.22,.29,.36,.43,.50], [(-.146,.606),(-.187,.739)]),0.025,["Five pin positions and separate back slats.","Fünf Stiftpositionen und einzelne Rückenleisten."],["Screw threads disappear.","Schraubengewinde entfallen."]),
    (lambda p:paint(p,.026,[.28,.43],[(-.146,.606),(-.187,.739)]),0.048,["Two pin marks remain.","Zwei Stiftmarken bleiben."],["The other holes dissolve.","Weitere Bohrungen entfallen."]),
    (lambda p:paint(p,.032,[],[(-.154,.622),(-.190,.733)]),0.09,["Broad beech rails support a blue bow.","Breite Buchenholme tragen einen blauen Bügel."],["Pin marks disappear.","Stiftmarken entfallen."]),
    (lambda p:paint(p,.037,[],[(-.173,.694)]),0.165,["A single back wash spans the posts.","Eine Rückenlasur verbindet die Holme."],["The gap between back slats closes.","Die Lücke zwischen Rückenleisten schließt sich."]),
])
