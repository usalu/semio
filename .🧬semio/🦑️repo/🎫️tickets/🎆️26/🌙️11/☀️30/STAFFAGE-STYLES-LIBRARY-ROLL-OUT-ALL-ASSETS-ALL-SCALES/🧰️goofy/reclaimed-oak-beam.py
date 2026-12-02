"""🎨 A weathered oak beam reveals a honey end cut"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-oak-beam",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("oak","beam","sunflower","oak-weathered",2.60,.218,0,2.60,.118,.121)
    for j,x in enumerate((1.05,4.15)):
        box("timber-"+str(j),"bearer-"+("left" if not j else "right"),"shade","softwood",x,.05,0,.125,.05,.3)
    box("endgrain","beam","cream","oak-fresh",5.193,.218,0,.008,.117,.12)
    n=pick(5,4,3,2)
    for j in range(n):
        x=.39+j*.91
        bead("knot-"+str(j),"beam","shade","oak-weathered",(x,.196+.045*(j%2),.121),(.080+.02*(j%2),.019,.005))
    k.publish("A weathered oak beam reveals a honey end cut","Ein alter Eichenbalken zeigt einen honigfarbenen Anschnitt",[["5 visible knots.","5 sichtbare Aststellen."],["4 visible knots.","4 sichtbare Aststellen."],["3 visible knots.","3 sichtbare Aststellen."],["2 visible knots.","2 sichtbare Aststellen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
