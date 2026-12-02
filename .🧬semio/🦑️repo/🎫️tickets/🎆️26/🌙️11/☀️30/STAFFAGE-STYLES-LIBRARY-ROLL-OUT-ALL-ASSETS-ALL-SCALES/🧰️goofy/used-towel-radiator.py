"""🎨 A cherry towel ladder stands on yellow transport feet"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/used-towel-radiator",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for j,z in enumerate((-.31,.31)):
        box("foot-"+str(j),"rack","sunflower","softwood",0,.052,z,.45,.052,.095)
        bar("brace-"+str(j),"rack","shade","painted-steel",(-.34,.091,z),(.22,.70,z),.027)
    for j,z in enumerate((-.275,.275)):
        bar("riser-"+str(j),"radiator","cherry","chrome-steel",(.24,.194,z),(.24,1.302,z),.030)
    n=pick(13,10,7,5)
    for j in range(n):
        y=.267+j*.963/(n-1)
        bar("towel-rail-"+str(j),"rails","cream","chrome-steel",(.24,y,-.273),(.24,y,.273),.022)
    bead("valve","radiator","sky","abs-plastic",(.24,.167,-.274),(.043,.047,.042))
    k.publish("A cherry towel ladder stands on yellow transport feet","Ein kirschroter Handtuchheizkörper steht auf gelben Transportfüßen",[["13 towel rails.","13 Handtuchrohre."],["10 towel rails.","10 Handtuchrohre."],["7 towel rails.","7 Handtuchrohre."],["5 towel rails.","5 Handtuchrohre."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
