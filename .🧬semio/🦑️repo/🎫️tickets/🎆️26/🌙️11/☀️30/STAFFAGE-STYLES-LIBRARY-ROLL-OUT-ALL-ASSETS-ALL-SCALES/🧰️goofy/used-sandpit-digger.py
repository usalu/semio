"""🎨 A red hand digger works in a larch-framed yellow sandpit."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🪑️objects/used-sandpit-digger",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("sand","sand","sunflower","play-sand",0,.084,0,1.91,.039,1.91)
    for j,v in enumerate([-1.90,1.90]):
        box("end-"+str(j),"frame","shade","larch-weathered",v,.124,0,.10,.123,2)
        box("side-"+str(j),"frame","cream" if j else "shade","larch-fresh" if j else "larch-weathered",0,.129,v,1.82,.128,.10)
    bar("mast","post","cream","steel-galvanised-weathered",(-.55,.064,0),(-.55,.50,0),.058)
    bar("chassis","beam","cherry","steel-painted",(-.95,.54,0),(-.395,.603,0),.048)
    box("seat","turret","ink","hdpe-board",-.83,.605,0,.116,.032,.138)
    bar("boom","boom","cherry","steel-painted",(-.43,.61,0),(.11,.83,.05),.046)
    bar("dipper","dipper","sky","steel-painted",(.11,.83,.05),(.37,.27,.05),.044)
    bead("scoop","bucket","shade","steel-worn",(.436,.242,.05),(.127,.087,.134))
    for j,z in enumerate([-.1,.1]):
        bar("lever-"+str(j),"lever-"+("boom" if j else "dipper"),"ink","steel-worn",(-.63,.603,z),(-.541,.881,z),.025)
    bead("pail","sand","sky","polypropylene-toy",(.99,.201,.85),(.127,.082,.127))
    for j in range(pick(5,4,3,2)):bead("sand-clod-"+str(j),"sand","shade","play-sand",(.48+j*.086,.125,.29+.022*(j%2)),(.041,.009,.034))
    k.publish("A red hand digger works in a larch-framed yellow sandpit.","Ein roter Handbagger steht im gelben Sand eines Lärchenrahmens.",[["Five sand clods.","Fünf Sandbrocken."],["Four clods.","Vier Brocken."],["Three clods.","Drei Brocken."],["Two clods flank the scoop.","Zwei Brocken neben der Schaufel."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
