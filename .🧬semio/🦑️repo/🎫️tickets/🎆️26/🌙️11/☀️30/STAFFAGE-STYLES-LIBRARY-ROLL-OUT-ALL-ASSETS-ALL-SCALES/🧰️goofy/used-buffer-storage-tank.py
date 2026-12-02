"""🎨 A blue storage tank rests beside its rolled cream jacket"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/used-buffer-storage-tank",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    k.egg("shell","tank","sky","primed-steel","x",[(.012,.49,.18,.18),(.12,.49,.344,.344),(.23,.49,.39,.39),(1.57,.49,.39,.39),(1.69,.49,.34,.34),(1.786,.49,.16,.16)])
    for i,x in enumerate((.55,1.35)):
        box("saddle-"+str(i),"bearer-"+("a" if not i else "b"),"sunflower","spruce-weathered",x,.056,0,.109,.056,.445)
    bar("jacket","jacket-roll","cream","fleece-jacket",(.33,.282,.801),(1.37,.282,.801),.282)
    n=pick(5,4,3,2)
    for j in range(n):
        x=.33+j*1.12/(n-1)
        bead("socket-"+str(j),"tank","cherry","galvanised-iron",(x,.606,.369),(.044,.045,.036))
    k.publish("A blue storage tank rests beside its rolled cream jacket","Ein blauer Speicher liegt neben seiner aufgerollten hellen Dämmung",[["5 connection bosses.","5 Anschlussstutzen."],["4 connection bosses.","4 Anschlussstutzen."],["3 connection bosses.","3 Anschlussstutzen."],["2 connection bosses.","2 Anschlussstutzen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
