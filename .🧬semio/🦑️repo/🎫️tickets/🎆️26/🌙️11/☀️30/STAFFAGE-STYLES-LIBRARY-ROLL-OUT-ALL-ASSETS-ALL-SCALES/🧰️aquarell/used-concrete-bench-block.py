"""🪨 Silvered robinia battens on a blue-grey block with a pooled moss stain."""
from ra33_joinery import pages,pool,board
INK={"cement":("concrete-weathered","ultramarine-pale",.70),"seat":("robinia-greyed","yellow-ochre-pale",.82),"edge":("robinia-greyed","burnt-sienna",.69),"moss":("algae-biofilm","sap-green-pale",.81),"steel":("steel-galvanised","sepia",.73)}
def paint(p,lanes,sockets,stain):
    p.cloud("concrete","block","cement",2,(1,0,0,.987,.238,20),(1,.014,0,1,.25,20),(1,.384,0,1,.25,20),(1,.406,0,.982,.239,20))
    for j,(z,r) in enumerate(lanes):
        board(p,"silvered-seat"+str(j),"battens","edge" if j==0 else "seat",3,.20,1.8,.406,.450,z-r,z+r)
    p.dab("damp-growth","block","moss",3.3,(1.13,.098,-.248),(stain,.076,.005))
    for j,x in enumerate(sockets):p.dab("socket"+str(j),"block","steel",3.5,(x,.405,0),(.022,.003,.021))
    pool(p,{"damp-growth"})
pages("used-concrete-bench-block","ground",INK,[["Silvered robinia rails on a weathered monolithic bench.","Vergraute Robinienleisten auf einem verwitterten Bankblock."],["The raised wood strip leaves concrete visible at both ends.","Der erhöhte Holzstreifen lässt beide Betonenden frei."]],[1,0,0.91,0.2,0],[
    (lambda p:paint(p,[(-.182,.041),(-.091,.041),(0,.041),(.091,.041),(.182,.041)],[.095,1.91],.78),0.025,["Five strips with two lifting sockets.","Fünf Leisten mit zwei Hubösen."],["Concrete pores dissolve.","Betonporen entfallen."]),
    (lambda p:paint(p,[(-.156,.067),(0,.065),(.156,.067)],[.10],.72),0.048,["Three silvered strips remain.","Drei vergraute Leisten bleiben."],["One lifting socket disappears.","Eine Huböse entfällt."]),
    (lambda p:paint(p,[(-.11,.104),(.11,.104)],[],.65),0.09,["Two broad timber washes.","Zwei breite Holzlasuren."],["The sockets disappear.","Die Ösen entfallen."]),
    (lambda p:paint(p,[(0,.216)],[],.54),0.165,["One timber wash above a green pool.","Eine Holzlasur über grünem Fleck."],["Batten gaps merge.","Leistenfugen gehen zusammen."]),
])
