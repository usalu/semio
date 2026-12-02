"""🎨 A small brass elbow carries a cream thermostatic head with a cherry index."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/thermostatic-radiator-valve",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    bar("inlet","body","sunflower","brass",(0,-.071,0),(0,0,0),.009)
    bar("outlet","body","sunflower","brass",(0,0,0),(.049,0,0),.009)
    bead("valve","body","sunflower","brass",(0,0,0),(.019,.019,.017))
    k.egg("collar","head","shade","brass","z",[(-.033,0,.020,.020),(-.012,0,.022,.022)])
    k.egg("handwheel","knob","cream","abs-plastic","z",[(-.093,0,.020,.020),(-.087,0,.0265,.0265),(-.034,0,.0265,.0265)])
    for j in range(pick(7,5,4,3)):
        a=2*pi*j/pick(7,5,4,3)
        bar("flute-"+str(j),"knob","shade","abs-plastic",(.025*cos(a),.025*sin(a),-.080),(.025*cos(a),.025*sin(a),-.041),.002)
    bead("index","knob","cherry","abs-plastic",(.007,.006,-.093),(.004,.003,.001))
    k.publish("A small brass elbow carries a cream thermostatic head with a cherry index.","Ein kleiner Messingwinkel trägt einen hellen Thermostatkopf mit rotem Zeiger.",[["Seven grip flutes.","Sieben Griffnuten."],["Five flutes.","Fünf Nuten."],["Four flutes.","Vier Nuten."],["Three flutes.","Drei Nuten."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
