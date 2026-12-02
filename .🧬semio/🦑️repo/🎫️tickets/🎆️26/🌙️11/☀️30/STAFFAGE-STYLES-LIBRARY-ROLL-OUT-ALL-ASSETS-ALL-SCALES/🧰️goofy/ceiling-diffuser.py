"""🎨 Four-way ceiling vanes descend from a square flange beneath a round blue duct neck."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/ceiling-diffuser",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("flange","body","cream","powder-coated-steel",0,-.006,0,.2975,.007,.2975)
    k.egg("collar","body","sky","galvanised-steel","y",[(.001,0,.116,.116),(.040,0,.115,.115),(.050,0,.119,.119)])
    count=pick(4,3,3,2)
    for j in range(count):
        f=j/(count-1);r=.268-.148*f;h=-.013-.043*f
        k.egg("vane-"+str(j),"body","cream" if j%2==0 else "sky","powder-coated-steel","y",[(h-.013,0,r*.91,r*.91),(h-.009,0,r,r),(h,0,r,r)],exponent=8)
    box("boss","body","cream","powder-coated-steel",0,-.063,0,.083,.007,.083)
    k.publish("Four-way ceiling vanes descend from a square flange beneath a round blue duct neck.","Vier Ausblasflächen staffeln sich unter einem quadratischen Flansch mit blauem Anschlussstutzen.",[["Four nested vanes.","Vier gestaffelte Lamellen."],["Three nested vanes.","Drei gestaffelte Lamellen."],["Three broad vanes.","Drei breite Lamellen."],["Two stepped vanes.","Zwei Stufenlamellen."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
