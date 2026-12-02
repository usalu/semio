"""🎨 A blueberry court sits in a green jelly frame."""
import sys
from objects_board import Board, cos, sin, pi


def build(scale):
    k = Board("🪑️objects/volleyball-court", scale)
    box, bead, bar, pick = k.box, k.bead, k.bar, k.pick
    box("green-floor","floor","grass","pvc-free-zone",0,-.021,0,15.5,.019,9.5)
    box("game-surface","floor","sky","pvc-court",0,-.003,0,9,.0025,4.5)
    thick=pick(.040,.049,.063,.090)
    for side in (-1,1):
        box("end-line"+str(side),"floor","cream","line-paint",side*9,-.0005,0,thick,.0015,4.54)
        box("sideline"+str(side),"floor","cream","line-paint",0,-.0005,side*4.5,9.01,.0015,thick)
        box("attack"+str(side),"floor","sunflower","line-paint",side*3,-.0005,0,thick,.0015,4.46)
    box("centre","floor","cherry","line-paint",0,-.0005,0,thick,.0015,4.48)
    for i,(x,z) in enumerate([(-9,-4.5),(9,4.5),(-9,4.5),(9,-4.5)][:pick(4,2,0,0)]):
        bead("button"+str(i),"floor","cream","line-paint",(x,-.001,z),(.10,.002,.10))
    k.publish("A blueberry court sits in a green jelly frame", "Ein Heidelbeerfeld sitzt in einem grünen Wackelpuddingrahmen", [["Court stripes and four cream corner dots","Feldlinien und vier helle Eckpunkte"],["Court stripes with two centre buttons","Feldlinien und zwei Mittelknöpfe"],["Broad attack lines on the blue centre","Breite Angriffslinien im blauen Mittelfeld"],["The butter borders and red centre dominate","Buttergelbe Ränder und rote Mitte dominieren"]])


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
