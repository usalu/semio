"""🎨 Honey roof timbers carry a red ridge joint"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-timber-roof-truss",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("tie","truss","sunflower","softwood-weathered",4.7,.218,0,4.70,.083,.086)
    for j,(b,x) in enumerate((("top-chord-l",.16),("top-chord-r",9.24))):
        bar("rafter-"+str(j),b,"sunflower","softwood-weathered",(x,.214,0),(4.70,2.45,0),.103)
    for i,(b,x,xx,yy) in enumerate((("web-bf",3.2,2.37,1.32),("web-fc",3.2,4.7,2.43),("web-gc",6.2,4.7,2.43),("web-gd",6.2,7.02,1.32))):
        bar("web-"+str(i),b,"cream","softwood-sawn",(x,.229,0),(xx,yy,0),.073)
    for j,(b,x) in enumerate((("trestle-l",2),("trestle-r",7.4))):
        box("foot-"+str(j),b,"shade","softwood-weathered",x,.069,0,.17,.069,.75)
    bead("ridge","truss","cherry","steel-primed",(4.7,2.43,0),(.163,.122,.11))
    n=pick(4,3,2,1)
    for j in range(n):
        bead("bolt-"+str(j),"truss","cherry","steel-primed",(1.4+j*1.68,.22,.085),(.055,.055,.014))
    k.publish("Honey roof timbers carry a red ridge joint","Honigfarbene Dachhölzer tragen einen roten Firstknoten",[["4 tie bolts.","4 Zugbandbolzen."],["3 tie bolts.","3 Zugbandbolzen."],["2 tie bolts.","2 Zugbandbolzen."],["1 tie bolts.","1 Zugbandbolzen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
