"""🎨 A slim silver laptop opens on a dark hinge above a broad blue screen and a compact keyboard."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/laptop",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("base","base","cream","alu-anodised",0,.0078,0,.109,.0057,.1565)
    for side,z in [("n",-.119),("f",.119)]:bar("foot-"+side,"base","shade","rubber-foot",(-.071,.003,z),(.068,.003,z),.002)
    box("keyboard-bed","base","shade","keycap-plastic",-.012,.0142,0,.057,.0015,.133)
    for row in range(pick(4,3,2,1)):
        for col in range(pick(9,6,4,3)):
            box("key-"+str(row)+"-"+str(col),"base","cream","keycap-plastic",-.052+.077*(row+.5)/pick(4,3,2,1),.0157,-.125+.25*(col+.5)/pick(9,6,4,3),.028/pick(4,3,2,1),.0008,.079/pick(9,6,4,3))
    box("trackpad","base","sky","alu-anodised",.073,.0138,0,.024,.0006,.040)
    bar("hinge","base","shade","hinge-steel",(-.100,.012,-.121),(-.100,.012,.121),.005)
    box("lid","lid","shade","alu-anodised",.001,.0165,0,.106,.0025,.1565)
    box("display","lid","sky","display-glass",.001,.0118,0,.0975,.0007,.145)
    k.publish("A slim silver laptop opens on a dark hinge above a broad blue screen and a compact keyboard.","Ein flacher silberner Laptop öffnet sich am dunklen Scharnier mit breitem blauem Bildschirm und kompakter Tastatur.",[["Four rows of nine key groups.","Vier Reihen mit neun Tastengruppen."],["Three rows of six groups.","Drei Reihen mit sechs Gruppen."],["Two rows of four groups.","Zwei Reihen mit vier Gruppen."],["Three grouped keys.","Drei Tastengruppen."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
