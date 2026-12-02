"""🎨 Terracotta bundles rest on crossed timber battens"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-roof-tile-pallet",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("platform","pallet","sunflower","pallet-timber",.4,.103,0,.4,.037,.60)
    for i,z in enumerate((-.44,.44)):
        box("runner-"+str(i),"pallet","shade","pallet-timber",.40,.035,z,.396,.035,.071)
    n=pick(5,4,3,2)
    for t in range(2):
        for r in range(2):
            for j in range(3):
                b="bundle-t"+str(t+1)+"-r"+str(r)+"-b"+str(j)
                x=.205+r*.392
                z=(j-1)*.363
                for i in range(n):
                    y=.144+t*.18+(i+.5)*.148/n
                    box("tile-"+str(t)+str(r)+str(j)+str(i),b,"cherry" if i%2==0 else "sunflower","clay-weathered",x,y,z,.191,.072/n,.164)
    for j,x in enumerate((.03,.17,.43,.57)):
        box("batten-"+str(j),"batten-"+str(j),"cream","batten-timber",x,.312,0,.021,.012,.558)
    k.publish("Terracotta bundles rest on crossed timber battens","Terrakottapakete ruhen auf gekreuzten Holzlatten",[["5 tile layers per bundle.","5 Ziegellagen je Paket."],["4 tile layers per bundle.","4 Ziegellagen je Paket."],["3 tile layers per bundle.","3 Ziegellagen je Paket."],["2 tile layers per bundle.","2 Ziegellagen je Paket."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
