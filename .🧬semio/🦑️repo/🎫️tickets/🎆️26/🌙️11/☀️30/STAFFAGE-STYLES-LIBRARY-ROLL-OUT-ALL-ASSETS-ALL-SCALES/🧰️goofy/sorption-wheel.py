"""🎨 A peppermint wheel turns between four blue cheeks."""
import sys
from objects_board import Board, cos, sin, pi


def build(scale):
    k = Board("🏗️machinery/sorption-wheel", scale)
    box, bead, bar, pick = k.box, k.bead, k.bar, k.pick
    box("sill","casing","sky","galvanised-steel",0,.034,0,.31,.034,.11)
    box("top","casing","sky","galvanised-steel",0,.586,0,.31,.034,.11)
    for sign in (-1,1):
        box("side"+str(sign),"casing","sky","galvanised-steel",sign*.283,.31,0,.027,.265,.11)
    k.own_wheel("wafer","rotor","cream","silica-gel",(0,0,0),.28,.092)
    n=pick(8,6,4,3)
    for i in range(n):
        angle=2*pi*i/n
        bar("candy-"+str(i),"rotor","cherry" if i%2==0 else "sunflower","silica-gel",(.046*cos(angle),.31+.046*sin(angle),.091),(.224*cos(angle+.16),.31+.224*sin(angle+.16),.091),pick(.017,.020,.023,.032))
    bead("button","rotor","sunflower","painted-steel",(0,.31,.085),(.060,.060,.043))
    bar("scraper","seal","shade","epdm",(.035,.105,-.099),(.194,.510,-.099),pick(.018,.021,.025,.031))
    k.publish("A peppermint wheel turns between four blue cheeks", "Ein Pfefferminzrad dreht sich zwischen vier blauen Backen", [["Eight candy spokes and separate hub","Acht Bonbonspeichen und eigene Nabe"],["Six spokes on a cream wheel","Sechs Speichen auf einem cremefarbenen Rad"],["Four plump spokes","Vier dicke Speichen"],["Three big spokes and a hub","Drei breite Speichen und eine Nabe"]])


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
