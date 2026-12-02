"""🎨 A mango beach ball wears blue cheeks and a cherry button."""
import sys
from objects_board import Board, cos, sin, pi


def build(scale):
    k = Board("🪑️objects/beach-volleyball", scale)
    box, bead, bar, pick = k.box, k.bead, k.bar, k.pick
    bead("mango-core","spin","sunflower","cover-yellow",(0,.107,0),(.106,.107,.106))
    patches=[("panel-8",(.018,.119,.084),(.065,.064,.029)),("panel-11",(-.018,.098,-.084),(.058,.061,.029)),("panel-17",(.082,.117,.012),(.030,.063,.056)),("panel-14",(-.081,.099,-.005),(.029,.064,.058))]
    for i,(bone,c,r) in enumerate(patches[:pick(4,3,2,1)]):
        bead("sea-spot"+str(i),bone,"sky","cover-blue",c,r)
    if scale<=100:
        bead("cherry-valve","panel-5","cherry","bladder-butyl",(.012,.199,.002),(.024,.014,.025))
    if scale==50:
        bead("shine","panel-7","cream","cover-yellow",(.050,.161,.064),(.019,.024,.017))
    k.publish("A mango beach ball wears blue cheeks and a cherry button", "Ein mangogelber Beachball trägt blaue Backen und einen Kirschknopf", [["Four blue patches and two pips","Vier blaue Flecken und zwei Punkte"],["Three blue patches and one pip","Drei blaue Flecken und ein Punkt"],["Two broad patches on a mango globe","Zwei breite Flecken auf einer Mangokugel"],["One blue cheek on a two-colour ball","Eine blaue Backe auf dem zweifarbigen Ball"]])


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
