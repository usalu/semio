"""🎨 A blue pedestal bin wears an oversized green hinged cap."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🪑️objects/waste-bin",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    k.egg("pedestal","base-plate","shade","hdpe-plastic","y",[(.001,0,.202,.198),(.041,0,.207,.202),(.110,0,.137,.134),(.181,0,.133,.132)])
    k.egg("bin","body","sky","hdpe-plastic","y",[(.159,0,.146,.143),(.201,0,.181,.175),(.303,0,.214,.209),(.729,0,.242,.232),(.902,0,.248,.239),(.950,0,.245,.237)],exponent=2.8)
    k.egg("liner","body","ink","ldpe-film","y",[(.915,0,.248,.238),(.951,0,.250,.240),(.962,0,.234,.227)])
    k.egg("lid","lid","grass","hdpe-plastic","y",[(.95,0,.257,.244),(.969,0,.265,.250),(1.004,-.013,.231,.219),(1.032,-.046,.102,.107)])
    bar("hinge","lid","ink","hdpe-plastic",(-.246,.971,-.105),(-.246,.971,.105),.018)
    for j in range(pick(5,4,3,2)):
        z=-.119+.238*j/(pick(5,4,3,2)-1)
        bar("rib-"+str(j),"body","sky","hdpe-plastic",(.177,.272,z),(.212,.803,z),.010,.012)
    k.publish("A blue pedestal bin wears an oversized green hinged cap.","Ein blauer Standabfalleimer trägt eine übergroße grüne Klappe.",[["Five pressed ribs.","Fünf Pressrippen."],["Four ribs.","Vier Rippen."],["Three ribs.","Drei Rippen."],["Two broad ribs.","Zwei kräftige Rippen."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
