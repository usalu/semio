"""🎨 A cherry guard rises on four pairs of blue scissors"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🏗️machinery/scissor-lift",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("base","chassis","sunflower","chassis-paint",0,.279,0,.898,.157,.381)
    for i,(b,x) in enumerate((("wheel-f",.66),("wheel-r",-.66))):
        for j,z in enumerate((-.333,.333)):
            k.own_wheel("tire-"+str(i)+str(j),b,"ink","rubber",(0,0,z),pick(.1525,.1565,.1525,.1525),.066)
    for j in range(1,5):
        for prefix,z in (("a",.223),("b",.264)):
            b=prefix+str(j)
            for side in (-1,1):
                bar("cross-"+b+("l" if side<0 else "r"),b,"sky","scissor-steel",k.world(b,(0,0,side*z)),k.world(b,(1.455,0,side*z)),.032)
    box("platform","platform","sunflower","deck-steel",0,.939,0,.915,.046,.404)
    n=pick(5,4,3,2)
    for i,z in enumerate((-.373,.373)):
        for j in range(n):
            x=-.85+1.70*j/(n-1)
            bar("post-"+str(i)+str(j),"platform","cherry","rail-steel",(x,.977,z),(x,2.079,z),.022)
        bar("top-"+str(i),"platform","cherry","rail-steel",(-.862,2.083,z),(.862,2.083,z),.025)
        bar("mid-"+str(i),"platform","shade","rail-steel",(-.862,1.52,z),(.862,1.52,z),.017)
    for j,x in enumerate((-.858,.858)):
        bar("end-"+str(j),"platform","cherry","rail-steel",(x,2.082,-.37),(x,2.082,.37),.023)
    k.publish("A cherry guard rises on four pairs of blue scissors","Ein kirschroter Schutzkorb steigt auf vier blauen Scherenpaaren",[["5 guard posts per side.","5 Geländerpfosten je Seite."],["4 guard posts per side.","4 Geländerpfosten je Seite."],["3 guard posts per side.","3 Geländerpfosten je Seite."],["2 guard posts per side.","2 Geländerpfosten je Seite."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
