"""🎨 A long red electric bus has a curved cream brow, blue glazing and two folding door pairs."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🚜️vehicles/city-bus",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("floor","body","shade","cast-iron",6,.61,0,5.91,.16,.99)
    box("waist","body","cherry","paint",6,1.19,0,5.96,.29,1.217)
    box("canopy","body","cream","paint",6,2.824,0,5.97,.145,1.247)
    for name,l,r in [("tail",.12,2.9),("mid",4.02,6.20),("aft-step",7.58,8.80),("nose",11.48,11.88)]:
        box("apron-"+name,"body","cherry","paint",(l+r)/2,.713,0,(r-l)/2,.308,1.205)
    box("roof-battery","battery","shade","battery-housing",3.55,3.073,0,2.63,.196,.86)
    box("air-box","hvac","cream","hvac-housing",8.88,3.125,0,1.04,.174,.85)
    for j in range(pick(7,5,3,2)):box("vent-"+str(j),"hvac","shade","hvac-housing",8.13+1.50*j/(pick(7,5,3,2)-1),3.29,0,.047,.015,.59)
    for side in (-1,1):
        for j,(l,r) in enumerate([(.15,2.43),(2.55,4.52),(4.65,6.18),(7.56,9.98),(11.52,11.83)] if side<0 else [(.16,2.56),(2.70,5.33),(5.47,8.11),(8.25,10.38),(10.51,11.85)]):
            box("glass-"+("right" if side<0 else "left")+"-"+str(j),"body","sky","glass",(l+r)/2,2.075,side*1.194,(r-l)/2,.588,.04)
        for j,x in enumerate([.09,2.48,4.59,6.21,7.53,10.09,11.88] if side<0 else [.09,2.63,5.40,8.18,10.45,11.89]):
            box("pillar-"+("right" if side<0 else "left")+"-"+str(j),"body","cream","paint",x,2.069,side*1.184,.062,.64,.046)
        bar("mirror-arm-"+("right" if side<0 else "left"),"body","shade","interior-trim",(11.65,2.51,side*1.18),(11.84,2.52,side*1.38),.052)
        bead("mirror-"+("right" if side<0 else "left"),"body","ink","interior-trim",(11.84,2.45,side*1.416),(.098,.170,.054))
        bead("headlamp-"+("right" if side<0 else "left"),"body","sunflower","glass",(11.958,1.215,side*.88),(.042,.112,.205))
        bead("pupil-"+("right" if side<0 else "left"),"body","ink","interior-trim",(11.987,1.224,side*.862),(.015,.055,.046))
    box("windscreen","body","sky","glass",11.913,2.07,0,.074,.60,1.126)
    box("rear-screen","body","sky","glass",.075,2.102,0,.073,.51,1.11)
    for name,x in [("m-aft",6.275),("m-fwd",6.90),("f-aft",10.2),("f-fwd",10.825)]:
        b="door-"+name
        box("leaf-"+name,b,"cherry","door-leaf",x+.294,1.419,-1.215,.295,1.065,.047)
        box("pane-"+name,b,"sky","glass",x+.291,1.881,-1.263,.219,.55,.014)
    for name,x in [("r",3.45),("f",9.35)]:
        bar("axle-"+name,"axle-"+name,"shade","e-axle",(x,.48,-1.076),(x,.48,1.076),.125)
        for side in (-1,1):
            b="wheel-"+name
            k.own_wheel("tire-"+name+("right" if side<0 else "left"),b,"ink","rubber",(0,0,1.12*side),.48,.139)
            k.own_wheel("cap-"+name+("right" if side<0 else "left"),b,"cream","steel-wheel",(0,0,1.239*side),.263,.028)
    k.publish("A long red electric bus has a curved cream brow, blue glazing and two folding door pairs.","Ein langer roter Elektrobus trägt eine gewölbte helle Stirn, blaue Scheiben und zwei Falttürpaare.",[["Seven rooftop vents and separate door lights.","Sieben Dachschlitze und einzelne Türscheiben."],["Five rooftop vents.","Fünf Dachschlitze."],["Three broad vents.","Drei breite Schlitze."],["Two rooftop vents and a blue window band.","Zwei Dachschlitze und ein blaues Fensterband."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
