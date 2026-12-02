"""🎨 A deep picture-tube set sits on a red blanket under a round blue screen with a burnt-in corner mark."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/used-crt-television",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("blanket","blanket","cherry","felt-blanket",-.086,.005,0,.364,.005,.45)
    k.egg("stand","base","shade","abs-stand","y",[(.01,-.015,.190,.21),(.03,-.014,.204,.234)])
    bead("swivel","swivel","ink","steel-band",(-.016,.043,0),(.129,.021,.129))
    k.egg("cabinet","cabinet","shade","hips-anthracite","x",[(-.258,.314,.144,.186),(-.203,.319,.195,.228),(-.075,.317,.231,.303),(.138,.312,.258,.348),(.226,.312,.248,.347)],exponent=5)
    k.egg("screen","tube","sky","crt-panel-glass","x",[(.221,.321,.209,.293),(.249,.323,.201,.287),(.269,.322,.155,.235),(.277,.322,.056,.091)],exponent=5)
    bead("burn","tube","cream","crt-panel-glass",(.255,.444,-.190),(.009,.015,.025))
    for j in range(pick(7,5,3,2)):
        box("vent-"+str(j),"cabinet","ink","hips-anthracite",-.112+j*.177/(pick(7,5,3,2)-1),.501,0,.006,.007,.123)
    box("control","cabinet","ink","hips-anthracite",.226,.104,.136,.01,.014,.083)
    k.publish("A deep picture-tube set sits on a red blanket under a round blue screen with a burnt-in corner mark.","Ein tiefer Röhrenfernseher steht auf einer roten Decke und trägt eine gewölbte blaue Bildfläche mit eingebranntem Eckzeichen.",[["Seven cooling slots.","Sieben Kühlschlitze."],["Five slots.","Fünf Schlitze."],["Three slots.","Drei Schlitze."],["Two slots.","Zwei Schlitze."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
