"""🎨 A cream fridge-freezer with a blue replacement handle stands beside a two-wheeled hand truck."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/used-fridge-freezer",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("carton","cardboard","shade","corrugated-board",.31,.005,0,.35,.005,.33)
    for tag,z in [("near",-.286),("far",.286)]:box("wall-"+tag,"cabinet","cream","cabinet-wall",.287,.952,z,.290,.894,.013)
    box("back","cabinet","cream","cabinet-wall",.011,.955,0,.020,.895,.283)
    box("top","cabinet","cream","cabinet-wall",.29,1.829,0,.291,.024,.297)
    box("plinth","cabinet","shade","pp-feet",.285,.060,0,.276,.05,.27)
    box("partition","cabinet","cream","divider-foam",.286,.761,0,.276,.036,.279)
    for j in range(pick(4,3,2,1)):box("shelf-"+str(j),"cabinet","sky","glass-shelf",.29,.879+.686*(j+.5)/pick(4,3,2,1),0,.249,.009,.269)
    for tag,b,lo,hi in [("cool","fridge-door",.783,1.82),("frozen","freezer-door",.086,.735)]:
        box("door-"+tag,b,"cream","door-panel",.600,(lo+hi)/2,0,.027,(hi-lo)/2,.295)
        bar("handle-"+tag,b,"sky","aluminium-bar",(.638,lo+.09,.225),(.638,lo+.267,.225),.017)
        box("bin-"+tag,b,"sky","ps-clear",.542,lo+.148,0,.042,.062,.243)
    for j in range(pick(8,6,4,3)):bar("coil-"+str(j),"condenser","shade","condenser-tube",(-.015,.428+.98*j/(pick(8,6,4,3)-1),-.237),(-.015,.428+.98*j/(pick(8,6,4,3)-1),.237),.008)
    for tag,z in [("l",-.201),("r",.201)]:
        bar("rail-"+tag,"truck-frame","cherry","truck-tube",(-.686,.13,z),(-.754,1.25,z),.021)
        bead("wheel-"+tag,"truck-base","ink","tyre-rubber",(-.69,.13,z),(.13,.13,.039))
    bar("cross","truck-frame","shade","pvc-grip",(-.754,1.248,-.201),(-.754,1.248,.201),.023)
    box("truck-toe","truck-base","cherry","truck-plate",-.558,.054,0,.134,.015,.201)
    k.publish("A cream fridge-freezer with a blue replacement handle stands beside a two-wheeled hand truck.","Eine helle Kühl-Gefrierkombination mit blauem Ersatzgriff steht neben einer zweirädrigen Sackkarre.",[["Four shelves and eight condenser runs.","Vier Böden und acht Kondensatorzüge."],["Three shelves and six runs.","Drei Böden und sechs Züge."],["Two shelves and four runs.","Zwei Böden und vier Züge."],["One shelf and three runs.","Ein Boden und drei Züge."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
