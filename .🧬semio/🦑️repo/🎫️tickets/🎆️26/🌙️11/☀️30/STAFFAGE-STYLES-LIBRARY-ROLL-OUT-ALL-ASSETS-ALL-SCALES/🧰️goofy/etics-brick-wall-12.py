"""🎨 A cherry brick core wears a slim wool coat"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/etics-brick-wall-12",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("inner-skim","root","cream","lime-plaster",.008,.5,0,.008,.5,.5)
    box("wall","root","cherry","solid-brick",.204,.5,0,.188,.5,.5)
    box("wool","root","sunflower","mineral-wool",.453,.5,0,.061,.5,.5)
    box("render","root","cream","mineral-render",.522,.5,0,.008,.5,.50)
    n=pick(6,5,4,2)
    for j in range(1,n):
        box("bed-"+str(j),"root","shade","masonry-mortar",.203,j/n,0,.187,.008,.501)
        if scale<=100:
            box("joint-"+str(j),"root","shade","masonry-mortar",.203,(j-.5)/n,.17*(-1)**j,.188,.48/n,.012)
    if scale<=200:
        bead("anchor","root","sky","etics-anchor",(.519,.58,.24),(.014,.032,.032))
    k.publish("A cherry brick core wears a slim wool coat","Ein kirschroter Ziegelkern trägt einen schmalen Wollmantel",[["6 brick courses.","6 Ziegelschichten."],["5 brick courses.","5 Ziegelschichten."],["4 brick courses.","4 Ziegelschichten."],["2 brick courses.","2 Ziegelschichten."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
