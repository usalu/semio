"""🎨 A butter lintel bridges cherry masonry"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/masonry-wall-with-lintel",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,(x,hx) in enumerate(((.37,.37),(2.62,.38))):
        box("pier-"+str(i),"wall","cherry","brick",x,1.375,-.025,hx,1.375,.245)
    box("under-window","wall","cherry","brick",1.49,.407,-.025,.75,.407,.245)
    box("stool","sill","cream","concrete",1.49,.843,-.025,.80,.028,.248)
    box("header","lintel","sunflower","concrete",1.49,2.34,-.025,.87,.10,.245)
    box("upper-work","wall","cherry","brick",1.49,2.595,-.025,.75,.155,.245)
    n=pick(10,8,6,3)
    for j in range(1,n):
        y=2.75*j/n
        for i,(x,hx) in enumerate(((.37,.36),(2.62,.37))):
            box("joint-"+str(i)+"-"+str(j),"wall","cream","mortar",x,y,.220,hx,.009,.005)
    k.publish("A butter lintel bridges cherry masonry","Ein buttergelber Sturz überspannt kirschrotes Mauerwerk",[["10 pier courses.","10 Pfeilerschichten."],["8 pier courses.","8 Pfeilerschichten."],["6 pier courses.","6 Pfeilerschichten."],["3 pier courses.","3 Pfeilerschichten."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
