"""🎨 A long brown seesaw balances bright seats over two black tyre stops."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🪑️objects/used-seesaw",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("footing","footing","shade","concrete",0,.028,0,.205,.028,.214)
    box("fulcrum","post","cream","steel-galvanised",0,.254,0,.095,.209,.106)
    bar("bearing","beam","sky","steel-painted",(0,.454,-.19),(0,.454,.19),.069)
    for name,d in [("fore",1),("aft",-1)]:
        b="beam-"+name
        bar("timber-"+name,b,"shade","larch-weathered",(0,.579,0),(d*1.697,.579,0),.096,.09)
        box("seat-"+name,b,"sunflower" if d==1 else "cherry","larch-fresh" if d==1 else "larch-weathered",d*1.54,.705,0,.216,.038,.159)
        bar("handle-post-"+name,b,"sky","steel-painted",(d*1.175,.664,0),(d*1.175,.934,0),.027)
        bar("grip-"+name,b,"cream","steel-worn",(d*1.175,.932,-.151),(d*1.175,.932,.151),.03)
        k.egg("tyre-"+name,"tyre-"+name,"ink","rubber-tyre","y",[(.001,d*1.50,.179,.104),(.053,d*1.50,.169,.10),(.124,d*1.50,.102,.083),(.143,d*1.50,.038,.066)])
    for j in range(pick(4,3,2,1)):bead("scar-"+str(j),"beam","cream","larch-weathered",(.22+.111*j,.59,.092),(.038,.011,.003))
    k.publish("A long brown seesaw balances bright seats over two black tyre stops.","Eine lange braune Wippe trägt farbige Sitze über zwei schwarzen Reifenanschlägen.",[["Four chips.","Vier Kerben."],["Three chips.","Drei Kerben."],["Two chips.","Zwei Kerben."],["One timber scar.","Eine Holzkerbe."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
