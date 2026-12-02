"""🎨 Granite treads wait beside three foundation risers"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-stone-steps",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,x in enumerate((.15,.96)):
        box("bearer-"+str(i),"bearers","sunflower","softwood",x,.05,0,.102,.05,.61)
    for i in range(5):
        x=.20+.40*(i%3)
        y=.173 if i<3 else .405
        box("tread-"+str(i),"step-"+str(i+1),"cream" if i%2 else "shade","granite",x,y,0,.187,.075,.58)
    for i in range(3):
        box("foundation-"+str(i),"foundation","shade","foundation-concrete",1.81+i*.506,.087+.084*i,0,.253,.087+.084*i,.59)
    bar("clamp-leg","clamp","cherry","clamp-steel",(.57,.48,.42),(.57,1.18,.42),.031)
    n=pick(5,4,3,2)
    for j in range(n):
        bead("mortar-"+str(j),"step-4","sunflower","old-mortar",(.061+.062*j,.409,.58),(.022,.015,.006))
    k.publish("Granite treads wait beside three foundation risers","Granitstufen liegen neben drei Fundamentabsätzen",[["5 mortar flecks.","5 Mörtelreste."],["4 mortar flecks.","4 Mörtelreste."],["3 mortar flecks.","3 Mörtelreste."],["2 mortar flecks.","2 Mörtelreste."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
