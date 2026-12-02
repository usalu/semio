"""🎨 A sky-blue tower case has a sliding side cover and a tall grille with a cherry power button."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/tower-server",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("frame","case","sky","chassis-steel",-.006,.232,.002,.216,.216,.093)
    box("cover","cover","cream","chassis-steel",-.007,.233,-.096,.211,.211,.004)
    box("front","case","shade","bezel-abs",.216,.231,0,.009,.215,.098)
    for j in range(pick(9,6,4,3)):
        y=.068+.229*j/(pick(9,6,4,3)-1)
        box("vent-"+str(j),"case","ink","bezel-abs",.225,y,0,.002,.005,.066)
    box("media-bay","case","cream","bezel-abs",.225,.356,0,.002,.017,.068)
    bead("power","case","cherry","bezel-abs",(.225,.399,-.045),(.003,.011,.011))
    for tag,x,z in [("a",-.169,-.070),("b",-.169,.07),("c",.169,-.07),("d",.169,.07)]:bead("foot-"+tag,"case","shade","rubber-foot",(x,.009,z),(.017,.009,.017))
    k.publish("A sky-blue tower case has a sliding side cover and a tall grille with a cherry power button.","Ein blauer Standserver trägt einen abnehmbaren Seitendeckel und ein hohes Gitter mit rotem Einschalter.",[["Nine vent slots.","Neun Lüftungsschlitze."],["Six slots.","Sechs Schlitze."],["Four slots.","Vier Schlitze."],["Three slots.","Drei Schlitze."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
