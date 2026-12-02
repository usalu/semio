"""🎨 A red step-through scooter wears a plump saddle, a cream leg shield and two round mirrors."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🚜️vehicles/motor-scooter",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    k.egg("shell","frame","cherry","paint","x",[(-.951,.491,.10,.126),(-.84,.517,.181,.227),(-.61,.532,.209,.266),(-.31,.528,.197,.235),(-.095,.473,.111,.145)],exponent=2.7)
    box("footboard","frame","shade","rubber",.034,.283,0,.261,.048,.215)
    k.egg("leg-shield","frame","cream","paint","y",[(.267,.22,.11,.187),(.417,.33,.111,.251),(.65,.379,.096,.265),(.836,.358,.087,.195),(.91,.329,.043,.115)],exponent=3)
    bead("saddle","seat","shade","seat-vinyl",(-.472,.729,0),(.38,.083,.194))
    bead("engine","swing","ink","engine-metal",(-.504,.283,0),(.215,.118,.181))
    bar("silencer","swing","cream","exhaust-steel",(-.822,.283,-.213),(-.497,.251,-.21),.056,.042)
    bar("steering","steer","cream","alloy",(.28,1.00,0),(.316,.845,0),.035)
    bead("headstock","steer","cherry","paint",(.309,.97,0),(.115,.083,.133))
    bead("headlight","steer","sunflower","glass",(.407,.972,0),(.025,.056,.087))
    for label,z in [("n",-.281),("o",.281)]:
        bar("bar-"+label,"steer","ink","rubber",(.31,.973,z*.39),(.215,.972,z),.023)
        bar("mirror-stalk-"+label,"steer","cream","alloy",(.256,.979,z*.81),(.27,1.105,z*1.10),.011)
        bead("mirror-"+label,"steer","sky","glass",(.266,1.11,z*1.12),(.031,.041,.054))
    bar("fork","steer","cream","alloy",(.32,.847,0),(.668,.231,0),.038)
    k.egg("fender","steer","cherry","paint","x",[(.451,.368,.025,.089),(.57,.452,.031,.096),(.69,.480,.032,.10),(.81,.443,.026,.097),(.892,.377,.019,.082)])
    for s in ("f","r"):
        b="wheel-"+s
        k.own_wheel("tire-"+s,b,"ink","rubber",(0,0,0),.23,.068)
        for tag,z in [("a",-.069),("b",.069)]:k.own_wheel("rim-"+s+tag,b,"cream","alloy",(0,0,z),.115,.012)
    for j in range(pick(5,4,3,2)):
        bar("louvre-"+str(j),"frame","shade","paint",(-.72+j*.22/(pick(5,4,3,2)-1),.533,-.251),(-.676+j*.22/(pick(5,4,3,2)-1),.62,-.251),.012)
    bar("stand","stand","shade","cast-iron",(-.142,.19,0),(-.257,.019,-.135),.018)
    k.publish("A red step-through scooter wears a plump saddle, a cream leg shield and two round mirrors.","Ein roter Motorroller trägt eine bauchige Sitzbank, ein helles Beinschild und zwei runde Spiegel.",[["Five side louvres.","Fünf Seitenschlitze."],["Four louvres.","Vier Schlitze."],["Three louvres.","Drei Schlitze."],["Two broad louvres.","Zwei breite Schlitze."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
