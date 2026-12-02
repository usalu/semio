"""🎨 Two small wheels flank a long blue deck and a folding red steering column."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🚜️vehicles/electric-kick-scooter",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    k.egg("battery-deck","deck","sky","anodised","x",[(-.529,.161,.036,.056),(-.42,.156,.044,.085),(.205,.153,.045,.089),(.309,.189,.041,.067)],exponent=5)
    box("grip-mat","deck","shade","griptape",-.09,.203,0,.307,.012,.077)
    for j in range(pick(6,4,3,2)):box("ridge-"+str(j),"deck","ink","griptape",-.353+j*.51/(pick(6,4,3,2)-1),.213,0,.008,.003,.064)
    bar("head-neck","deck","sky","anodised",(.224,.144,0),(.38,.376,0),.044,.036)
    bar("stem","stem","cherry","anodised",(.368,.382,0),(.243,1.078,0),pick(.028,.03,.036,.041))
    bead("hinge","stem","sunflower","anodised",(.365,.386,0),(.047,.050,.047))
    bar("fork","fork","shade","anodised",(.39,.379,0),(.433,.110,0),.034,.029)
    bar("bar","stem","cream","anodised",(.244,1.078,-.197),(.244,1.078,.197),.018)
    for side,z in [("near",-.159),("far",.159)]:
        bar("grip-"+side,"stem","ink","rubber",(.244,1.078,z*.72),(.242,1.08,z*1.23),.019)
    bead("lamp","stem","sunflower","plastic",(.276,1.076,0),(.032,.035,.034))
    for side,x in [("r",-.43),("f",.43)]:
        b="wheel-"+side
        k.own_wheel("tire-"+side,b,"ink","rubber",(0,0,0),.108,.033)
        for tag,z in [("n",-.036),("f",.036)]:k.own_wheel("hub-"+side+tag,b,"cream","motor-alloy" if side=="f" else "steel-disc",(0,0,z),.065,.009)
    k.egg("brake-guard","deck","cherry","plastic","x",[(-.55,.165,.016,.034),(-.50,.225,.016,.039),(-.438,.238,.016,.040),(-.375,.224,.018,.039),(-.348,.201,.015,.04)],exponent=3)
    k.publish("Two small wheels flank a long blue deck and a folding red steering column.","Zwei kleine Räder flankieren ein langes blaues Trittbrett und eine klappbare rote Lenksäule.",[["Six deck ridges and a rear guard.","Sechs Trittstege und ein Schutzblech."],["Four ridges.","Vier Stege."],["Three broad ridges.","Drei breite Stege."],["Two ridges and a thickened stem.","Zwei Stege und ein verstärkter Schaft."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
