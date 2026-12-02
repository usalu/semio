"""🎨 Honey pipes line a long blue radiant strip"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/used-radiant-ceiling-strip",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,x in enumerate((.75,3.0,5.25)):
        box("skid-"+str(i),"bearers","shade","softwood",x,.049,0,.112,.049,.55)
    box("tray","panel","sky","coated-steel",3,.137,0,3,.035,.465)
    n=pick(6,5,4,3)
    for j in range(n):
        z=-.37+.74*j/(n-1)
        bar("tube-"+str(j),"panel","sunflower","steel-tube",(.05,.193,z),(5.95,.193,z),.030)
    for i,x in enumerate((.08,5.92)):
        box("header-"+str(i),"panel","cherry","galvanised-steel",x,.189,0,.042,.034,.45)
    k.publish("Honey pipes line a long blue radiant strip","Honigfarbene Rohre säumen eine lange blaue Strahlplatte",[["6 radiant tubes.","6 Strahlrohre."],["5 radiant tubes.","5 Strahlrohre."],["4 radiant tubes.","4 Strahlrohre."],["3 radiant tubes.","3 Strahlrohre."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
