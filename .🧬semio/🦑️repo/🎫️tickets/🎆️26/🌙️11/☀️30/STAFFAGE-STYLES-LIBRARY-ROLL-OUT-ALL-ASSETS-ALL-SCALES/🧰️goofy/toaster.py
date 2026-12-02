"""🎨 Two brown slices rise from a blue chrome toaster with a red lever and a yellow dial."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/toaster",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("plinth","base","shade","pp-black",-.007,.013,0,.125,.013,.075)
    k.egg("casing","base","sky","chrome-steel","y",[(.025,-.006,.129,.075),(.051,-.006,.134,.084),(.134,-.005,.132,.084),(.171,-.002,.117,.072)],exponent=5)
    for tag,z in [("near",-.037),("far",.037)]:
        box("slot-"+tag,"base","ink","mica-steel",-.009,.171,z,.095,.003,.019)
        k.egg("slice-"+tag,"slices","sunflower","bread-crust","y",[(.117,-.011,.085,.011),(.181,-.011,.088,.011),(.195,-.01,.082,.011),(.199,-.011,.053,.010)],exponent=4,cz=z)
    bar("lever","lever","shade","pp-black",(.123,.133,0),(.143,.133,0),.006)
    bead("tab","lever","cherry","pp-black",(.144,.136,0),(.007,.009,.023))
    bead("dial","dial","sunflower","pp-black",(.130,.066,0),(.015,.023,.023))
    for j in range(pick(5,4,3,2)):box("hash-"+str(j),"base","shade","pp-black",-.051+.102*j/(pick(5,4,3,2)-1),.044,-.081,.002,.006,.003)
    k.publish("Two brown slices rise from a blue chrome toaster with a red lever and a yellow dial.","Zwei braune Scheiben ragen aus einem blauen Chromtoaster mit rotem Hebel und gelbem Regler.",[["Five side marks.","Fünf Seitenmarken."],["Four marks.","Vier Marken."],["Three marks.","Drei Marken."],["Two marks.","Zwei Marken."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
