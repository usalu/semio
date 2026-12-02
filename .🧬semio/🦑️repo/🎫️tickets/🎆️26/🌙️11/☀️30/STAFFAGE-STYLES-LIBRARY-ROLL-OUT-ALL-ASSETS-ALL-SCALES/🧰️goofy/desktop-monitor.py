"""🎨 A blue glass monitor, tipped back on a squat stand, has a cherry power lamp in its lower bezel."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/desktop-monitor",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    k.egg("base","base","shade","stand-plastic","y",[(.002,.008,.102,.127),(.012,.008,.105,.133),(.022,.003,.098,.122)],exponent=4)
    bar("neck","neck","cream","stand-plastic",(-.016,.021,0),(-.052,.247,0),.026,.035)
    k.egg("back","panel","shade","housing-plastic","y",[(.114,.011,.029,.251),(.129,.008,.035,.267),(.390,-.013,.035,.269),(.41,-.016,.030,.253)],exponent=7)
    k.egg("screen","panel","sky","display-glass","y",[(.141,.043,.005,.248),(.39,.021,.005,.249)],exponent=8)
    box("chin","panel","ink","bezel-plastic",.044,.129,0,.006,.012,.262)
    bead("lamp","panel","cherry","display-glass",(.051,.129,.229),pick((.003,.003,.005),(.004,.004,.006),(.005,.006,.008),(.006,.007,.010)))
    if scale<=100:
        for j in range(pick(5,3,0,0)):box("vent-"+str(j),"panel","ink","housing-plastic",-.040,.269,-.072+.144*j/(pick(5,3,1,1)-1),.006,.032,.005)
    k.publish("A blue glass monitor, tipped back on a squat stand, has a cherry power lamp in its lower bezel.","Ein nach hinten geneigter Monitor mit blauem Glas sitzt auf kurzem Fuß und trägt eine rote Betriebsleuchte.",[["Five rear vents.","Fünf rückseitige Schlitze."],["Three rear vents.","Drei rückseitige Schlitze."],["The screen, chin and power lamp remain.","Bildfläche, Unterkante und Betriebsleuchte bleiben."],["A single blue panel.","Eine blaue Bildschirmfläche."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
