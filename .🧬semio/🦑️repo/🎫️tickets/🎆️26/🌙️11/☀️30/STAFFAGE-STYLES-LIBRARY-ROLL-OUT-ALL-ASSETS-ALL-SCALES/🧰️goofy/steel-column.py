"""🎨 A blue rolled section rises from a cherry base plate"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/steel-column",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("sole","column","cherry","steel",0,.023,0,.150,.023,.130)
    box("web","column","sky","steel",0,1.515,0,.018,1.469,.092)
    for j,z in enumerate((-.093,.093)):
        box("flange-"+str(j),"column","sky","steel",0,1.515,z,.106,1.469,.014)
    box("cap","column","sunflower","steel",0,2.985,0,.115,.015,.11)
    n=pick(4,3,2,1)
    for j in range(n):
        x=.117*(1 if j%2 else -1)
        z=.103*(1 if j<2 else -1)
        bead("bolt-"+str(j),"column","shade","steel",(x,.050,z),(.014,.012,.014))
    k.publish("A blue rolled section rises from a cherry base plate","Ein blaues Walzprofil steht auf kirschroter Fußplatte",[["4 visible base bolts.","4 sichtbare Fußbolzen."],["3 visible base bolts.","3 sichtbare Fußbolzen."],["2 visible base bolts.","2 sichtbare Fußbolzen."],["1 visible base bolts.","1 sichtbare Fußbolzen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
