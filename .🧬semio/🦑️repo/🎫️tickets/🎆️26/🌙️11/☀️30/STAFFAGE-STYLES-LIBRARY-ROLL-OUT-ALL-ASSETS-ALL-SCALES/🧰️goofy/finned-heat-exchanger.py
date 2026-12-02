"""🎨 Copper return bends flank a blue fin pack"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🏗️machinery/finned-heat-exchanger",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,z in enumerate((-.224,.216)):
        box("frame-"+str(i),"frame","shade","galvanised-steel",0,.26,z,.05,.26,.014)
    for i,y in enumerate((.018,.502)):
        box("edge-"+str(i),"frame","shade","galvanised-steel",0,y,0,.05,.018,.226)
    n=pick(12,9,6,4)
    for j in range(n):
        z=-.21+(j+.50)*.42/n
        box("fin-"+str(j),"fins","sky","aluminium-fin",0,.26,z,.038,.227,.072/n)
    for i,y in enumerate((.097,.203,.314,.427)):
        bar("pipe-"+str(i),"tubes","cherry","copper",(0,y,-.23),(0,y,.268),.014)
        if i%2==0:
            bar("return-"+str(i),"tubes","cherry","copper",(0,y,.270),(0,y+.105,.270),.023)
    k.publish("Copper return bends flank a blue fin pack","Kupferbögen säumen einen blauen Lamellenblock",[["12 fins.","12 Lamellen."],["9 fins.","9 Lamellen."],["6 fins.","6 Lamellen."],["4 fins.","4 Lamellen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
