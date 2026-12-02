"""🎨 A cherry motor stands on a blue inline pump"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/used-dry-rotor-inline-pump",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("board","pallet","sunflower","softwood",.40,.071,0,.40,.071,.30)
    bar("waterway","pump","sky","cast-iron",(.102,.321,0),(.698,.321,0),.103)
    for i,x in enumerate((.095,.705)):
        bead("flange-"+str(i),"pump","shade","cast-iron",(x,.321,0),(.031,.153,.153))
    bead("volute","pump","sky","cast-iron",(.40,.398,0),(.197,.202,.170))
    bar("motor","pump","cherry","painted-aluminium",(.40,.617,0),(.40,.799,0),.119)
    box("terminal","pump","shade","polyamide",.54,.70,0,.065,.068,.071)
    n=pick(7,6,4,3)
    for j in range(n):
        ang=2*pi*j/n
        x,z=.40+.116*cos(ang),.116*sin(ang)
        bar("fin-"+str(j),"pump","cream","aluminium",(x,.638,z),(x,.803,z),.009)
    k.publish("A cherry motor stands on a blue inline pump","Ein kirschroter Motor steht auf einer blauen Inline-Pumpe",[["7 motor fins.","7 Motorrippen."],["6 motor fins.","6 Motorrippen."],["4 motor fins.","4 Motorrippen."],["3 motor fins.","3 Motorrippen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
