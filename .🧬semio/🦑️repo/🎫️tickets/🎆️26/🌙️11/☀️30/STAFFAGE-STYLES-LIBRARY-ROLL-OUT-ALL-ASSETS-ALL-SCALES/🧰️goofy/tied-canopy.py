"""🎨 A sky-blue canopy hangs from bright diagonal ties"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/tied-canopy",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("wall","canopy","cream","concrete",-.25,2.675,0,.25,2.675,.50)
    box("glass","canopy","sky","glass",2.75,2.349,0,2.75,.044,.48)
    for j,z in enumerate((-.445,.445)):
        box("nose-"+str(j),"canopy","cherry","steel",2.75,2.277,z,2.75,.043,.039)
        bar("tie-"+str(j),"canopy","shade","steel",(.028,4.90,z),(4.89,2.39,z),.029)
    n=pick(6,5,4,3)
    for j in range(n):
        x=.35+j*4.85/(n-1)
        box("purlin-"+str(j),"canopy","sunflower","steel",x,2.304,0,.035,.035,.48)
    k.publish("A sky-blue canopy hangs from bright diagonal ties","Ein himmelblaues Vordach hängt an hellen Zugstäben",[["6 transverse members.","6 Querträger."],["5 transverse members.","5 Querträger."],["4 transverse members.","4 Querträger."],["3 transverse members.","3 Querträger."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
