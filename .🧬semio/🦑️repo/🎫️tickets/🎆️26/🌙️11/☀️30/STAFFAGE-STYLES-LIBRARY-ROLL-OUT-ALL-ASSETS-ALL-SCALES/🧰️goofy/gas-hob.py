"""🎨 A single blue flame crown sits between four black pot supports on a cream domino hob."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/gas-hob",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("enamel","hob","cream","steel-enamel",0,.027,0,.15,.025,.26)
    for t,x,z in [("fl",.119,.228),("fr",.119,-.228),("rl",-.119,.228),("rr",-.119,-.228)]:bead("foot-"+t,"hob","shade","rubber",(x,.004,z),(.018,.004,.021))
    k.egg("burner","burner","shade","brass","y",[(.05,0,.069,.069),(.068,0,.070,.070),(.078,0,.054,.054)])
    k.egg("crown","flame-body","sky","flame","y",[(.072,0,.065,.065),(.083,0,.069,.069),(.094,0,.059,.059)])
    for j in range(pick(8,6,4,3)):
        a=2*pi*j/pick(8,6,4,3)
        bead("jet-"+str(j),"flame-tip","sky","flame",(.057*cos(a),.093,.057*sin(a)),(.009,.014,.009))
    for j in range(4):
        a=pi/4+pi*j/2;c,s=cos(a),sin(a)
        bar("outer-"+str(j),"trivet","ink","cast-iron",(.138*c,.060,.138*s),(.12*c,.102,.12*s),.009)
        bar("finger-"+str(j),"trivet","ink","cast-iron",(.12*c,.103,.12*s),(.054*c,.103,.054*s),.011)
    bead("dial","knob","shade","bakelite",(.101,.070,-.164),(.023,.018,.024))
    k.publish("A single blue flame crown sits between four black pot supports on a cream domino hob.","Eine blaue Flammenkrone sitzt zwischen vier schwarzen Topfauflagen auf einem hellen Dominokochfeld.",[["Eight flame tips and four supports.","Acht Flammenspitzen und vier Auflagen."],["Six flame tips.","Sechs Flammenspitzen."],["Four flame tips.","Vier Flammenspitzen."],["Three flame tips.","Drei Flammenspitzen."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
