"""🎨 A blue finned trench sits beside its loose golden grille"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/used-trench-convector",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,x in enumerate((.25,1.75)):
        box("bearer-"+str(i),"bearers","shade","softwood",x,.041,0,.085,.041,.17)
    box("floor","convector","sky","coated-steel",1,.104,0,1,.023,.155)
    for j,z in enumerate((-.148,.148)):
        box("rim-"+str(j),"convector","sky","coated-steel",1,.205,z,1,.105,.013)
    bar("tube","convector","cherry","copper",(.10,.191,0),(1.9,.191,0),.028)
    n=pick(16,12,9,6)
    for j in range(n):
        x=(j+.50)*1.99/n
        box("fin-"+str(j),"convector","cream","aluminium-fins",x,.203,0,.012,.069,.107)
        box("grille-slat-"+str(j),"grille","sunflower","anodised-aluminium",x,.017,.322,.67/n,.017,.122)
    for j,z in enumerate((.211,.436)):
        box("grille-string-"+str(j),"grille","shade","anodised-aluminium",1,.016,z,1,.012,.010)
    k.publish("A blue finned trench sits beside its loose golden grille","Ein blauer Konvektorkanal liegt neben seinem losen goldenen Rost",[["16 grille slats.","16 Roststäbe."],["12 grille slats.","12 Roststäbe."],["9 grille slats.","9 Roststäbe."],["6 grille slats.","6 Roststäbe."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
