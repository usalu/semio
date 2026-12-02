"""🎨 A long cream air conditioner has a blue swing flap below a row of dark intake slots."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/split-ac-indoor-unit",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    k.egg("shell","unit","cream","abs-white","y",[(.008,.089,.079,.394),(.027,.100,.097,.416),(.108,.105,.104,.424),(.238,.101,.098,.424),(.282,.092,.084,.411),(.29,.084,.077,.390)],exponent=7)
    box("back","unit","shade","galvanised-steel",.006,.147,0,.006,.12,.379)
    box("slot","unit","shade","abs-grey",.166,.036,0,.030,.023,.386)
    k.egg("flap","vane","sky","abs-grey","y",[(.004,.152,.04,.366),(.013,.156,.047,.383),(.025,.161,.039,.377)],exponent=6)
    for j in range(pick(9,7,5,3)):
        z=-.342+.684*j/(pick(9,7,5,3)-1)
        box("intake-"+str(j),"unit","shade","abs-grey",.089,.284,z,.056,.005,.012)
    bead("readout","unit","sky","display",(.203,.171,.284),(.006,.021,.051))
    k.publish("A long cream air conditioner has a blue swing flap below a row of dark intake slots.","Ein langes helles Klimagerät hat unter dunklen Ansaugschlitzen eine blaue Schwenkklappe.",[["Nine intake slots.","Neun Ansaugschlitze."],["Seven slots.","Sieben Schlitze."],["Five slots.","Fünf Schlitze."],["Three broad slots.","Drei breite Schlitze."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
