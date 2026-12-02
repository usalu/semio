"""🎨 An ivory sewing machine and its brown travel hood share a small table with a red foot pedal."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/used-sewing-machine",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("tabletop","table","sunflower","laminate-chipboard",-.04,.731,0,.40,.019,.30)
    for tag,x,z in [("a",-.389,-.247),("b",-.389,.247),("c",.310,-.247),("d",.31,.247)]:bar("table-leg-"+tag,"table","shade","beech-lacquered",(x,.017,z),(x,.721,z),.017)
    box("blanket","blanket","cherry","felt-blanket",-.045,.756,0,.348,.006,.258)
    box("case-base","case","shade","vinyl-chipboard",.069,.793,0,.18,.018,.105)
    box("bed","machine","cream","cast-aluminium",.079,.841,0,.159,.025,.078)
    box("column","machine","cream","cast-aluminium",.188,.945,0,.046,.09,.071)
    k.egg("arm","machine","cream","abs-ivory","x",[(-.012,1.007,.056,.063),(.044,1.034,.043,.066),(.168,1.032,.053,.069),(.227,1.023,.047,.061)],exponent=5)
    bead("flywheel","handwheel","shade","abs-brown",(.238,1.034,0),(.022,.052,.054))
    bar("needle","needle-bar","shade","chromed-steel",(.011,.977,0),(.011,.863,0),.005)
    box("presser","presser","cream","chromed-zinc",.014,.873,0,.015,.006,.011)
    box("cloth","fabric","sky","cotton",.024,.869,.043,.051,.003,.063)
    bar("take-up","take-up","shade","chromed-steel",(.072,1.044,0),(.059,1.108,0),.006)
    bead("spool","machine","cherry","thread",(.147,1.104,0),(.019,.032,.018))
    box("hood","hood","shade","vinyl-chipboard",-.26,.932,0,.143,.152,.093)
    bar("hood-handle","hood","ink","rubber",(-.297,1.105,0),(-.218,1.105,0),.013)
    box("pedal","pedal","cherry","abs-brown",.238,.790,.173,.066,.021,.046)
    for j in range(pick(5,4,3,2)):box("tread-"+str(j),"tread","shade","rubber",.195+.087*j/(pick(5,4,3,2)-1),.816,.173,.003,.003,.036)
    bar("cord","cable","ink","pvc-cable",(.228,.804,.131),(.197,.788,.072),.007)
    k.publish("An ivory sewing machine and its brown travel hood share a small table with a red foot pedal.","Eine elfenbeinfarbene Nähmaschine und ihre braune Haube teilen sich einen kleinen Tisch mit rotem Fußpedal.",[["Five pedal ribs.","Fünf Pedalrippen."],["Four ribs.","Vier Rippen."],["Three ribs.","Drei Rippen."],["Two ribs.","Zwei Rippen."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
