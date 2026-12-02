"""🎨 Three blue oil tanks sit beneath a copper header"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/used-steel-oil-storage-tanks",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,x in enumerate((.27,1.27)):
        box("bearer-"+str(i),"bearer-"+("a" if not i else "b"),"sunflower","spruce-weathered",x,.051,0,.117,.051,1.25)
    for j,z in enumerate((.81,0,-.81)):
        b="tank-"+str(j+1)
        k.egg("shell-"+str(j),b,"sky","steel-jacket","x",[(.06,.62,.40,.265),(.16,.62,.51,.363),(1.39,.62,.51,.363),(1.53,.62,.40,.265)],4,cz=z)
        bead("cap-"+str(j),b,"cherry","pe-cap",(.35,1.149,z),(.070,.053,.070))
    for j,z in enumerate((.81,0,-.81)):
        bar("branch-"+str(j),"lines","cherry","copper-oxidised",(1.48,.508,z),(1.713,.508,z),.029)
    bar("header","lines","cherry","copper-oxidised",(1.713,.508,-.81),(1.713,.508,.81),.037)
    n=pick(5,4,3,2)
    for j in range(n):
        x=.25+.99*j/(n-1)
        box("seam-"+str(j),"tank-1","cream","steel-jacket",x,.62,1.171,.015,.327,.005)
    k.publish("Three blue oil tanks sit beneath a copper header","Drei blaue Öltanks liegen unter einer kupfernen Sammelleitung",[["5 jacket seams.","5 Mantelnähte."],["4 jacket seams.","4 Mantelnähte."],["3 jacket seams.","3 Mantelnähte."],["2 jacket seams.","2 Mantelnähte."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
