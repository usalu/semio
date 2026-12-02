"""🎨 A cherry fire door breaks the blue pellet boiler face"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/used-pellet-boiler",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("skid","pallet","sunflower","spruce-weathered",0,.071,0,.40,.071,.60)
    box("housing","boiler","sky","powder-coat-faded",-.006,.679,0,.362,.537,.459)
    box("firedoor","boiler","cherry","enamel-black",.366,.64,0,.028,.231,.240)
    bead("port","boiler","shade","borosilicate",(.399,.674,0),(.012,.086,.092))
    bar("flue","boiler","shade","steel-sooted",(-.263,1.19,.137),(-.263,1.398,.137),.055)
    box("handle","boiler","cream","cast-aluminium",.413,.653,.197,.016,.093,.017)
    for j,z in enumerate((-.47,.46)):
        box("belt-"+str(j),"strap-"+("r" if not j else "l")+"-front","sunflower","polyester-webbing",.369,.68,z,.014,.54,.026)
    n=pick(6,5,4,3)
    for j in range(n):
        box("vent-"+str(j),"boiler","shade","alloy-steel",.36,.254+.04*j,-.006,.009,.009,.148)
    k.publish("A cherry fire door breaks the blue pellet boiler face","Eine kirschrote Feuertür gliedert die blaue Pelletkesselfront",[["6 air slots.","6 Luftschlitze."],["5 air slots.","5 Luftschlitze."],["4 air slots.","4 Luftschlitze."],["3 air slots.","3 Luftschlitze."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
