"""🎨 Three tipping bins share a plinth with a discarded green bottle."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🪑️objects/used-recycling-bin-cluster",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("plinth","pad","shade","concrete-weathered",0,.04,0,.28,.04,.85)
    for b,z in [("r",-.73),("cr",-.24),("cl",.24),("l",.73)]:
        box("post-"+b,"post-"+b,"ink","steel-powder-coated",-.10,.54,z,.022,.46,.022)
    for b,z,sw,mat in [("r",-.48,"sunflower","hdpe-yellow-faded"),("c",0,"sky","hdpe-blue-faded"),("l",.48,"cream","hdpe-grey-faded")]:
        k.egg("pail-"+b,"bin-"+b,sw,mat,"y",[(.175,.006,.118,.123),(.255,.023,.163,.173),(.8,.014,.196,.210),(.935,.003,.198,.208)],exponent=4,cz=z)
        k.egg("lid-"+b,"lid-"+b,"grass" if b=="l" else sw,"hdpe-grey-new" if b=="l" else mat,"y",[(.937,0,.209,.218),(1.003,-.008,.204,.207),(1.083,-.067,.122,.128)],exponent=4,cz=z)
        bead("slot-"+b,"lid-"+b,"ink",mat,(.115,1.042,z),(.041,.018,.112))
    bead("bottle-body","bottle","grass","glass-green",(.055,.175,.802),(.030,.094,.030))
    bar("bottle-neck","bottle","grass","glass-green",(.055,.25,.802),(.055,.330,.802),.014)
    for j in range(pick(4,3,2,1)):
        bar("tag-"+str(j),"bin-c","cream","hdpe-blue-faded",(.202,.54+.02*j,-.085+.038*j),(.201,.61+.012*j,-.063+.038*j),.008)
    k.publish("Three tipping bins share a plinth with a discarded green bottle.","Drei Kippeimer teilen sich einen Sockel mit einer grünen Flasche.",[["Four tag strokes.","Vier Graffitistriche."],["Three marks.","Drei Striche."],["Two marks.","Zwei Striche."],["A single paint mark.","Ein Farbstrich."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
