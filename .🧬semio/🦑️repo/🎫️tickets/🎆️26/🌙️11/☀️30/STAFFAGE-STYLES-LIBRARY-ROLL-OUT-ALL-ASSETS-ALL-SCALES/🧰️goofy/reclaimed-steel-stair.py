"""🎨 A sunny railing runs over cherry steel stringers"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-steel-stair",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for j,(b,z) in enumerate((("stringer-l",.42),("stringer-r",-.42))):
        box("stringer-"+str(j),b,"cherry","steel-stringer",2.414,.212,z,2.43,.094,.035)
    for j,x in enumerate((.92,3.68)):
        box("skid-"+str(j),"bearer-"+("low" if j==0 else "high"),"cream","bearer-softwood",x,.056,0,.119,.056,.55)
    n=pick(14,12,10,8)
    for j in range(n):
        box("tread-"+str(j),"flight","shade","chequer-steel",.045+(j+.50)*4.75/n,.285,0,2.12/n,.033,.423)
    for j,x in enumerate((.2,1.66,3.16,4.72)):
        bar("post-"+str(j),"handrail","sunflower","handrail-yellow",(x,.24,.473),(x+.09,1.09,.473),.029)
    bar("rail","handrail","sunflower","handrail-yellow",(.27,1.092,.473),(4.83,1.092,.473),.03)
    for b in ("sling-lb","sling-lt","sling-rb","sling-rt"):
        x,y,z=k.frame(b)[0]
        bar(b+"-leg",b,"sky","chain-steel",(x,y,z),(x+.9,y,z),.016)
    k.publish("A sunny railing runs over cherry steel stringers","Ein sonnengelbes Geländer begleitet kirschrote Stahlwangen",[["14 treads.","14 Tritte."],["12 treads.","12 Tritte."],["10 treads.","10 Tritte."],["8 treads.","8 Tritte."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
