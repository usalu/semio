"""🎨 A blue lifting sack cups granite cobbles"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-cobblestone-bag",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("pallet","pallet","sunflower","pallet-softwood",.60,.07,0,.6,.07,.45)
    k.egg("sack","bag","sky","pp-fabric","y",[(.14,.6,.43,.39),(.26,.6,.50,.475),(.78,.59,.53,.487),(1.035,.60,.46,.445)],4)
    for b in ("loop-front-right","loop-back-right","loop-front-left","loop-back-left"):
        x,y,z=k.frame(b)[0]
        for j,d in enumerate((-.073,.073)):
            bar(b+"-"+str(j),b,"cherry","pp-webbing",(x+d,1.02,z*.91),(x,1.305,z*.90),.021)
    n=pick(9,7,5,3)
    for j in range(n):
        angle=2*pi*j/n
        bead("cobble-"+str(j),"bag","shade" if j%2 else "cream","granite",(.6+.31*cos(angle),1.041,.28*sin(angle)),(.132,.065,.11))
    bead("center","bag","shade","granite",(.59,1.07,0),(.18,.088,.15))
    k.publish("A blue lifting sack cups granite cobbles","Ein blauer Hebesack umfasst Granitpflaster",[["9 rim cobbles.","9 Randsteine."],["7 rim cobbles.","7 Randsteine."],["5 rim cobbles.","5 Randsteine."],["3 rim cobbles.","3 Randsteine."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
