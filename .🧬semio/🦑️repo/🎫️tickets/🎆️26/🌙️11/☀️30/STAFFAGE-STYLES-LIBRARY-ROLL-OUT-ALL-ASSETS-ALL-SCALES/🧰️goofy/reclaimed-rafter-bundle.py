"""🎨 A rafter bundle shows honey square ends and a loose upper timber"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-rafter-bundle",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for j,x in enumerate((.95,3.55)):
        box("sleeper-"+str(j),"bearer-"+("a" if not j else "b"),"shade","yard-softwood",x,.05,0,.11,.05,.50)
    n=pick(6,5,4,3)
    for j in range(n):
        z=-.37+(j+.5)*.74/n
        for i,y in enumerate((.194,.380)):
            b="rafter" if j==n-1 and i else "bundle"
            box("spar-"+str(i)+"-"+str(j),b,"cream" if (i+j)%3==0 else "sunflower","reclaimed-softwood",2.25,y,z,2.25,.091,.35/n)
    for j,(b,x) in enumerate((("sling-a",1.15),("sling-b",3.35))):
        bar("sling-leg-"+str(j),b,"sky","polyester-sling",k.world(b,(0,0,0)),k.world(b,(2.08,0,0)),.019)
        box("strap-"+str(j),"bundle","cherry","polyester-sling",x,.294,0,.039,.206,.377)
    k.publish("A rafter bundle shows honey square ends and a loose upper timber","Ein Sparrenbund zeigt honigfarbene Stirnseiten und ein loses Oberholz",[["6 rafters per row.","6 Sparren je Lage."],["5 rafters per row.","5 Sparren je Lage."],["4 rafters per row.","4 Sparren je Lage."],["3 rafters per row.","3 Sparren je Lage."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
