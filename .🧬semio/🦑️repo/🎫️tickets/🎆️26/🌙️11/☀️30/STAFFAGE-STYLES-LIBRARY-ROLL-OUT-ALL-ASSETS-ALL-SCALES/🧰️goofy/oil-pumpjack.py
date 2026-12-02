"""🎨 A cherry horsehead nods on a honey walking beam"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🏗️machinery/oil-pumpjack",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("pad","base","cream","concrete",1.33,.142,0,4.52,.142,1.20)
    for j,z in enumerate((-.66,.66)):
        for i,x in enumerate((-1.24,1.24)):
            bar("leg-"+str(j)+str(i),"post","sunflower","painted-steel",(x,.31,z),(0,4.38,z*.45),.10)
    bar("balance","beam","sunflower","painted-steel",(-2.70,4.40,0),(2.73,4.40,0),.141)
    k.egg("horsehead","horsehead","cherry","painted-steel","y",[(3.20,-2.96,.07,.29),(3.68,-2.94,.18,.33),(4.40,-2.81,.32,.35),(5.10,-2.68,.31,.33),(5.395,-2.63,.18,.29)])
    bar("well-casing","base","shade","cast-iron",(-3,-1.247,0),(-3,.26,0),.053)
    bar("polished-rod","rod","shade","chrome",(-3,3.18,0),(-3,-1.27,0),.03)
    bar("pitman-link","pitman","cherry","painted-steel",k.world("pitman",(0,0,0)),k.world("pitman",(2.64,0,0)),.091)
    box("gear-pedestal","skid","shade","painted-steel",2.70,.57,0,.49,.30,.45)
    box("motor-block","skid","shade","painted-steel",4.97,.50,0,.47,.23,.32)
    bar("drive-belt","skid","shade","motor-steel",(3.15,1.22,.32),(4.97,1.05,.32),.065)
    bead("reducer","gearbox","shade","cast-iron",(2.70,1.49,0),(.68,.76,.53))
    bar("crank","crank","sky","cast-iron",k.world("crank",(0,0,.54)),k.world("crank",(.83,0,.54)),.14)
    bead("motor","motor","sky","motor-steel",(4.97,1.103,0),(.69,.46,.39))
    n=pick(6,5,4,3)
    for j in range(n):
        box("rib-"+str(j),"motor","cream","motor-steel",4.58+j*.78/(n-1),1.18,0,.026,.29,.395)
    k.publish("A cherry horsehead nods on a honey walking beam","Ein kirschroter Pferdekopf nickt am honigfarbenen Balancier",[["6 motor ribs.","6 Motorrippen."],["5 motor ribs.","5 Motorrippen."],["4 motor ribs.","4 Motorrippen."],["3 motor ribs.","3 Motorrippen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
