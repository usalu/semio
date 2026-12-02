"""🎨 A blueberry sunbed tilts on two cherry-red feet."""
import sys
from objects_board import Board, cos, sin, pi


def build(scale):
    k = Board("🏗️machinery/solar-thermal-collector", scale)
    box, bead, bar, pick = k.box, k.bead, k.bar, k.pick
    for sign in (-1, 1):
        z = sign*.39
        box("foot"+str(sign),"stand","cherry","galvanised-steel",0,.055,z,.75,.055,.072)
        bar("strut"+str(sign),"stand","sunflower","galvanised-steel",(-.62,.085,z),(-.56,1.10,z),pick(.043,.045,.055,.065))
    k.egg("plump-tray","housing","shade","anodised-aluminium","x",[(-.845,1.286,.050,.38),(-.766,1.302,.083,.50),(.735,.252,.071,.50),(.85,.221,.044,.39)],4)
    k.egg("collector-glass","glass","sky","solar-glass","x",[(-.82,1.356,.033,.39),(-.75,1.345,.049,.46),(.735,.301,.045,.46),(.827,.25,.026,.39)],4)
    for i in range(pick(5,4,3,1)):
        x = -.58+i*pick(.27,.34,.47,.40)
        y = .85-.701*x
        bar("sunshine-"+str(i),"absorber","cream","selective-absorber",(x,y,-.35),(x,y,.35),pick(.020,.026,.034,.052))
    bar("collector-lip","headers","sunflower","copper",(.78,.263,-.47),(.78,.263,.47),pick(.034,.039,.043,.05))
    k.publish("A blueberry sunbed tilts on two cherry-red feet", "Eine blaubeerblaue Sonnenliege kippt auf zwei kirschroten Füßen", [["Five honey stripes cross the face","Fünf Honigstreifen queren die Scheibe"],["Four broad absorber stripes","Vier breite Absorberstreifen"],["Three stripes and a plumper toe","Drei Streifen und eine dickere Spitze"],["One cream glint on the blue cushion","Ein heller Glanz auf dem blauen Kissen"]])


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
