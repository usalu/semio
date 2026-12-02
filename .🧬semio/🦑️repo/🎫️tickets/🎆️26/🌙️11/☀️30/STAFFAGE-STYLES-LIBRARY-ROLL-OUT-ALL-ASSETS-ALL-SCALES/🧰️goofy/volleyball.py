"""🎨 A blue gym ball spins under a butter-yellow cap."""
import sys
from objects_board import Board, cos, sin, pi


def build(scale):
    k = Board("🪑️objects/volleyball", scale)
    box, bead, bar, pick = k.box, k.bead, k.bar, k.pick
    bead("blue-ball","spin","sky","cover-blue",(0,.105,0),(.105,.105,.105))
    bead("butter-cap","panel-8","sunflower","cover-yellow",(.006,.176,0),(.072,.037,.075))
    for i,(bone,c,r) in enumerate([("panel-2",(-.069,.132,.051),(.040,.050,.037)),("panel-5",(.010,.102,-.087),(.054,.050,.025)),("panel-7",(.081,.109,.030),(.030,.053,.041))][:pick(3,3,2,0)]):
        bead("petal"+str(i),bone,"cream" if i==1 else "sunflower","cover-yellow",c,r)
    if scale==50:
        bead("valve","panel-3","ink","bladder-butyl",(-.085,.087,-.045),(.013,.015,.013))
    k.publish("A blue gym ball spins under a butter-yellow cap", "Ein blauer Hallenball dreht sich unter einer buttergelben Kappe", [["A yellow cap, three petals and a valve","Eine gelbe Kappe, drei Blütenblätter und ein Ventil"],["A yellow cap and three broad petals","Eine gelbe Kappe und drei breite Blätter"],["A cap and two yellow petals","Kappe und zwei gelbe Blätter"],["One butter cap over a blue cushion","Eine Butterkappe über dem blauen Kissen"]])


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
