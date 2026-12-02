"""🎨 A honey lattice crane dangles a cherry lunch pail."""
import sys
from objects_board import Board, cos, sin, pi


def build(scale):
    k = Board("🏗️machinery/tower-crane", scale)
    box, bead, bar, pick = k.box, k.bead, k.bar, k.pick
    box("giant-shoe","base","shade","concrete",0,.75,0,3.55,.75,3.55)
    for s in (-1,1):
        bar("mast-leg"+str(s),"mast","sunflower","steel-s355",(s*.83,1.4,0),(s*.83,40,0),pick(.24,.28,.33,.41))
    n=pick(10,8,6,4)
    for j in range(n):
        side=1 if j%2 else -1
        bar("tower-zigzag"+str(j),"mast","sunflower","steel-s355",(side*.83,1.5+38*j/n,0),(-side*.83,1.5+38*(j+1)/n,0),pick(.19,.24,.31,.39))
    box("candy-cab","slewing","sky","glass",.93,42.01,-.89,1.97,1.67,1.29)
    bar("hat","slewing","sunflower","steel-s355",(0,43.64,0),(0,51.92,0),pick(.38,.41,.47,.54))
    bar("long-stay","slewing","ink","wire-rope",(0,51.91,0),(39.8,44.38,0),pick(.15,.17,.22,.29))
    bar("back-stay","slewing","ink","wire-rope",(-15.8,44.85,0),(0,51.91,0),pick(.15,.17,.22,.29))
    bar("lower-jib","jib","sunflower","steel-s355",(.58,43.66,0),(54.91,43.66,0),.44)
    bar("upper-jib","jib","cherry","steel-s355",(.70,45.02,0),(54.91,45.02,0),.30)
    n=pick(12,10,7,5)
    for j in range(n):
        bar("jib-zag"+str(j),"jib","sunflower","steel-s355",(.6+54*j/n,43.79 if j%2==0 else 44.92,0),(.6+54*(j+1)/n,44.92 if j%2==0 else 43.79,0),pick(.20,.24,.30,.40))
    bar("tail","counter-jib","sunflower","steel-s355",(-15.94,44.51,0),(-.65,44.51,0),.61)
    box("ballast","counterweight","shade","concrete",-14.91,42.6,0,.95,1.14,1.27)
    bead("winder","winch","grass","machinery",(-5,46.13,0),(2.03,1.02,.83))
    bead("trolley","trolley","cherry","machinery",(3,43.5,0),(.82,.56,.78))
    for j in range(1,9):
        b="rope-"+str(j)
        top=43.05-5*(j-1)
        bar("string-"+str(j),b,"ink","wire-rope",(3,top,0),(3,top-5,0),pick(.04,.05,.06,.085))
    bead("hook","hoist-block","shade","machinery",(3,36.78,0),(.34,.66,.23))
    bead("lunch-pail","skip","cherry","skip-steel",(3,35.42,0),(.78,.77,.81))
    k.publish("A honey lattice crane dangles a cherry lunch pail", "Ein honiggelber Gitterkran trägt einen kirschroten Henkeleimer", [["Ten mast crosses and twelve jib windows","Zehn Mastkreuze und zwölf Auslegerfenster"],["Eight mast braces and ten jib windows","Acht Maststreben und zehn Auslegerfenster"],["Six mast braces and seven jib windows","Sechs Maststreben und sieben Auslegerfenster"],["Four thick mast braces and five jib windows","Vier dicke Maststreben und fünf Auslegerfenster"]])


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
