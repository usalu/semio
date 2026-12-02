"""🎨 A brass expansion valve wears a blue diaphragm cap"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🏗️machinery/expansion-valve",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    k.pen=pick(.035,.025,.02,.02)
    bead("valve","body","sunflower","brass",(0,.064,0),(.034,.031,.023))
    bar("inlet","body","cherry","copper",(.022,.064,0),(.075,.064,0),.007)
    bar("drop","body","cherry","copper",(0,.007,0),(0,.050,0),.007)
    bead("head","head","sky","stainless-steel",(0,.105,0),(.032,.016,.029))
    bar("bulb","bulb","cherry","copper",(-.106,.069,.021),(-.052,.069,.021),.008)
    bar("capillary","bulb","sunflower","copper",(-.06,.075,.020),(-.014,.102,.018),.003)
    n=pick(4,3,2,1)
    for j in range(n):
        bead("nut-"+str(j),"body","shade","brass",(.034+j*.006,.064,0),(.003,.010,.010))
    k.publish("A brass expansion valve wears a blue diaphragm cap","Ein goldenes Expansionsventil trägt eine blaue Membrankappe",[["4 union ridges.","4 Verschraubungsrippen."],["3 union ridges.","3 Verschraubungsrippen."],["2 union ridges.","2 Verschraubungsrippen."],["1 union ridges.","1 Verschraubungsrippen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
