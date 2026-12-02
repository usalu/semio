"""🎨 Four coloured valve handles line a compact heating station"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/used-district-heating-substation",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("skid","bearers","sunflower","weathered-softwood",.40,.05,0,.4,.05,.30)
    box("backboard","station","cream","coated-steel",.40,.652,.187,.36,.545,.031)
    box("exchanger","station","shade","epp-foam",.4,.709,.072,.149,.27,.078)
    for j,(b,x,y) in enumerate((("lever-p1",.10,.24),("lever-p2",.26,.24),("lever-s2",.56,.46),("lever-s1",.70,.24))):
        bar("riser-"+str(j),"station","sunflower","copper",(x,.16,-.079),(x,.91-.061*(j%2),-.079),.031)
        bar("lever-"+str(j),b,"cherry" if j<2 else "sky","painted-steel",(x,y,-.079),(x+.057,y+.055,-.12),.018)
    n=pick(5,4,3,2)
    for j in range(n):
        box("plate-"+str(j),"station","cream","stainless-steel",.40,.549+.267*j/(n-1),-.012,.121,.011,.014)
    k.publish("Four coloured valve handles line a compact heating station","Vier farbige Ventilhebel stehen vor einer kompakten Wärmestation",[["5 plate edges.","5 Plattenkanten."],["4 plate edges.","4 Plattenkanten."],["3 plate edges.","3 Plattenkanten."],["2 plate edges.","2 Plattenkanten."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
