"""🎨 A blue generator container has cherry exhaust fittings"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🏗️machinery/diesel-generator",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("skid","container","shade","galvanised-steel",0,.125,0,3.03,.125,1.22)
    box("shell","container","sky","container-steel",0,1.459,0,3.015,1.214,1.20)
    bar("silencer","silencer","shade","exhaust-steel",(-1.95,2.93,0),(-1.34,2.93,0),.196)
    bar("stack","stack","cherry","exhaust-steel",(-1.19,3.04,0),(-1.19,3.44,0),.09)
    box("flap","cap-flap","cream","aluminium",-1.19,3.526,0,.143,.031,.129)
    box("outlet","outlet-hood","cream","galvanised-steel",2.45,2.91,0,.56,.297,.87)
    box("hood-cap","outlet-flap","cherry","aluminium",2.5,3.236,0,.53,.03,.87)
    n=pick(12,9,7,5)
    for j in range(n):
        x=-2.51+j*3.86/(n-1)
        box("louvre-"+str(j),"container","shade","aluminium",x,1.54,1.205,.044,.74,.01)
    k.publish("A blue generator container has cherry exhaust fittings","Ein blauer Generatorcontainer trägt kirschrote Abgasarmaturen",[["12 wall louvres.","12 Wandlamellen."],["9 wall louvres.","9 Wandlamellen."],["7 wall louvres.","7 Wandlamellen."],["5 wall louvres.","5 Wandlamellen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
