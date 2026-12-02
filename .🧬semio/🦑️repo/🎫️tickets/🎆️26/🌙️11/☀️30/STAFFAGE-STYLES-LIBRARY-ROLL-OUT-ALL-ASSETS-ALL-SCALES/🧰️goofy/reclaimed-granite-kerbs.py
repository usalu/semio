"""🎨 Cream granite kerbs hang under a cherry lifting clamp"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-granite-kerbs",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("bed","bed","shade","bed-concrete",.675,.055,.71,1.625,.055,.224)
    for j,x in enumerate((.17,.83)):
        box("skid-"+str(j),"bearers","sunflower","softwood",x,.049,-.46,.079,.049,.46)
    for j in range(8):
        z=-.76+.2*(j%4)
        y=.25 if j<4 else .60
        box("stone-"+str(j),"kerb-"+str(j+1),"cream" if j%3 else "shade","granite",.5,y,z,.50,.15,.091)
    for j,(b,z) in enumerate((("clamp-arm-a",-.85),("clamp-arm-b",-.67))):
        bar("jaw-"+str(j),b,"cherry","clamp-steel",(.5,.71,z),(.5,1.26,-.76),.027)
    bar("line","sling","ink","clamp-steel",(.5,1.27,-.76),(.5,1.986,-.76),.021)
    n=pick(5,4,3,2)
    for j in range(n):
        bead("chip-"+str(j),"kerb-5","sunflower","old-mortar",(.12+.76*j/n,.616,-.853),(.034,.026,.008))
    k.publish("Cream granite kerbs hang under a cherry lifting clamp","Helle Granitborde liegen unter einer kirschroten Hebeklemme",[["5 mortar chips.","5 Mörtelreste."],["4 mortar chips.","4 Mörtelreste."],["3 mortar chips.","3 Mörtelreste."],["2 mortar chips.","2 Mörtelreste."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
