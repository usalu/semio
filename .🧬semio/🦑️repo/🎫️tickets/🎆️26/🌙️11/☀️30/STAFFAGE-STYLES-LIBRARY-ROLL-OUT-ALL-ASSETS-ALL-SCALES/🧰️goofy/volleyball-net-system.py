"""🎨 A skipping-rope net hangs between two cherry lollipops."""
import sys
from objects_board import Board, cos, sin, pi


def build(scale):
    k = Board("🪑️objects/volleyball-net-system", scale)
    box, bead, bar, pick = k.box, k.bead, k.bar, k.pick
    for sign,bone in ((1,"post-left"),(-1,"post-right")):
        z=sign*5.5
        k.egg("padding"+str(sign),bone,"cherry","padding-foam","y",[(0,0,.082,.084),(.08,0,.094,.095),(1.54,0,.091,.092),(1.65,0,.076,.075)],3,cz=z)
        bar("staff"+str(sign),bone,"cream","steel-coated",(0,1.58,z),(0,2.50,z),pick(.048,.052,.061,.073))
        bead("post-cap"+str(sign),bone,"sunflower","steel-coated",(0,2.50,z),(.077,.067,.078))
        rod="antenna-left" if sign==1 else "antenna-right"
        bar("antenna"+str(sign),rod,"cherry","grp-red",(0,1.45,sign*4.505),(0,3.20,sign*4.505),pick(.018,.022,.028,.034))
        bead("tip"+str(sign),rod,"cream","grp-white",(0,3.20,sign*4.505),(.034,.034,.034))
    bar("top-cord","net-height","sunflower","canvas-polyester",(0,2.411,-5.45),(0,2.411,5.45),pick(.039,.042,.049,.057))
    bar("hem","net-height","cream","canvas-polyester",(0,1.45,-4.84),(0,1.45,4.84),pick(.026,.030,.037,.044))
    n=pick(24,18,12,8)
    for j in range(n+1):
        z=-4.82+9.64*j/n
        bar("warp"+str(j),"net-height","ink","mesh-cord",(0,1.46,z),(0,2.39,z),pick(.013,.017,.024,.031))
    for j in range(pick(4,3,2,1)):
        y=1.47+(j+1)*.92/(pick(4,3,2,1)+1)
        bar("weft"+str(j),"net-height","ink","mesh-cord",(0,y,-4.82),(0,y,4.82),pick(.013,.017,.024,.031))
    k.publish("A skipping-rope net hangs between two cherry lollipops", "Ein Springseilnetz hängt zwischen zwei Kirschlutschern", [["Twenty-four square mesh openings across the top","Vierundzwanzig obere Maschen"],["Eighteen broad openings","Achtzehn breite Maschen"],["Twelve broad openings","Zwölf breite Maschen"],["Eight chunky openings between candy poles","Acht dicke Maschen zwischen Bonbonstangen"]])


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
