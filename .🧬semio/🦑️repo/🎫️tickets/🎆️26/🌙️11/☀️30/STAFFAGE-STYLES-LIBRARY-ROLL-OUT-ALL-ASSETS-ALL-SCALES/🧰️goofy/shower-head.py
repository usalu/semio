"""🎨 A cherry handheld shower rests on a cream rail above a hanging black hose loop."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/shower-head",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    bar("riser","rail","cream","chrome",(.029,.086,0),(.029,.748,0),.012)
    for tag,y in [("lower",.086),("upper",.748)]:bar("wall-"+tag,"rail","shade","chrome",(.014,y,0),(.047,y,0),.014)
    bead("elbow","elbow","shade","chrome",(.029,.04,-.102),(.028,.029,.03))
    bar("lever","lever","cherry","abs-chrome",(.043,.047,-.103),(.077,.059,-.106),.009)
    bar("clamp","holder","sky","abs-chrome",(.031,.622,0),(.094,.628,0),.024)
    bar("handle","shower","cherry","abs-chrome",(.091,.585,0),(.175,.776,0),.022,.027)
    bead("spray-head","head","cream","abs-chrome",(.179,.785,0),(.040,.054,.055))
    bead("spray-face","head","sky","rubber-nozzle",(.207,.788,0),(.013,.041,.046))
    for j in range(pick(7,5,3,2)):
        a=2*pi*j/pick(7,5,3,2)
        bead("jet-"+str(j),"head","shade","rubber-nozzle",(.218,.788+.026*cos(a),.030*sin(a)),(.003,.004,.004))
    pts=[(.094,.592,0),(.107,.348,-.012),(.136,.076,-.049),(.155,-.173,-.070),(.137,-.267,-.094),(.103,-.290,-.111),(.071,-.26,-.119),(.04,-.13,-.111),(.032,.039,-.106)]
    for j,(p,q) in enumerate(zip(pts,pts[1:])):bar("hose-"+str(j),"hose","ink","epdm-hose",p,q,pick(.0065,.007,.008,.009))
    k.publish("A cherry handheld shower rests on a cream rail above a hanging black hose loop.","Eine rote Handbrause ruht auf einer hellen Stange über einer hängenden schwarzen Schlauchschlaufe.",[["Seven nozzle marks and a hanging hose.","Sieben Düsenmarken und ein hängender Schlauch."],["Five nozzle marks.","Fünf Düsenmarken."],["Three marks.","Drei Marken."],["Two marks and a thicker hose.","Zwei Marken und ein dickerer Schlauch."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
