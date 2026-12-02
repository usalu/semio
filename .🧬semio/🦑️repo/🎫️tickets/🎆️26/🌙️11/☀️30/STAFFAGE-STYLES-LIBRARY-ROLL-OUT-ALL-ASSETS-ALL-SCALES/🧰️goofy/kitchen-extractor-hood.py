"""🎨 A broad cream extractor canopy tapers into a telescoping blue chimney above three mesh filters."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/kitchen-extractor-hood",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    k.egg("canopy","canopy","cream","stainless-steel","y",[(.008,.251,.249,.444),(.063,.251,.250,.450),(.115,.219,.209,.378),(.242,.129,.114,.156)],exponent=7)
    for j,z in enumerate([-.271,0,.271]):
        box("filter-"+str(j),"canopy","shade","filter-mesh",.237,.007,z,.177,.006,.121)
        for i in range(pick(4,3,2,1)):
            box("rib-"+str(j)+"-"+str(i),"canopy","cream","galvanised-steel",.119+.23*(i+.5)/pick(4,3,2,1),.003,z,.008,.003,.106)
    for tag,z in [("a",-.367),("b",.367)]:bead("lamp-"+tag,"canopy","sunflower","lamp-diffuser",(.418,.009,z),(.041,.009,.039))
    box("stack","chimney","sky","stainless-steel",.126,.434,0,.115,.193,.14)
    box("telescopic","chimney-top","cream","stainless-steel",.126,.747,0,.107,.168,.132)
    bead("wheel","blower-wheel","shade","galvanised-steel",(.13,.161,.08),(.064,.061,.05))
    for tag,z in [("l",-.034),("r",.034)]:box("valve-"+tag,"damper-left" if tag=="l" else "damper-right","shade","galvanised-steel",.113,.26,z,.056,.004,.029)
    k.publish("A broad cream extractor canopy tapers into a telescoping blue chimney above three mesh filters.","Eine breite helle Abzugshaube verjüngt sich über drei Gitterfiltern zu einem blauen Teleskopkamin.",[["Four slats per filter cassette.","Vier Stege je Filterkassette."],["Three slats.","Drei Stege."],["Two slats.","Zwei Stege."],["One bar per cassette.","Ein Steg je Kassette."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
