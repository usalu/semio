"""🎨 A honey forklift lifts its pallet beneath a cherry guard"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🏗️machinery/forklift",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("body","chassis","sunflower","paint",-.97,.51,0,1.05,.235,.532)
    bead("counterweight","counterweight","cherry","cast-iron",(-1.722,.744,0),(.309,.329,.538))
    box("seat","chassis","shade","interior",-.999,.86,0,.255,.108,.303)
    box("backrest","chassis","shade","interior",-1.211,1.08,0,.063,.245,.303)
    for j,z in enumerate((-.474,.474)):
        for i,x in enumerate((-1.55,-.323)):
            bar("guard-"+str(i)+str(j),"chassis","cherry","steel",(x,.66,z),(x+.065,2.14,z),.035)
    box("canopy","chassis","cherry","paint",-.911,2.16,0,.692,.044,.547)
    for i,(b,x,y,r) in enumerate((("wheel-f",0,.30,.30),("wheel-r",-1.72,.23,.23))):
        for j,z in enumerate((-.486,.486)):
            k.own_wheel("tire-"+str(i)+str(j),b,"ink","rubber",(0,0,z),r-.0037,.099)
            k.own_wheel("hub-"+str(i)+str(j),b,"sky","steel",(0,0,z*1.22),r*.44,.012)
    for j,z in enumerate((-.364,.364)):
        bar("mast-"+str(j),"mast-outer","shade","steel",(.16,.29,z),(.16,2.294,z),.030)
        bar("slide-"+str(j),"mast-inner","sky","steel",(.223,.227,z),(.223,2.162,z),.024)
        box("tine-"+str(j),"forks","shade","steel",1.01,.066,z,.58,.021,.048)
    n=pick(7,6,5,4)
    for i in range(n):
        box("slat-"+str(i),"pallet","sunflower","wood",.44+(i+.50)*1.18/n,.123,0,.49/n,.021,.59)
    box("load","pallet","cream","goods",1.03,.544,0,.535,.389,.484)
    k.publish("A honey forklift lifts its pallet beneath a cherry guard","Ein honigfarbener Stapler hebt eine Palette unter kirschrotem Schutzdach",[["7 pallet slats.","7 Palettenbretter."],["6 pallet slats.","6 Palettenbretter."],["5 pallet slats.","5 Palettenbretter."],["4 pallet slats.","4 Palettenbretter."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
