"""🎨 A fluted iron spindle rests on timber saddles"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-cast-iron-column",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    bar("shaft","column","shade","cast-iron-painted",(.19,.22,0),(3.16,.22,0),.11,.095)
    for i,(b,x,w) in enumerate((("column-base",.05,.05),("column-capital",3.33,.07))):
        box("flange-"+str(i),b,"cherry","cast-iron-rusted",x,.218,0,w,.17,.17)
        bead("bell-"+str(i),b,"ink","cast-iron-painted",(.156 if i==0 else 3.21,.22,0),(.11,.155,.155))
    for b,x in (("a",.55),("b",2.85)):
        box("saddle-"+b,"cradle-"+b,"sunflower","softwood",x,.055,0,.105,.055,.35)
        box("band-"+b,"sling-"+b,"sky","polyester-sling",.88 if b=="a" else 2.52,.222,0,.034,.116,.115)
    n=pick(6,5,4,3)
    for j in range(n):
        ang=2*pi*j/n
        bar("reed-"+str(j),"column","cream","cast-iron-painted",(.31,.22+.10*cos(ang),.10*sin(ang)),(3.045,.22+.087*cos(ang),.087*sin(ang)),.009)
    k.publish("A fluted iron spindle rests on timber saddles","Eine kannelierte Eisenspindel ruht auf Holzböcken",[["6 cast ribs.","6 Gussrippen."],["5 cast ribs.","5 Gussrippen."],["4 cast ribs.","4 Gussrippen."],["3 cast ribs.","3 Gussrippen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
