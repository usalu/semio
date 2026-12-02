"""🎨 A green-roofed timber tower carries a long blue slide."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🪑️objects/used-slide-tower",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for s,x,z in [("fl",.60,.60),("fr",.60,-.60),("bl",-.60,.60),("br",-.60,-.60)]:
        b="post-"+s
        box("anchor-"+s,b,"shade","concrete",x,-.4,z,.15,.4,.15)
        box("post-"+s,b,"sunflower" if s=="bl" else "shade","larch-fresh" if s=="bl" else "larch-weathered",x,1.455,z,.060,1.425,.060)
    box("deck","platform","sunflower","larch-weathered",0,1.42,0,.637,.079,.631)
    for side,z in [("left",.63),("right",-.63)]:
        b="barrier-"+side
        for j in range(pick(8,6,5,4)):
            x=-.49+j*.98/(pick(8,6,5,4)-1)
            box(side+str(j),b,"cherry","larch-weathered",x,1.861,z,.42/pick(8,6,5,4),.358,.029)
        bar(side+"-rail",b,"shade","larch-weathered",(-.57,2.25,z),(.57,2.25,z),.043)
    for j,z in enumerate([-.280,.28]):
        bar("ladder-rail-"+str(j),"ladder","shade","robinia",(-1.30,.041,z),(-.632,1.52,z),.042)
    for j in range(pick(7,6,5,4)):
        f=(j+.46)/pick(7,6,5,4)
        bar("rung-"+str(j),"ladder","sunflower","robinia",(-1.30+.668*f,.041+1.479*f,-.28),(-1.30+.668*f,.041+1.479*f,.28),.035)
    rot=k.rotation("slide",(0,0,1),(0,1,0))
    pts=[(.62,1.50),(.88,1.48),(1.36,1.34),(2.14,.91),(3.10,.44),(3.79,.306),(4.54,.304)]
    sec=[{"at":k.point("slide",(x,y,0)),"rx":.285,"ry":.024,"exponent":7,"rotation":rot} for x,y in pts]
    k._both("chute","slide","sky","stainless-scratched","body",sec,(2.43,.85,0),None)
    for j,z in enumerate([-.286,.286]):
        for i,((x,y),(xx,yy)) in enumerate(zip(pts,pts[1:])):bar("lip-"+str(j)+str(i),"slide","cream","stainless-scratched",(x,y+.055,z),(xx,yy+.055,z),.037)
    bar("slide-stay","slide-leg","ink","steel-galvanised-weathered",(3.43,-.65,0),(3.43,.36,0),.055)
    rot=k.rotation("roof",(0,0,1),(0,1,0))
    for j,x in enumerate([-.8,.80]):
        sec=[{"at":k.point("roof",pt),"rx":.8,"ry":.043,"exponent":8,"rotation":rot} for pt in [(0,3.58,0),(x,2.635,0)]]
        k._both("gable-"+str(j),"roof","grass" if j else "shade","larch-weathered","body",sec,(x/2,3.1,0),None)
    k.publish("A green-roofed timber tower carries a long blue slide.","Ein Holzturm mit grünem Dach trägt eine lange blaue Rutsche.",[["Seven rungs and eight pickets per side.","Sieben Sprossen und acht Latten je Seite."],["Six rungs and six pickets.","Je sechs Sprossen und Latten."],["Five rungs and five pickets.","Je fünf Sprossen und Latten."],["Four rungs and four broad pickets.","Vier Sprossen und vier breite Latten."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
