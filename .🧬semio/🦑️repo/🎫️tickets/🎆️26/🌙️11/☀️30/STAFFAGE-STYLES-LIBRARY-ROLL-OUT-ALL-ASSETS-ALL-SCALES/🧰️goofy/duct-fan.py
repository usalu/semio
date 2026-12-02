"""🎨 Five red swept blades spin inside a blue bell mouth on a square cream faceplate."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/duct-fan",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("plate","plate","cream","abs-plastic",0,0,.012,.11,.11,.012)
    k.egg("bell","ring","sky","abs-plastic","z",[(-.041,0,.092,.092),(-.035,0,.096,.096),(.013,0,.080,.080),(.045,0,.074,.074)])
    k.egg("throat","ring","shade","abs-plastic","z",[(-.043,0,.082,.082),(-.041,0,.083,.083)])
    for j in range(5):
        a=2*pi*j/5-.17
        bar("blade-"+str(j),"rotor","cherry","abs-plastic",(.018*cos(a),.018*sin(a),-.043),(.063*cos(a+.51),.063*sin(a+.51),-.038),pick(.010,.012,.014,.017),pick(.018,.019,.020,.021))
    bead("motor","rotor","sunflower","motor-housing",(0,0,-.043),(.022,.022,.006))
    k.layers.update(throat=dict(e=1),motor=dict(e=3))
    for j in range(5):k.layers["blade-"+str(j)]=dict(e=2)
    if scale==50:
        for tag,x,y in [("bl",-.09,-.09),("br",.09,-.09),("tl",-.09,.09),("tr",.09,.09)]:bead("fix-"+tag,"plate","shade","abs-plastic",(x,y,0),(.004,.004,.003))
    k.publish("Five red swept blades spin inside a blue bell mouth on a square cream faceplate.","Fünf rote geschwungene Schaufeln drehen sich in einem blauen Einlaufring vor quadratischer heller Blende.",[["Four mount fixings and five swept blades.","Vier Befestiger und fünf geschwungene Schaufeln."],["Fixings merge into the mounting plate.","Befestiger gehen in der Montageplatte auf."],["Five wider blades.","Fünf breitere Schaufeln."],["Broad rotor and yellow motor cap.","Breiter Rotor und gelbe Motorkappe."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
