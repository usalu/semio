"""🎨 A 1929 saloon pairs a tall fabric roof with a long louvred bonnet and a side-mounted spare."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🚜️vehicles/vintage-car-1929",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("frame","chassis","shade","cast-iron",-.018,.442,0,2.079,.091,.487)
    k.egg("saloon","chassis","cherry","paint","x",[(-1.951,.86,.206,.576),(-1.64,.901,.337,.670),(-.83,.897,.354,.686),(.35,.871,.34,.661),(.61,.843,.243,.565)],exponent=5)
    box("bonnet","chassis","cherry","paint",1.184,.943,0,.686,.227,.433)
    box("radiator","chassis","cream","nickel-plate",1.891,.925,0,.064,.272,.449)
    box("grille","chassis","shade","cast-iron",1.95,.927,0,.018,.209,.361)
    for j in range(pick(7,5,3,2)):
        z=-.294+.588*j/(pick(7,5,3,2)-1)
        bar("grille-bar-"+str(j),"chassis","cream","nickel-plate",(1.968,.738,z),(1.968,1.116,z),.012)
    box("roof","chassis","shade","fabric-roof",-.619,1.612,0,.95,.085,.646)
    for tag,z in [("n",-.624),("f",.624)]:
        for j,(lo,hi) in enumerate([(-1.531,-.637),(-.56,.277)]):
            box("side-light-"+tag+str(j),"chassis","sky","glass",(lo+hi)/2,1.383,z,(hi-lo)/2,.161,.026)
        for j,x in enumerate([-1.536,-.603,.287]):bar("post-"+tag+str(j),"chassis","cherry","paint",(x,1.186,z),(x,1.564,z),.038)
        box("running-board-"+tag,"chassis","shade","rubber",.035,.432,z*1.14,1.062,.039,.127)
        for s,x in [("rear",-1.50),("front",1.70)]:
            k.egg("fender-"+s+tag,"chassis","shade","paint","x",[(x-.48,.473,.037,.122),(x-.34,.673,.045,.128),(x-.11,.772,.049,.135),(x+.11,.774,.049,.135),(x+.34,.674,.044,.127),(x+.474,.479,.03,.118)],cz=z*1.10)
        bead("lamp-"+tag,"chassis","sunflower","glass",(1.857,1.11,z*.98),(.131,.114,.117))
        for j in range(pick(7,5,3,2)):
            x=.741+.53*j/(pick(7,5,3,2)-1)
            bar("vent-"+tag+str(j),"chassis","shade","paint",(x,.943,z*.699),(x+.034,1.102,z*.699),.014)
    box("front-light","chassis","sky","glass",.287,1.386,0,.037,.173,.596)
    box("rear-light","chassis","sky","glass",-1.518,1.388,0,.038,.160,.511)
    for s,x in [("f",1.70),("r",-1.50)]:
        bar("shaft-"+s,"axle-"+s,"shade","cast-iron",(x,.37,-.70),(x,.37,.70),.08)
        for tag,z in [("n",-.731),("f",.731)]:
            b="wheel-"+s
            k.own_wheel("tire-"+s+tag,b,"ink","rubber",(0,0,z),.37,.091)
            k.own_wheel("rim-"+s+tag,b,"sunflower","steel-rim",(0,0,z*1.105),.224,.018)
            k.own_wheel("hub-"+s+tag,b,"shade","nickel-plate",(0,0,z*1.129),.075,.012)
    k.own_wheel("spare","chassis","ink","rubber",(.835,.841,-.655),.329,.087)
    k.own_wheel("spare-cap","chassis","sunflower","steel-rim",(.835,.841,-.734),.192,.02)
    for j,x in enumerate([-2.17,2.17]):bar("bumper-"+str(j),"chassis","cream","nickel-plate",(x,.52,-.674),(x,.52,.674),.054)
    k.publish("A 1929 saloon pairs a tall fabric roof with a long louvred bonnet and a side-mounted spare.","Eine Limousine von 1929 verbindet ihr hohes Stoffdach mit langer geschlitzter Haube und seitlichem Reserverad.",[["Seven radiator bars and bonnet louvres.","Sieben Kühlerstäbe und Haubenschlitze."],["Five bars and louvres.","Fünf Stäbe und Schlitze."],["Three bold bars and louvres.","Drei kräftige Stäbe und Schlitze."],["Two radiator bars and two louvres.","Zwei Kühlerstäbe und zwei Schlitze."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
