"""🎨 A flat precast flight shows a sawtooth terrazzo edge"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-precast-stair",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,x in enumerate((.16,2.42)):
        box("support-"+str(i),"bearer-"+("lower" if not i else "upper"),"shade","softwood",x,.055,0,.114,.055,.70)
    box("waist","flight","cream","reinforced-concrete",1.446,.188,0,1.63,.081,.598)
    n=pick(11,10,8,6)
    for j in range(n):
        x=-.177+(j+.5)*3.245/n
        k.egg("tread-"+str(j),"flight","sunflower","terrazzo","x",[(x-1.6/n,.285,.017,.599),(x+1.23/n,.335,.090,.599),(x+1.57/n,.333,.086,.599)],7)
    k.publish("A flat precast flight shows a sawtooth terrazzo edge","Ein liegender Treppenlauf zeigt seine gezahnte Terrazzo-Kante",[["11 terraced ridges.","11 Stufenrippen."],["10 terraced ridges.","10 Stufenrippen."],["8 terraced ridges.","8 Stufenrippen."],["6 terraced ridges.","6 Stufenrippen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
