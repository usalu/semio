"""🎨 A cherry fan spins behind a cream heat-pump guard"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/used-air-water-heat-pump-monobloc",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("pallet","pallet","sunflower","pallet-softwood",0,.07,0,.40,.07,.60)
    for i,z in enumerate((-.37,.37)):
        box("leg-"+str(i),"console","shade","galvanised-steel",0,.294,z,.24,.154,.050)
    box("case","unit","cream","powder-coat-faded",-.06,1.085,0,.25,.646,.535)
    bead("fan-well","unit","shade","aluminium-fins",(.192,1.15,-.15),(.021,.34,.34))
    n=pick(7,6,5,4)
    for j in range(n):
        angle=2*pi*j/n
        bar("blade-"+str(j),"fan","cherry","pp-gf",(.219,1.142+.058*cos(angle),-.161+.058*sin(angle)),(.219,1.142+.258*cos(angle+.28),-.161+.258*sin(angle+.28)),.043,.056)
    bead("hub","fan","sunflower","galvanised-steel",(.249,1.142,-.161),(.032,.077,.077))
    if scale<=200:
        for j in range(3):
            box("vent-"+str(j),"unit","shade","coated-wire",.197,.86+.13*j,.369,.008,.017,.089)
    k.publish("A cherry fan spins behind a cream heat-pump guard","Ein kirschroter Ventilator dreht sich hinter hellem Schutzgitter",[["7 fan blades.","7 Lüfterflügel."],["6 fan blades.","6 Lüfterflügel."],["5 fan blades.","5 Lüfterflügel."],["4 fan blades.","4 Lüfterflügel."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
