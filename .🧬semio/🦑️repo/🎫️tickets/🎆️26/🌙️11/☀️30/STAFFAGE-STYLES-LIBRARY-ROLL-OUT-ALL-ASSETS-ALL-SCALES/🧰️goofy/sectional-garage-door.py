"""🎨 Four sunny sectional panels follow cherry tracks"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/sectional-garage-door",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,z in enumerate((-1.218,1.218)):
        box("jamb-"+str(i),"track","cherry","steel",0,1.38,z,.055,1.38,.032)
        box("runner-"+str(i),"track","shade","steel",1.3,2.54,z,1.3,.037,.031)
    bar("spring","spring-shaft","shade","steel",(.074,2.755,-1.15),(.074,2.755,1.15),.085)
    n=pick(5,4,3,2)
    for i in range(4):
        b="panel-"+str(i+1)
        y=.25+.50*i
        box("leaf-"+str(i),b,"sunflower","sandwich-skin",0,y,0,.037,.246,1.183)
        for j in range(n):
            z=-1.05+(j+.5)*2.1/n
            box("press-"+str(i)+"-"+str(j),b,"cream","sandwich-skin",-.039,y,z,.004,.116,.30/n)
    k.publish("Four sunny sectional panels follow cherry tracks","Vier sonnengelbe Torelemente laufen in kirschroten Schienen",[["5 stamped panels per section.","5 Prägungen je Sektion."],["4 stamped panels per section.","4 Prägungen je Sektion."],["3 stamped panels per section.","3 Prägungen je Sektion."],["2 stamped panels per section.","2 Prägungen je Sektion."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
