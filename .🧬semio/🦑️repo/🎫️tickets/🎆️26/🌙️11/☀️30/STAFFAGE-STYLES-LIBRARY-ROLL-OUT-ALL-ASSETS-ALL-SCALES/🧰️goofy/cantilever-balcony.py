"""🎨 Cherry guard over a butter-yellow balcony deck"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/cantilever-balcony",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("deck","slab","sunflower","concrete",.60,.10,0,.90,.10,.5)
    box("thermal-break","load-carrier","shade","break-module",.015,.105,0,.045,.095,.493)
    n=pick(6,5,4,3)
    for j in range(n):
        z=-.46+.92*j/(n-1)
        bar("post-"+str(j),"railing","cherry","steel",(1.42,.19,z),(1.39,1.255,z),.026)
    bar("handrail","railing","cherry","steel",(1.39,1.26,-.46),(1.39,1.26,.46),.04)
    for j,z in enumerate((-.46,.46)):
        bar("return-"+str(j),"railing","cherry","steel",(.12,1.26,z),(1.39,1.26,z),.035)
        bar("heel-"+str(j),"railing","ink","steel",(.12,.2,z),(.12,1.25,z),.025)
        if scale<=100:
            bar("waist-"+str(j),"railing","sky","steel",(.14,.74,z),(1.39,.74,z),.022)
    k.publish("Cherry guard over a butter-yellow balcony deck","Kirschrotes Geländer über buttergelber Balkonplatte",[["6 front posts.","6 Frontpfosten."],["5 front posts.","5 Frontpfosten."],["4 front posts.","4 Frontpfosten."],["3 front posts.","3 Frontpfosten."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
