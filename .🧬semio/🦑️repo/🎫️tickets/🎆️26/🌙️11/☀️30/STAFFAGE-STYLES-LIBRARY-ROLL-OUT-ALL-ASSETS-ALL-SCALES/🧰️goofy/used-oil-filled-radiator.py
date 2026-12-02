"""🎨 A row of warm cream radiator fins ends in a blue control case with a cherry replacement dial."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/used-oil-filled-radiator",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("pad","blanket","shade","felt-pad",0,.006,0,.225,.006,.3)
    count=pick(9,7,5,4)
    for j in range(count):
        z=-.121+.322*j/(count-1)
        k.egg("fin-"+str(j),"fins","cream","enamelled-steel","y",[(.102,0,.073,.009),(.14,0,.103,.015),(.567,0,.108,.015),(.624,0,.095,.013),(.648,0,.066,.009)],exponent=4,cz=z)
    for y in [.161,.586]:bar("manifold-"+str(round(y*100)),"fins","shade","enamelled-steel",(0,y,-.132),(0,y,.212),.029)
    box("controls","housing","sky","housing-plastic",0,.361,-.170,.096,.249,.043)
    bead("dial","knob","cherry","knob-plastic",(0,.548,-.216),(.031,.029,.009))
    for j,z in enumerate([-.121,.158]):
        bar("foot-"+str(j),"feet","shade","painted-steel",(-.113,.079,z),(.113,.079,z),.015)
        for tag,x in [("n",-.104),("f",.104)]:bead("caster-"+tag+str(j),"castors","shade" if j==0 and tag=="n" else "ink","castor-rubber",(x,.04,z),(.030,.03,.021))
    bar("cord","housing","ink","pvc-cord",(-.064,.27,-.215),(.067,.234,-.215),.009)
    k.publish("A row of warm cream radiator fins ends in a blue control case with a cherry replacement dial.","Eine Reihe warmer heller Heizrippen endet in einem blauen Bediengehäuse mit rotem Ersatzregler.",[["Nine fins.","Neun Rippen."],["Seven fins.","Sieben Rippen."],["Five fins.","Fünf Rippen."],["Four fins.","Vier Rippen."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
