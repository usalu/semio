"""🎨 A honey cellulose pad rises over a blue water tray"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🏗️machinery/evaporative-humidifier",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("pan","casing","shade","galvanised-steel",0,.040,0,.25,.04,.203)
    box("water","water","sky","water",.018,.081,0,.218,.010,.168)
    box("pad","pad","sunflower","cellulose",-.005,.284,0,.098,.195,.173)
    box("trough","trough","sky","pp-plastic",-.012,.512,0,.12,.034,.185)
    for j,z in enumerate((-.183,.183)):
        box("frame-"+str(j),"casing","cream","galvanised-steel",-.142,.312,z,.035,.288,.02)
    n=pick(8,6,5,3)
    for j in range(n):
        z=-.158+.316*j/(n-1)
        bar("pleat-"+str(j),"pad","cream","cellulose",(.095,.12,z),(.095,.465,z+.011),.008)
    k.publish("A honey cellulose pad rises over a blue water tray","Ein honigfarbener Zelluloseblock steht über einer blauen Wasserwanne",[["8 cellulose pleats.","8 Zellulosefalten."],["6 cellulose pleats.","6 Zellulosefalten."],["5 cellulose pleats.","5 Zellulosefalten."],["3 cellulose pleats.","3 Zellulosefalten."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
