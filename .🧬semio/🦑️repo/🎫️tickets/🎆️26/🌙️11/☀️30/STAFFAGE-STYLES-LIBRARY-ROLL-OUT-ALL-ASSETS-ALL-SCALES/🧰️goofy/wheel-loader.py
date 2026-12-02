"""🎨 A yellow loader rolls a red sugar scoop on four doughnuts."""
import sys
from objects_board import Board, cos, sin, pi


def build(scale):
    k = Board("🏗️machinery/wheel-loader", scale)
    box, bead, bar, pick = k.box, k.bead, k.bar, k.pick
    box("motor-belly","rear-frame","sunflower","paint-steel",-1.92,1.16,0,1.90,.69,1.28)
    bead("bonnet","rear-frame","cherry","paint-steel",(-2.70,1.68,0),(1.05,.63,1.22))
    bead("bubble-cab","rear-frame","sky","glass",(-1.00,2.50,0),(pick(.87,.91,.94,1.0),.96,.98))
    bead("nose","front-frame","sunflower","paint-steel",(1.12,1.43,0),(1.25,1.04,1.22))
    for s in (-1,1):
        bar("yellow-arm"+str(s),"lift-arm","sunflower","paint-steel",(1.05,2.30,s*.53),(3.25,.68,s*.53),pick(.17,.18,.20,.23))
        if scale<=100:
            bead("eye"+str(s),"front-frame","cream","glass",(1.91,1.92,s*.77),(.23,.18,.18))
    for b,x in (("wheel-f",1.675),("wheel-r",-1.675)):
        for s in (-1,1):
            k.own_wheel("tyre-"+b+str(s),b,"ink","rubber",(0,0,s*1.07),.807,pick(.304,.317,.33,.345))
            k.own_wheel("hub-"+b+str(s),b,"sunflower","cast-iron",(0,0,s*1.36),pick(.34,.36,.38,.42),.074)
    k.egg("sugar-scoop","bucket","cherry","wear-steel","x",[(2.85,1.03,.19,1.20),(3.13,.91,.36,1.44),(3.43,.88,.29,1.48),(4.23,1.36,.15,1.47),(4.58,1.66,.08,1.39)],3)
    bar("tilt-arm","tilt-lever","shade","paint-steel",(2.10,1.22,0),(3.42,2.13,0),.105)
    bar("tilt-link","tilt-link","cream","chrome",(2.16,1.24,0),(3.09,.98,0),.088)
    for b,sw,length,r in [("lift-cyl","shade",1.35,.105),("lift-rod","cream",.36,.068),("tilt-cyl","shade",1.46,.11),("tilt-rod","cream",1.01,.066)]:
        bar(b,b,sw,"chrome",k.world(b,(0,0,0)),k.world(b,(length,0,0)),r)
    k.publish("A yellow loader rolls a red sugar scoop on four doughnuts", "Ein gelber Lader rollt eine rote Zuckerschaufel auf vier Krapfen", [["Four tyres, hubs and paired lamp eyes","Vier Reifen, Naben und zwei Lampenaugen"],["Wider cab and two big eyes","Breitere Kabine und zwei große Augen"],["Fatter tyres and one broad bonnet","Dickere Reifen und eine breite Haube"],["A big bubble cab and four fat tyres","Große Blasenkabine und vier dicke Reifen"]])


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
