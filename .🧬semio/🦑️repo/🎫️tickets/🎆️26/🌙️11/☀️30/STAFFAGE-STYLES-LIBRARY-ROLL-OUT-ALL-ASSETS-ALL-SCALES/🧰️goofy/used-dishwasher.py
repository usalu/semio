"""🎨 A taped cream dishwasher on a timber half-pallet opens onto two blue wire baskets."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/used-dishwasher",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for tag,z in [("a",-.23),("b",.23)]:box("runner-"+tag,"pallet","shade","pallet-spruce",.30,.051,z,.4,.051,.056)
    count=pick(6,5,4,3)
    for j in range(count):box("board-"+str(j),"pallet","sunflower","pallet-spruce",-.1+.8*(j+.5)/count,.121,0,.35/count,.019,.299)
    box("base","base","shade","base-unit",.288,.199,0,.284,.058,.282)
    for tag,z in [("l",.289),("r",-.289)]:box("side-"+tag,"side-"+tag,"cream","painted-steel",.286,.578,z,.277,.373,.010)
    box("back","back","shade","tub-frame",.012,.588,0,.011,.348,.277)
    box("tub","tub","cream","stainless-steel",.287,.268,0,.254,.014,.259)
    box("top","worktop","cream","laminate-chipboard",.288,.973,0,.301,.021,.297)
    for tag,y,bone in [("lo",.346,"basket-lower"),("hi",.659,"basket-upper")]:
        box("basket-base-"+tag,bone,"sky","coated-wire",.296,y,0,.218,.012,.233)
        for side,z in [("l",.227),("r",-.227)]:bar("basket-rim-"+tag+side,bone,"ink","coated-wire",(.079,y+.072,z),(.505,y+.072,z),.009)
        for j in range(pick(5,4,3,2)):
            x=.095+.397*j/(pick(5,4,3,2)-1)
            bar("wire-"+tag+str(j),bone,"sky","coated-wire",(x,y-.003,-.222),(x,y+.068,-.222),.008)
    for tag,bone,y in [("lo","spray-lower",.286),("hi","spray-upper",.574)]:
        bar("sprayer-"+tag,bone,"cream","pp-grey",(.138,y,-.066),(.446,y,.066),.014)
    box("door","door","cream","door-composite",.559,.612,0,.022,.344,.284)
    box("control","door","sunflower","panel-abs",.582,.895,0,.007,.052,.283)
    bead("knob","door","shade","knob-abs",(.59,.891,.173),(.013,.029,.03))
    box("plinth","plinth","shade","pp-plinth",.546,.202,0,.019,.061,.282)
    bar("hose","hoses","shade","pvc-hose",(-.005,.446,-.187),(-.005,.669,-.163),.017)
    k.publish("A taped cream dishwasher on a timber half-pallet opens onto two blue wire baskets.","Eine abgeklebte helle Spülmaschine auf einer Holzhalbpalette öffnet sich vor zwei blauen Drahtkörben.",[["Six deck planks and five basket wires.","Sechs Bretter und fünf Korbdrähte."],["Five planks and four wires.","Fünf Bretter und vier Drähte."],["Four planks and three wires.","Vier Bretter und drei Drähte."],["Three planks and two wires.","Drei Bretter und zwei Drähte."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
