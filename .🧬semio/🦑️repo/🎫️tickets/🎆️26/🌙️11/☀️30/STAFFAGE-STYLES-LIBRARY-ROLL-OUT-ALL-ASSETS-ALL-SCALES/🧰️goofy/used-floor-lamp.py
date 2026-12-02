"""🎨 A black halogen uplighter rises from a round foot into a yellowed glass bowl above a repaired cord."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/used-floor-lamp",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("card","cardboard","shade","cardboard",0,.004,0,.225,.004,.225)
    k.egg("base","lamp","ink","steel-black","y",[(.008,0,.143,.143),(.027,0,.145,.145),(.051,0,.121,.121),(.068,0,.071,.071)])
    bar("stem","lamp","shade","steel-black",(0,.06,0),(0,1.635,0),pick(.014,.016,.019,.023))
    bead("dimmer","knob","cream","abs-grey",(.025,1.006,0),(.022,.019,.019))
    k.egg("reflector","head","cream","chrome-steel","y",[(1.603,0,.024,.024),(1.651,0,.047,.047),(1.714,0,.13,.13)])
    k.egg("bowl","bowl","sunflower","glass-yellowed","y",[(1.702,0,.091,.091),(1.746,0,.156,.156),(1.793,0,.18,.18),(1.807,0,.176,.176)])
    bar("tube","head","cream","quartz",(-.085,1.788,0),(.085,1.788,0),.009)
    for j in range(pick(4,3,2,1)):
        z=-.076+.152*(j+.5)/pick(4,3,2,1)
        bar("guard-"+str(j),"head","shade","chrome-steel",(-.115,1.79,z),(.115,1.79,z),.004)
    bar("cord","cable","ink","pvc-cable",(-.13,.011,0),(-.645,.009,.071),.006)
    bar("repair","cable","shade","pvc-tape",(-.343,.012,.029),(-.298,.012,.022),.010)
    bar("lead","riser","ink","pvc-cable",(-.645,.009,.071),(-.938,.009,.028),.006)
    box("plug","plug","cream","pp-white",-.955,.021,.024,.034,.019,.018)
    k.publish("A black halogen uplighter rises from a round foot into a yellowed glass bowl above a repaired cord.","Ein schwarzer Halogendeckenfluter trägt über rundem Fuß und geflicktem Kabel eine vergilbte Glasschale.",[["Four reflector guards.","Vier Reflektorbügel."],["Three guards.","Drei Bügel."],["Two guards.","Zwei Bügel."],["One guard.","Ein Bügel."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
