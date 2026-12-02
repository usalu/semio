"""🎨 A timber crate carries golden parquet beside a steel fork"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-parquet-crate",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("base","pallet","shade","pallet-timber",.64,.12,0,.61,.12,.42)
    box("bundle","stack","sunflower","oak-reclaimed",.64,.463,0,.561,.222,.367)
    for i,z in enumerate((-.396,.396)):
        for j,y in enumerate((.31,.53,.713)):
            box("crate-rail-"+str(i)+"-"+str(j),"crate","cream","softwood-crate",.64,y,z,.609,.043,.023)
    for i,x in enumerate((.057,1.22)):
        for j,z in enumerate((-.38,.38)):
            box("post-"+str(i)+"-"+str(j),"crate","shade","softwood-weathered",x,.499,z,.034,.274,.035)
    for j,z in enumerate((-.265,.265)):
        box("tongue-"+str(j),"forks","shade","steel-fork",1.94,.054,z,.582,.046,.054)
    n=pick(9,7,5,3)
    for j in range(n):
        box("finger-"+str(j),"field","cream" if j%3==0 else "sunflower","oak-reclaimed",.641,.694,-.33+(j+.5)*.66/n,.547,.011,.30/n)
    k.publish("A timber crate carries golden parquet beside a steel fork","Eine Holzkiste trägt goldene Parkettstäbe neben einer Stahlgabel",[["9 parquet fingers.","9 Parkettstäbe."],["7 parquet fingers.","7 Parkettstäbe."],["5 parquet fingers.","5 Parkettstäbe."],["3 parquet fingers.","3 Parkettstäbe."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
