"""🎨 Blue corrugations ride on four timber sleepers"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-trapezoidal-sheet-stack",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,x in enumerate((.85,2.50,3.40,5.05)):
        box("skid-"+str(i),"bearer-"+str(i+1),"sunflower","softwood-weathered",x,.049,0,.128,.049,.60)
    box("pack","bundle","shade","galvanised-steel-weathered",3,.137,0,3,.038,.52)
    n=pick(8,6,5,4)
    for j in range(n):
        z=-.51+(j+.50)*1.02/n
        box("crest-"+str(j),"sheet-30","sky","galvanised-steel-weathered",3,.191,z,3,.032,.24/n)
    for i,x in enumerate((1.49,4.51)):
        box("tie-"+str(i),"lashing","cherry","polyester-strapping",x,.163,0,.033,.07,.533)
        b="sling-leg-"+("a" if not i else "b")
        bar("sling-"+str(i),b,"cream","polyester-round-sling",k.world(b,(0,0,0)),k.world(b,(0.738,0,0)),.015)
    k.publish("Blue corrugations ride on four timber sleepers","Blaue Wellprofile ruhen auf vier Holzschwellen",[["8 sheet crests.","8 Profilrippen."],["6 sheet crests.","6 Profilrippen."],["5 sheet crests.","5 Profilrippen."],["4 sheet crests.","4 Profilrippen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
