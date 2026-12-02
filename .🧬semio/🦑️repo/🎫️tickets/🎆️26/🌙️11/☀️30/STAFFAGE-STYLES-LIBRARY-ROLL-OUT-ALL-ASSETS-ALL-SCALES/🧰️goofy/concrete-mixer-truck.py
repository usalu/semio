"""🎨 A sunny mixing drum rides behind a cherry cab"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🏗️machinery/concrete-mixer-truck",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("frame","chassis","shade","cast-iron",-.03,.96,0,4.27,.20,.89)
    box("cab","chassis","cherry","paint-steel",3.31,1.825,0,1.14,.764,1.19)
    box("windshield","chassis","sky","glass",4.392,2.50,0,.055,.412,1.075)
    box("roof","chassis","cherry","paint-steel",3.31,2.945,0,1.15,.055,1.21)
    for j,z in enumerate((-1.15,1.15)):
        box("side-pane-"+str(j),"chassis","sky","glass",3.28,2.554,z,1.035,.350,.035)
    for j,x in enumerate((-3.05,1.30)):
        box("cradle-"+str(j),"chassis","cherry","paint-steel",x,1.56,0,.136,.48,.68)
    box("hopper","chassis","sunflower","paint-steel",-3.73,2.50,0,.25,.49,.42)
    k.egg("mixer","drum","sunflower","drum-paint","x",[(-3.52,3.04,.35,.37),(-2.87,2.90,.55,.57),(-1.41,2.58,1.065,1.15),(-.28,2.43,1.100,1.16),(1.2,2.23,.69,.78),(1.67,2.12,.35,.40)])
    bar("chute","chute","cream","galvanised-steel",(-3.97,1.94,0),(-5.09,1.484,0),.09)
    for i in range(1,5):
        for side in ("l","r"):
            b="wheel-"+str(i)+"-"+side
            k.own_wheel("tire-"+str(i)+side,b,"ink","rubber",(0,0,0),pick(.520,.524,.528,.520),.190)
            k.own_wheel("hub-"+str(i)+side,b,"sky","cast-iron",(0,0,.196 if side=="l" else -.196),.227,.012)
    n=pick(5,4,3,2)
    for j in range(n):
        x=-1.42+.25*j
        bead("drum-mark-"+str(j),"drum-spiral","cherry","drum-paint",(x,2.59,1.13),(.092,.259,.055))
    k.publish("A sunny mixing drum rides behind a cherry cab","Eine sonnengelbe Mischtrommel rollt hinter einem kirschroten Führerhaus",[["5 drum markings.","5 Trommelzeichen."],["4 drum markings.","4 Trommelzeichen."],["3 drum markings.","3 Trommelzeichen."],["2 drum markings.","2 Trommelzeichen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
