"""🎨 Warm brick courses sit between pale plaster skins"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/solid-brick-wall-1960",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("inside","root","cream","lime-plaster",.011,.50,0,.011,.50,.50)
    box("outside","root","cream","mineral-render",.391,.50,0,.009,.50,.50)
    box("mortar","root","shade","masonry-mortar",.202,.50,0,.179,.50,.492)
    n=pick(8,6,4,3)
    for j in range(n):
        m=3 if j%2==0 else 4
        for i in range(m):
            z=-.50+(i+.50)/m
            box("brick-"+str(j)+"-"+str(i),"root","cherry" if (j+i)%4 else "sunflower","solid-brick",.202,(j+.50)/n,z,.178,.465/n,.482/m)
    k.publish("Warm brick courses sit between pale plaster skins","Warme Ziegelschichten liegen zwischen hellen Putzflächen",[["8 bond courses.","8 Mauerwerksschichten."],["6 bond courses.","6 Mauerwerksschichten."],["4 bond courses.","4 Mauerwerksschichten."],["3 bond courses.","3 Mauerwerksschichten."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
