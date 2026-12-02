"""🎨 A red boiler door fronts a ribbed iron block"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/used-cast-iron-sectional-boiler",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,x in enumerate((.15,.78)):
        box("bearer-"+str(i),"bearers","sunflower","softwood",x,.05,0,.078,.05,.31)
    n=pick(8,6,5,4)
    for j in range(n):
        box("casting-"+str(j),"boiler","shade","cast-iron",.15+(j+.50)*.69/n,.515,0,.325/n,.404,.269)
    box("fire-door","boiler","cherry","painted-steel",.075,.51,0,.077,.32,.231)
    bead("latch","boiler","sunflower","brass",(-.009,.533,.113),(.021,.034,.033))
    bar("flue","boiler","ink","flue-steel",(.84,.775,0),(.909,.982,0),.067)
    k.publish("A red boiler door fronts a ribbed iron block","Eine rote Kesseltür sitzt vor einem gerippten Gussblock",[["8 iron sections.","8 Gussglieder."],["6 iron sections.","6 Gussglieder."],["5 iron sections.","5 Gussglieder."],["4 iron sections.","4 Gussglieder."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
