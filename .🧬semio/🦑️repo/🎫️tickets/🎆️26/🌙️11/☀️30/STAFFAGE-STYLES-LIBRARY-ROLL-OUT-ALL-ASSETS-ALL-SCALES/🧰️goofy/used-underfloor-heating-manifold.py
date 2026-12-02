"""🎨 Two coloured headers sit in a flat manifold cabinet"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/used-underfloor-heating-manifold",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("crate","crate","sunflower","spruce-crate",.426,.046,0,.426,.046,.465)
    box("back","cabinet","cream","cabinet-steel",.434,.111,0,.363,.018,.381)
    for j,z in enumerate((-.365,.365)):
        box("rim-"+str(j),"cabinet","shade","cabinet-steel",.435,.168,z,.364,.047,.015)
    for j,x in enumerate((.33,.55)):
        bar("header-"+str(j),"manifold","cherry" if not j else "sky","stainless-steel",(x,.193,-.290),(x,.193,.290),.030)
    n=pick(8,6,5,4)
    for j in range(n):
        z=-.25+.50*j/(n-1)
        bar("loop-"+str(j),"manifold","sunflower","brass-nickel",(.332,.20,z),(.550,.20,z),.014)
        bead("meter-"+str(j),"manifold","cream","psu-clear",(.332,.235,z),(.021,.027,.021))
    k.publish("Two coloured headers sit in a flat manifold cabinet","Zwei farbige Verteilerbalken liegen in einem flachen Schrank",[["8 flow meters.","8 Durchflussmesser."],["6 flow meters.","6 Durchflussmesser."],["5 flow meters.","5 Durchflussmesser."],["4 flow meters.","4 Durchflussmesser."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
