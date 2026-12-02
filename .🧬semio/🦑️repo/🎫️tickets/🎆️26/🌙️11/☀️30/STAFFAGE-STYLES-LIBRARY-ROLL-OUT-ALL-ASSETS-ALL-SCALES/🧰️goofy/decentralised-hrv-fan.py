"""🎨 A square ventilation tray carries a clay heat store and a blue five-blade reversing fan."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/decentralised-hrv-fan",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("tray","plate","cream","abs-plastic",0,0,.096,.130,.130,.011)
    k.egg("sleeve","ring","shade","epp-foam","z",[(-.112,0,.098,.098),(-.102,0,.102,.102),(.104,0,.103,.103),(.12,0,.097,.097)])
    k.egg("clay","core","sunflower","ceramic-honeycomb","z",[(-.113,0,.092,.092),(-.105,0,.092,.092)])
    for j in range(5):
        a=2*pi*j/5+.1
        bar("blade-"+str(j),"rotor","sky","abs-plastic",(.026*cos(a),.026*sin(a),-.113),(.074*cos(a+.43),.074*sin(a+.43),-.110),pick(.013,.015,.017,.019),pick(.021,.022,.023,.024))
    bead("hub","rotor","cherry","motor-housing",(0,0,-.112),(.030,.030,.008))
    if scale<=100:
        for j in range(pick(8,4,0,0)):
            a=2*pi*j/pick(8,4,1,1)
            bead("cell-"+str(j),"core","shade","ceramic-honeycomb",(.07*cos(a),.07*sin(a),-.114),(.006,.006,.003))
    k.publish("A square ventilation tray carries a clay heat store and a blue five-blade reversing fan.","Eine quadratische Lüftungswanne trägt einen keramischen Wärmespeicher und ein blaues Wendelüfterrad.",[["Five blades over eight core cells.","Fünf Schaufeln vor acht Speicherzellen."],["Four visible core cells.","Vier sichtbare Speicherzellen."],["A solid ochre core face.","Eine geschlossene ockerfarbene Speicherfläche."],["Five thick blades.","Fünf kräftige Schaufeln."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
