"""🎨 A long-necked red bass leans beside a four-speaker blue cabinet and silver amplifier head."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/used-electric-bass-and-cabinet",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("cabinet","cabinet","sky","plywood-tolex",0,.43,0,.209,.328,.307)
    box("cloth","cabinet","shade","grille-steel",.208,.425,0,.009,.29,.279)
    for j,(y,z) in enumerate([(.286,-.138),(.286,.138),(.558,-.138),(.558,.138)]):bead("cone-"+str(j),"cabinet","ink","grille-steel",(.217,y,z),(.009,.117,.117))
    box("head","head","cream","aluminium",0,.821,0,.171,.061,.274)
    for j in range(pick(7,5,4,2)):bead("pot-"+str(j),"head","shade","knob-abs",(.172,.82,-.208+.416*j/(pick(7,5,4,2)-1)),(.013,.013,.013))
    for tag,x,z in [("front-l",.112,.26),("front-r",.112,-.26),("rear-l",-.16,.26),("rear-r",-.16,-.26)]:
        bar("yoke-"+tag,"castor-"+tag,"shade","zinc-steel",(x,.10,z),(x,.055,z),.015)
        bead("wheel-"+tag,"wheel-"+tag,"ink","pu-wheel",(x,.038,z),(.038,.038,.020))
    k.egg("body","bass","cherry","alder-finish","y",[(.16,.569,.03,.072),(.232,.568,.036,.142),(.374,.557,.035,.157),(.438,.551,.034,.105),(.529,.536,.031,.131),(.624,.526,.026,.057)],cz=-.52)
    bar("neck","bass","sunflower","maple",(.529,.555,-.52),(.457,1.197,-.52),.031,.024)
    bead("headstock","bass","sunflower","maple",(.45,1.239,-.527),(.026,.078,.045))
    box("pickup","bass","cream","pickup-abs",.593,.431,-.52,.009,.017,.068)
    for j in range(pick(4,3,2,1)):
        z=-.52+(j-(pick(4,3,2,1)-1)/2)*.010
        bar("string-"+str(j),"bass","cream","nickel-string",(.605,.298,z),(.478,1.207,z),.0017)
    for s,z in [("l",-.63),("r",-.41)]:bar("stand-"+s,"stand","ink","stand-steel",(.55,.012,z),(.451,.605,-.52),.012)
    bar("rear-stay","stand-rear-leg","shade","stand-steel",(.453,.604,-.52),(.304,.011,-.52),.011)
    k.publish("A long-necked red bass leans beside a four-speaker blue cabinet and silver amplifier head.","Ein roter Langhalsbass lehnt neben einer blauen Vierlautsprecherbox mit hellem Verstärkerkopf.",[["Four strings and seven amp knobs.","Vier Saiten und sieben Regler."],["Three grouped strings.","Drei Saitengruppen."],["Two strings.","Zwei Saiten."],["One string and two amp knobs.","Eine Saite und zwei Regler."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
