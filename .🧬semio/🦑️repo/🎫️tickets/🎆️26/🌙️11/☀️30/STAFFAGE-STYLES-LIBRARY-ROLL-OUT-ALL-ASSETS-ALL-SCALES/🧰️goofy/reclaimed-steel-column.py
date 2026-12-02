"""🎨 Two cherry plates cap a salvaged steel column"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-steel-column",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("web","column","shade","steel-painted",1.8,.26,0,1.77,.115,.016)
    for i,y in enumerate((.145,.375)):
        box("flange-"+str(i),"column","sky","steel-painted",1.8,y,0,1.77,.018,.12)
    for i,(b,x) in enumerate((("base-plate",.018),("head-plate",3.582))):
        box("plate-"+str(i),b,"cherry","steel-rusted",x,.26,0,.018,.20,.195)
    for j,x in enumerate((.7,2.9)):
        box("skid-"+str(j),"bearer-"+("a" if j==0 else "b"),"sunflower","softwood-weathered",x,.06,0,.142,.06,.5)
    bar("loop","sling","cream","polyester-sling",(1.67,.377,0),(2.38,.385,0),.026)
    n=pick(5,4,3,2)
    for j in range(n):
        bead("rust-"+str(j),"column","cherry","steel-rusted",(.41+.58*j,.26,.018),(.064,.034,.005))
    k.publish("Two cherry plates cap a salvaged steel column","Zwei kirschrote Platten schließen eine geborgene Stahlstütze ab",[["5 rust flecks.","5 Roststellen."],["4 rust flecks.","4 Roststellen."],["3 rust flecks.","3 Roststellen."],["2 rust flecks.","2 Roststellen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
