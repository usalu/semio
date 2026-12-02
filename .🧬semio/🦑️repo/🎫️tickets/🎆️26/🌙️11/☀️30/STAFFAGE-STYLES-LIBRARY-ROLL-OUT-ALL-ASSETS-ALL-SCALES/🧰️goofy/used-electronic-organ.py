"""🎨 Two cream manuals sit over a wood organ cabinet with bass pedals and a red bench cushion."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/used-electronic-organ",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("dolly","dolly","sunflower","dolly-beech",-.06,.106,0,.279,.033,.51)
    for tag,x,z in [("rl",-.266,-.435),("rr",-.266,.435),("fl",.137,-.435),("fr",.137,.435)]:bead("wheel-"+tag,"dolly","ink","castor-rubber",(x,.046,z),(.043,.046,.023))
    box("cabinet","cabinet","shade","veneer-aged",-.105,.541,0,.184,.396,.523)
    box("speaker","cabinet","cream","grille-cloth",.081,.529,0,.009,.199,.403)
    for tag,x,y in [("upper",-.055,.937),("lower",.094,.824)]:
        box("manual-"+tag,"cabinet","cream","key-acrylic-yellowed",x,y,0,.077,.020,.494)
        count=pick(18,13,9,6)
        for j in range(count):
            if j%7 not in (2,6):box("sharp-"+tag+str(j),"lower-key" if tag=="lower" and j==0 else "cabinet","ink","key-black-aged",x-.025,y+.022,-.468+.936*j/(count-1),.041,.010,.20/count)
    for tag,z in [("near",-.505),("far",.505)]:box("cheek-"+tag,"cabinet","shade","veneer-worn",-.156,.964,z,.139,.081,.020)
    box("cover","key-cover","shade","veneer-aged",-.16,1.063,0,.159,.05,.535)
    box("pedalbase","pedalboard","shade","pedal-beech",.115,.165,0,.193,.032,.347)
    for j in range(pick(9,7,5,3)):box("pedal-"+str(j),"pedalboard","sunflower","pedal-natural",.155,.204,-.29+.58*j/(pick(9,7,5,3)-1),.127,.011,.023)
    box("swell","swell-pedal","ink","pedal-felt",.157,.217,.36,.078,.025,.054)
    for tag,x,z in [("a",.372,-.246),("b",.372,.246),("c",.61,-.246),("d",.61,.246)]:bar("bench-leg-"+tag,"bench","shade","bench-beech",(x,.02,z),(x,.454,z),.019)
    box("cushion","bench","cherry","bench-vinyl",.49,.47,0,.16,.036,.298)
    k.publish("Two cream manuals sit over a wood organ cabinet with bass pedals and a red bench cushion.","Zwei helle Manuale sitzen über einem Holzgehäuse mit Basspedalen und rotem Bankpolster.",[["Two manuals and nine pedal groups.","Zwei Manuale und neun Pedalgruppen."],["Seven pedal groups.","Sieben Pedalgruppen."],["Five pedal groups.","Fünf Pedalgruppen."],["Three pedal groups.","Drei Pedalgruppen."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
