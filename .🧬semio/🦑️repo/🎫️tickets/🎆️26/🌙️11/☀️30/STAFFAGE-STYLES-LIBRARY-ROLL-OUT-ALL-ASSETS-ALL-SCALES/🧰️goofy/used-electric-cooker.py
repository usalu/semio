"""🎨 Four heavy hob rings sit over a blue oven window and a pull-out tray on a spruce pallet."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/used-electric-cooker",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for s,z in [("l",-.28),("r",.28)]:box("runner-"+s,"pallet","shade","spruce-pallet",.285,.051,z,.304,.051,.056)
    for j in range(pick(6,5,4,3)):box("deck-"+str(j),"pallet-deck","sunflower","spruce-pallet",.284,.121,-.4+.8*(j+.5)/pick(6,5,4,3),.304,.019,.347/pick(6,5,4,3))
    for s,z in [("l",-.24),("r",.24)]:box("side-"+s,"carcass","cream","enamel-white-aged",.301,.555,z,.299,.410,.010)
    box("back","carcass","shade","steel-galvanised",.014,.555,0,.014,.41,.243)
    box("under","carcass","shade","enamel-oven-dark",.30,.329,0,.285,.025,.225)
    box("hob","carcass","cream","enamel-hob-stained",.298,.975,0,.301,.015,.250)
    for j,(x,z,r) in enumerate([(.157,-.13,.086),(.448,-.126,.092),(.159,.122,.095),(.449,.126,.080)]):
        bead("ring-"+str(j),"carcass","shade","stainless-dulled",(x,.989,z),(r,.009,r))
        bead("plate-"+str(j),"carcass","ink","cast-iron-aged",(x,.995,z),(r*.85,.005,r*.85))
    box("controls","carcass","cream","enamel-white-aged",.587,.921,0,.021,.040,.246)
    for j in range(5):bead("dial-"+str(j),"carcass","ink" if j==3 else "sunflower","abs-knob-aged",(.611,.92,-.183+.0915*j),(.018,.021,.021))
    box("oven-door","door","cream","enamel-white-aged",.589,.615,0,.024,.267,.247)
    box("glass","door","sky","door-glass",.615,.62,0,.006,.173,.178)
    bar("pull","door","shade","chrome-steel",(.631,.831,-.197),(.631,.831,.197),.015)
    box("drawer","drawer","cream","enamel-white-aged",.582,.239,0,.028,.088,.244)
    box("baking-tray","tray","shade","steel-galvanised",.333,.554,0,.231,.015,.204)
    k.publish("Four heavy hob rings sit over a blue oven window and a pull-out tray on a spruce pallet.","Vier massive Kochringe sitzen über blauem Backofenfenster und Auszugsblech auf einer Fichtenpalette.",[["Six pallet planks.","Sechs Palettenbretter."],["Five pallet planks.","Fünf Palettenbretter."],["Four pallet planks.","Vier Palettenbretter."],["Three broad planks.","Drei breite Bretter."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
