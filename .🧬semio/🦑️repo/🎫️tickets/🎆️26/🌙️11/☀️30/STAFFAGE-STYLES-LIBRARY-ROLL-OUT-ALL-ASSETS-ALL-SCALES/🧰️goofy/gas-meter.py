"""🎨 Two top unions and a cherry test pointer crown a plump blue bellows meter."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/gas-meter",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    k.egg("shell","body","sky","sheet-steel","y",[(-.10,0,.076,.045),(-.083,0,.089,.059),(-.052,0,.095,.066),(.058,0,.094,.065),(.094,0,.078,.050)],exponent=4)
    box("fold","body","shade","sheet-steel",0,-.013,.002,.0965,.009,.065)
    for tag,x in [("in",-.055),("out",.055)]:
        bar("stub-"+tag,"body","cream","steel-pipe",(x,.087,0),(x,.135,0),.012)
        k.egg("union-"+tag,"body","sunflower","steel-pipe","y",[(.123,x,.020,.020),(.145,x,.019,.019)],exponent=4)
    box("index-head","body","cream","abs-plastic",0,.031,-.066,.068,.038,.019)
    box("rollers","body","shade","abs-plastic",-.012,.041,-.086,.041,.013,.003)
    for j in range(pick(8,5,3,2)):
        x=-.046+.068*j/(pick(8,5,3,2)-1)
        box("digit-"+str(j),"body","cream","abs-plastic",x,.042,-.089,.002,.007,.001)
    bead("test-dial","body","sunflower","abs-plastic",(.045,.018,-.085),(.015,.015,.004))
    bar("hand","pointer","cherry","polyester-gf",(.045,.018,-.089),(.052,.026,-.089),.002)
    k.publish("Two top unions and a cherry test pointer crown a plump blue bellows meter.","Zwei obere Verschraubungen und ein roter Prüfzeiger kennzeichnen den bauchigen blauen Balgengaszähler.",[["Eight roller marks and test dial.","Acht Zählrollenmarken und Prüfrad."],["Five roller marks.","Fünf Zählrollenmarken."],["Three marks.","Drei Marken."],["Two marks and the pointer.","Zwei Marken und Zeiger."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
