"""🎨 A cherry canister, ten flexible hose links and a silver wand end in a wide blue floor head."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/vacuum-cleaner",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    k.egg("shell","body","cherry","abs-red","x",[(-.248,.142,.082,.107),(-.206,.148,.113,.139),(-.084,.15,.13,.149),(.086,.139,.118,.141),(.198,.112,.088,.108),(.24,.113,.048,.062)],exponent=3)
    for tag,z in [("n",-.13),("f",.13)]:
        k.own_wheel("tire-"+tag,"wheel","ink","rubber-wheel",(0,0,z),.06,.017)
        k.own_wheel("hub-"+tag,"wheel","cream","abs-grey",(0,0,z*1.12),.032,.006)
    bead("caster","caster","shade","rubber-wheel",(.181,.032,0),(.03,.032,.025))
    bead("port","body","shade","abs-grey",(.239,.124,0),(.046,.044,.049))
    for j in range(10):
        b="hose-"+str(j+1);x=.27+.15*j
        bar("link-"+str(j),b,"shade","hose-pvc",(x,.12,0),(x+.15,.12,0),pick(.018,.021,.023,.026))
        if scale<=100:bead("collar-"+str(j),b,"ink","hose-pvc",(x+.071,.12,0),(.015,.023,.023))
    bar("grip","grip","ink","abs-grey",(1.77,.12,0),(1.945,.12,0),.026)
    bar("tube","wand","cream","tube-steel",(1.95,.12,0),(2.81,.12,0),.020)
    k.egg("nozzle","nozzle","sky","abs-grey","x",[(2.767,.102,.018,.071),(2.787,.102,.031,.128),(2.827,.104,.032,.132),(2.852,.102,.021,.12)],exponent=5)
    box("bristles","nozzle","ink","nylon-bristle",2.812,.078,0,.041,.009,.127)
    for j in range(pick(6,4,3,2)):box("exhaust-"+str(j),"body","shade","abs-grey",-.224,.154,-.073+.146*j/(pick(6,4,3,2)-1),.013,.044,.006)
    k.publish("A cherry canister, ten flexible hose links and a silver wand end in a wide blue floor head.","Ein roter Bodensauger ist über zehn Schlauchglieder und ein helles Saugrohr mit einer breiten blauen Bodendüse verbunden.",[["Ten hose collars and six exhaust slots.","Zehn Schlauchringe und sechs Lüftungsschlitze."],["Ten collars and four slots.","Zehn Ringe und vier Schlitze."],["Hose links and three slots.","Schlauchglieder und drei Schlitze."],["Thick hose links and two slots.","Kräftige Schlauchglieder und zwei Schlitze."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
