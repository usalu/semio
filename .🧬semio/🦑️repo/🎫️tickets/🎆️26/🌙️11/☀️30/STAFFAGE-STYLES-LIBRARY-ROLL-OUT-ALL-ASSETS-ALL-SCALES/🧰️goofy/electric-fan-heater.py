"""🎨 A squat cream fan heater has a cherry control knob and blue grille over its glowing element."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/electric-fan-heater",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    k.egg("shell","body","cream","abs-cream","y",[(.012,0,.084,.093),(.039,0,.095,.113),(.225,-.004,.094,.111),(.286,-.004,.083,.101),(.307,-.006,.065,.09)],exponent=5)
    box("foot","body","shade","rubber-foot",0,.009,0,.082,.009,.095)
    box("grille-seat","body","shade","pc-heat",0,.148,-.110,.079,.095,.010)
    bead("coil","body","sunflower","nichrome-coil",(0,.147,-.120),(.066,.077,.004))
    for j in range(pick(7,5,3,2)):
        x=-.059+.118*j/(pick(7,5,3,2)-1)
        bar("guard-"+str(j),"body","sky","steel-mesh",(x,.069,-.122),(x,.224,-.122),pick(.004,.006,.008,.01))
    bead("spindle","fan","cherry","steel-zinc",(0,.147,-.122),(.018,.018,.004))
    bead("dial","knob","cherry","pp-dial",(.037,.266,-.102),(.026,.026,.012))
    bar("index","knob","cream","pp-dial",(.037,.266,-.113),(.047,.278,-.113),.003)
    k.layers.update({"grille-seat":dict(e=1),"coil":dict(e=2),"spindle":dict(e=4),"dial":dict(e=4),"index":dict(e=5)})
    for j in range(pick(7,5,3,2)):k.layers["guard-"+str(j)]=dict(e=3)
    k.publish("A squat cream fan heater has a cherry control knob and blue grille over its glowing element.","Ein gedrungener heller Heizlüfter trägt einen roten Regler und ein blaues Gitter vor der Heizwendel.",[["Seven grille guards.","Sieben Gitterstäbe."],["Five guards.","Fünf Gitterstäbe."],["Three thick guards.","Drei kräftige Gitterstäbe."],["Two broad guards and control dial.","Zwei breite Stäbe und Drehknopf."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
