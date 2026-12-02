"""🎨 Cream radiator panels stand in a cherry transport rack"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/used-panel-radiator-pallet",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("board","pallet","sunflower","softwood",.60,.07,0,.60,.07,.40)
    for i,z in enumerate((-.35,-.137,.07,.27)):
        b="radiator" if not i else "stack"
        box("panel-"+str(i),b,"cream","painted-steel",.60,.497,z,.533,.311,.038)
    for j,x in enumerate((.061,1.14)):
        box("upright-"+str(j),"pallet","cherry","rack-steel",x,.475,.363,.029,.339,.032)
    n=pick(10,8,6,4)
    for j in range(n):
        x=.12+(j+.50)*.96/n
        box("rib-"+str(j),"radiator","sunflower","painted-steel",x,.494,-.39,.012,.259,.004)
    bead("knob","radiator","shade","abs-plastic",(.086,.755,-.402),(.045,.044,.033))
    k.publish("Cream radiator panels stand in a cherry transport rack","Helle Heizkörper stehen im kirschroten Transportgestell",[["10 front panel ribs.","10 vordere Plattenrippen."],["8 front panel ribs.","8 vordere Plattenrippen."],["6 front panel ribs.","6 vordere Plattenrippen."],["4 front panel ribs.","4 vordere Plattenrippen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
