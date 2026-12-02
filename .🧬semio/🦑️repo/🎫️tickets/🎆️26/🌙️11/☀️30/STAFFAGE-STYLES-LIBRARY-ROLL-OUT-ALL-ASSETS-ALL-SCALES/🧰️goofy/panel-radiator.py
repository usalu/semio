"""🎨 A cherry thermostat caps a fluted cream panel"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/panel-radiator",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("panel","radiator","cream","painted-steel",.082,.400,0,.047,.30,.497)
    for j,z in enumerate((-.404,.404)):
        box("foot-"+str(j),"radiator","shade","painted-steel",.046,.059,z,.043,.059,.028)
    n=pick(13,9,6,3)
    for j in range(n):
        z=-.45+.90*(j+.5)/n
        box("flute-"+str(j),"radiator","sunflower","painted-steel",.128,.394,z,.007,.255,.014)
    bar("tap","radiator","shade","brass",(.09,.646,-.487),(.09,.646,-.543),.027)
    bead("dial","valve-head","cherry","abs-plastic",(.09,.646,-.556),(.039,.042,.041))
    k.publish("A cherry thermostat caps a fluted cream panel","Ein kirschroter Thermostat sitzt auf dem gerippten Heizkörper",[["13 pressed flutes.","13 gepresste Rippen."],["9 pressed flutes.","9 gepresste Rippen."],["6 pressed flutes.","6 gepresste Rippen."],["3 pressed flutes.","3 gepresste Rippen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
