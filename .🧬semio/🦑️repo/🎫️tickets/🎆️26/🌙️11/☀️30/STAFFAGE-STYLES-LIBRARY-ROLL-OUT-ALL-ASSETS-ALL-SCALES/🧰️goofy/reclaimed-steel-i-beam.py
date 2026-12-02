"""🎨 A rusty I section with a bright salvaged cleat"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-steel-i-beam",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,y in enumerate((.113,.328)):
        box("flange-"+str(i),"beam","cherry","steel-rusted",3,y,0,3,.012,.085)
    box("web","beam","shade","steel-rusted",3,.22,0,3,.10,.009)
    for i,x in enumerate((1.2,4.7)):
        box("bearer-"+str(i),"bearer-"+("a" if i==0 else "b"),"sunflower","softwood-weathered",x,.05,0,.145,.05,.30)
    box("cleat","cleat","cream","steel-rusted",5.932,.22,.044,.075,.075,.034)
    n=pick(5,4,3,2)
    for j in range(n):
        bead("scale-"+str(j),"beam","sunflower","steel-rusted",(.72+.96*j,.206+.02*(j%2),.010),(.091,.018,.005))
    k.publish("A rusty I section with a bright salvaged cleat","Ein rostiger I-Träger mit heller Anschlusslasche",[["5 rust scales.","5 Rostschuppen."],["4 rust scales.","4 Rostschuppen."],["3 rust scales.","3 Rostschuppen."],["2 rust scales.","2 Rostschuppen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
