"""🎨 Two blue belts gather upright paving stones"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-paving-slab-pallet",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("deck","pallet","sunflower","pallet-timber",.60,.111,0,.60,.033,.4)
    for j,z in enumerate((-.31,0,.31)):
        box("skid-"+str(j),"pallet","shade","pallet-timber",.6,.039,z,.596,.039,.061)
    n=pick(10,8,6,4)
    for i,(b,x) in enumerate((("pack-rear",.027),("pack-front",.626))):
        for j in range(n):
            live=("slab-r" if not i else "slab-f")+str(j+1)
            bone=live if j<3 else b
            box("stone-"+str(i)+"-"+str(j),bone,"cream" if j%3 else "shade","concrete-slab",x+(j+.5)*.546/n,.391,0,.258/n,.247,.317)
        box("belt-"+str(i),"band-"+("front" if i else "rear"),"sky","pet-strap",x+.272,.423,0,.274,.021,.325)
    k.publish("Two blue belts gather upright paving stones","Zwei blaue Gurte bündeln stehende Gehwegplatten",[["10 slabs per pack.","10 Platten je Paket."],["8 slabs per pack.","8 Platten je Paket."],["6 slabs per pack.","6 Platten je Paket."],["4 slabs per pack.","4 Platten je Paket."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
