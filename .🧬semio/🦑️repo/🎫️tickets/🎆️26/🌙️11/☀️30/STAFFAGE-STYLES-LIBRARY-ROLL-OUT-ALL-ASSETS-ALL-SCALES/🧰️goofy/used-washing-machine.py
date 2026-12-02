"""🎨 A cream washer on a spruce pallet has a blue glass door, a yellow drawer and chrome selector."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/used-washing-machine",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for s,z in [("l",-.216),("r",.216)]:box("runner-"+s,"pallet","shade","pallet-softwood",0,.055,z,.4,.055,.052)
    count=pick(6,5,4,3)
    for j in range(count):box("slat-"+str(j),"pallet","sunflower","pallet-softwood",-.4+.8*(j+.5)/count,.134,0,.35/count,.022,.30)
    for tag,z in [("n",-.282),("f",.282)]:box("wall-"+tag,"cabinet","cream","enamelled-steel-aged",-.015,.57,z,.268,.39,.015)
    box("back","cabinet","shade","galvanised-steel",-.28,.567,0,.012,.39,.278)
    box("top","cabinet","cream","melamine-chipboard-aged",-.01,.98,0,.281,.014,.298)
    box("controls","cabinet","cream","abs-aged",.256,.910,0,.018,.055,.285)
    box("drawer","cabinet","sunflower","abs-aged",.274,.913,.167,.008,.035,.093)
    bead("dial","cabinet","shade","abs-chrome-worn",(.280,.91,-.160),(.014,.028,.029))
    box("plinth","cabinet","shade","enamelled-steel-aged",.248,.323,0,.019,.14,.284)
    for tag,z in [("l",.242),("r",-.242)]:box("cheek-"+tag,"cabinet","cream","enamelled-steel-aged",.247,.626,z,.018,.235,.047)
    bead("drum","drum","shade","stainless-steel",(.192,.619,0),(.065,.183,.182))
    bead("ring","door","cream","abs-chrome-worn",(.277,.621,0),(.027,.18,.18))
    bead("window","door","sky","door-glass",(.298,.62,0),(.022,.137,.137))
    for j in range(pick(5,4,3,2)):
        a=2*pi*j/pick(5,4,3,2);bead("dimple-"+str(j),"drum","ink","stainless-steel",(.251,.619+.113*cos(a),.113*sin(a)),(.005,.012,.012))
    k.publish("A cream washer on a spruce pallet has a blue glass door, a yellow drawer and chrome selector.","Eine helle Waschmaschine auf einer Holzpalette hat eine blaue Glastür, gelbe Lade und verchromten Regler.",[["Five drum dimples and six pallet planks.","Fünf Trommelpunkte und sechs Bretter."],["Four dimples.","Vier Punkte."],["Three dimples.","Drei Punkte."],["Two dimples.","Zwei Punkte."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
