"""🎨 Copper-coloured ports mark a blue plate exchanger"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🏗️machinery/plate-heat-exchanger",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,x in enumerate((-.247,.247)):
        box("frame-"+str(i),"frame","sky","galvanised-steel",x,.302,0,.022,.302,.242)
    n=pick(13,10,7,5)
    for j in range(n):
        x=-.22+(j+.50)*.44/n
        box("plate-"+str(j),"plates","cream" if j%2==0 else "shade","aluminium-plate",x,.302,0,.183/n,.281,.228)
    for i,x in enumerate((-.28,.28)):
        for j,z in enumerate((-.161,.161)):
            bead("port-"+str(i)+str(j),"ports","cherry","galvanised-steel",(x,.351,z),(.031,.077,.077))
    box("damper","damper","sunflower","aluminium-plate",0,.608,0,.195,.012,.235)
    k.publish("Copper-coloured ports mark a blue plate exchanger","Kupferfarbene Anschlüsse markieren einen blauen Plattenwärmetauscher",[["13 plate edges.","13 Plattenkanten."],["10 plate edges.","10 Plattenkanten."],["7 plate edges.","7 Plattenkanten."],["5 plate edges.","5 Plattenkanten."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
