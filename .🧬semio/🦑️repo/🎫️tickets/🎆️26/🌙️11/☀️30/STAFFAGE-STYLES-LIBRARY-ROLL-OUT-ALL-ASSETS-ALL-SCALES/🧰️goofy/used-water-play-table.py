"""🎨 Two red sluices divide a blue channel fed by a hand-cranked screw."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🪑️objects/used-water-play-table",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for b,x,z in [("rl",-.66,.17),("rr",-.66,-.17),("fl",.66,.17),("fr",.66,-.17)]:
        box("foot-"+b,"post-"+b,"shade","concrete-weathered",x,-.32,z,.106,.28,.099)
        bar("leg-"+b,"post-"+b,"shade","robinia-weathered",(x,-.12,z),(x,.59,z),.055)
    box("bed","frame","cream","stainless-scaled",-.012,.512,0,.774,.025,.225)
    for j,z in enumerate([-.238,.238]):box("board-"+str(j),"frame","shade","douglas-greyed",0,.602,z,.774,.081,.021)
    for j,x in enumerate([-.52,0,.52],1):box("pool-"+str(j),"pool-"+str(4-j),"sky","water",x,.558,0,.243,.012,.215)
    for j,x in enumerate([.26,-.26],1):
        box("sluice-"+str(j),"gate-"+str(j),"cherry","polycarbonate-clouded",x,.651,0,.015,.096,.219)
        bar("lift-"+str(j),"gate-"+str(j),"ink","pe-grip",(x,.749,-.071),(x,.749,.071),.016)
    box("runout","frame","sunflower","douglas-fresh",-.969,.497,0,.214,.027,.093)
    box("basin","basin","shade","douglas-greyed",1.477,.123,0,.27,.12,.32)
    box("basin-water","basin-water","sky","water",1.487,.243,0,.241,.006,.291)
    bar("auger-support","screw-mount","shade","douglas-greyed",(.723,.618,0),(.919,.842,0),.044,.061)
    box("spillway","screw-mount","cream","stainless-scaled",.822,.801,0,.099,.022,.071)
    bar("auger","screw","cream","polycarbonate-clouded",(.925,.841,0),(1.485,.235,0),.088)
    for j in range(pick(9,7,5,3)):
        f=(j+.5)/pick(9,7,5,3)
        bead("flight-"+str(j),"screw","sky","stainless-scaled",(.925+.560*f,.841-.606*f,0),(.091,.035,.092))
    bar("crank","screw","cherry","stainless-scaled",(.92,.836,0),(.954,1.065,0),.022)
    bar("grip","grip","ink","pe-grip",(.954,1.065,-.010),(.954,1.066,.118),.034)
    k.publish("Two red sluices divide a blue channel fed by a hand-cranked screw.","Zwei rote Schieber teilen eine blaue Rinne mit handgekurbelter Förderschnecke.",[["Nine screw flights.","Neun Schneckengänge."],["Seven flights.","Sieben Gänge."],["Five flights.","Fünf Gänge."],["Three broad flights.","Drei breite Gänge."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
