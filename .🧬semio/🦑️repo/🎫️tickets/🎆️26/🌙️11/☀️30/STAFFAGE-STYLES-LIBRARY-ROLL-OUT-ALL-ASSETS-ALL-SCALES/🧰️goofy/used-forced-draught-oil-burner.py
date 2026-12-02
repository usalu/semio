"""🎨 A blue burner nose extends from a cherry fan housing"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/used-forced-draught-oil-burner",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("tray","crate","sunflower","pine",.31,.036,0,.31,.036,.21)
    bead("blower","burner","cherry","housing-alu",(.226,.211,0),(.149,.148,.144))
    bar("tube","burner","sky","stainless-tube",(.371,.191,0),(.568,.191,0),.052)
    bead("mount","burner","shade","flange-steel",(.371,.191,0),(.018,.089,.092))
    bead("damper","air-damper","cream","polyamide",(.095,.224,0),(.028,.075,.078))
    n=pick(5,4,3,2)
    for j in range(n):
        ang=2*pi*j/n
        bead("vent-"+str(j),"burner","shade","motor-steel",(.22+.065*cos(ang),.211+.065*sin(ang),-.140),(.012,.012,.007))
    k.publish("A blue burner nose extends from a cherry fan housing","Ein blaues Brennerrohr ragt aus einem kirschroten Lüftergehäuse",[["5 motor vents.","5 Motoröffnungen."],["4 motor vents.","4 Motoröffnungen."],["3 motor vents.","3 Motoröffnungen."],["2 motor vents.","2 Motoröffnungen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
