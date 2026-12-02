"""🎨 A speckled salvage panel leans in a cherry rack"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-concrete-wall-panel",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,x in enumerate((.70,5.20)):
        box("bearer-"+str(i),"bearer-"+("a" if i==0 else "b"),"sunflower","bearer-softwood",x,.10,.342,.17,.10,.845)
        bar("rack-post-"+str(i),"rack","cherry","rack-steel",(x,.14,1.09),(x,2.52,.24),.060)
        bar("rack-stay-"+str(i),"rack","cherry","rack-steel",(x,.145,-.412),(x,2.52,.24),.053)
    box("lower-panel","panel","cream","load-bearing-concrete",3,.59,0,3,.39,.118)
    for j,(x,rx) in enumerate(((.70,.70),(4.48,1.52))):
        box("jamb-"+str(j),"panel","cream","exposed-aggregate-concrete",x,1.86,0,rx,.88,.118)
    box("head","panel","cream","load-bearing-concrete",3,2.925,0,3,.195,.118)
    n=pick(9,6,4,2)
    for j in range(n):
        x=.33+(j+.3)*5.35/n
        bead("aggregate-"+str(j),"panel","shade","exposed-aggregate-concrete",(x,.46+.09*(j%3),-.118),(.09,.036,.009))
    k.publish("A speckled salvage panel leans in a cherry rack","Eine gesprenkelte Wandtafel lehnt im roten Gestell",[["9 aggregate marks.","9 Zuschlagspuren."],["6 aggregate marks.","6 Zuschlagspuren."],["4 aggregate marks.","4 Zuschlagspuren."],["2 aggregate marks.","2 Zuschlagspuren."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
