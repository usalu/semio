"""🎨 A red zigzag web braces two dark chords"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-lattice-girder",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for j,y in enumerate((.165,1.145)):
        box("chord-"+str(j),"girder","shade","steel-painted",5.12,y,0,5.12,.05,.106)
    n=pick(14,12,10,8)
    for j in range(n):
        y0,y1=(.18,1.13) if j%2==0 else (1.13,.18)
        bar("diagonal-"+str(j),"girder","cherry","steel-painted",(.06+j*10.12/n,y0,0),(.06+(j+1)*10.12/n,y1,0),.052)
    for j,x in enumerate((1.12,9.12)):
        box("foot-"+str(j),"bearer-"+("a" if not j else "b"),"sunflower","softwood-weathered",x,.058,0,.15,.058,.49)
    for i,x in enumerate((2.6,7.64)):
        for s,side in ((1,"l"),(-1,"r")):
            bar("prop-"+str(i)+side,"prop-"+str(i+1)+side,"cream","softwood-weathered",(x,.035,s*.83),(x,.78,s*.12),.036)
    for b,x in (("sling-a",3.62),("sling-b",6.62)):
        bar(b+"-rope",b,"sky","polyester",(x,1.135,-.045),(x+2.38,1.135,-.045),.025)
    k.publish("A red zigzag web braces two dark chords","Ein rotes Zickzackgitter verbindet zwei dunkle Gurte",[["14 web diagonals.","14 Diagonalen."],["12 web diagonals.","12 Diagonalen."],["10 web diagonals.","10 Diagonalen."],["8 web diagonals.","8 Diagonalen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
