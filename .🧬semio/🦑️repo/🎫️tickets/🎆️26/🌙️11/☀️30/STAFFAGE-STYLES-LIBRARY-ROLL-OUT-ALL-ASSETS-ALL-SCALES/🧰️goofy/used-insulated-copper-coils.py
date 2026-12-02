"""🎨 A dark spiral ends in an exposed copper tip"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/used-insulated-copper-coils",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("pallet","pallet","sunflower","pallet-spruce",.40,.061,0,.40,.061,.30)
    step=pick(1,1,1,2)
    for j in range(0,39,step):
        b="seg-"+str(j).zfill(2)
        start=k.frame(b)[0]
        end=k.frame("seg-"+str(j+step).zfill(2))[0] if j+step<39 else k.world(b,(.105,0,0))
        bar("coil-"+str(j),b,"cherry" if j+step>=39 else "shade","copper-tube" if j+step>=39 else "elastomer-foam",start,end,pick(.019,.021,.023,.025) if j+step<39 else .013)
    k.publish("A dark spiral ends in an exposed copper tip","Eine dunkle Spirale endet an einer blanken Kupferspitze",[["39 spiral strokes.","39 Spiralsegmente."],["39 spiral strokes.","39 Spiralsegmente."],["39 spiral strokes.","39 Spiralsegmente."],["20 spiral strokes.","20 Spiralsegmente."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
