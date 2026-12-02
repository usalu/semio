"""🎨 Sky-blue glazing with a deep cherry apron"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/curtain-wall-bay",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("vision","igu","sky","glass",.70,2.053,0,.645,1.195,.044)
    box("apron","spandrel","cherry","spandrel-glass",.70,.45,0,.645,.40,.055)
    w=pick(.036,.044,.052,.063)
    for j,x in enumerate((w,1.4-w)):
        box("jamb-"+str(j),"frame","ink","aluminium",x,1.65,0,w,1.65,.098)
    for j,y in enumerate((.05,.88,3.25)):
        box("rail-"+str(j),"frame","shade","aluminium",.70,y,0,.70,.05,.099)
    if scale<=200:
        box("setting-shoe","cradle","sunflower","steel",.67,.917,.056,.18,.018,.024)
    if scale<=100:
        box("glint","igu","cream","glass",.185,2.71,.05,.019,.34,.005)
    if scale==50:
        box("short-glint","igu","cream","glass",.25,2.82,.05,.013,.21,.005)
    k.publish("Sky-blue glazing with a deep cherry apron","Himmelblaue Verglasung mit kirschroter Brüstung",[["3 glazing details.","3 Glasdetails."],["2 glazing details.","2 Glasdetails."],["1 glazing details.","1 Glasdetails."],["0 glazing details.","0 Glasdetails."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
