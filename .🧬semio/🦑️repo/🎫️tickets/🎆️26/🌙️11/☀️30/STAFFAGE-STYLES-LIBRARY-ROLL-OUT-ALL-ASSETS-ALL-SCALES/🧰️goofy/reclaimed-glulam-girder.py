"""🎨 A long honey girder sits in red end shoes"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-glulam-girder",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for j,x in enumerate((1,6,11)):
        box("bearer-"+str(j),"bearer-"+str(j+1),"shade","softwood-bearer",x,.075,0,.172,.075,.50)
    n=pick(9,7,5,3)
    for j in range(n):
        box("bond-"+str(j),"girder","sunflower" if j%3 else "cream","glulam-weathered",6,.15+(j+.5)*.99/n,0,5.97,.497*.99/n,.141)
    for j,x in enumerate((.065,11.935)):
        box("shoe-"+str(j),"shoe" if not j else "girder","cherry","steel-primed",x,.61,0,.065,.45,.16)
    for j,(b,x) in enumerate((("choker-a",2.77),("choker-b",8.77))):
        box("belt-"+str(j),b,"sky","polyester-sling",x,.65,0,.052,.505,.15)
    k.publish("A long honey girder sits in red end shoes","Ein langer honigfarbener Träger liegt in roten Endschuhen",[["9 laminations.","9 Lamellen."],["7 laminations.","7 Lamellen."],["5 laminations.","5 Lamellen."],["3 laminations.","3 Lamellen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
