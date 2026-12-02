"""🎨 Weathered pine boards show striped ends and blue ties"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-floorboard-stack",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,x in enumerate((.57,2,3.43)):
        for j,(b,z) in enumerate((("bearers",-.65),("sleepers",.65))):
            box("timber-"+str(i)+"-"+str(j),b,"shade","softwood-weathered",x,.05,z,.113,.05,.50)
    n=pick(8,6,4,3)
    for j in range(n):
        b="pack-top" if j==n-1 else "stack"
        for i in range(3):
            box("plank-"+str(i)+"-"+str(j),b,"sunflower" if (i+j)%3 else "cream","pine-floorboard",2,.10+(j+.5)*1.02/n,-.966+.314*i,1.997,.496*1.02/n,.15)
    for i,x in enumerate((.98,3.03)):
        box("tie-"+str(i),"stack","sky","pet-strap",x,.622,-.65,.029,.525,.484)
    if scale<=200:
        box("loose","strip","cream","pine-weathered",1.94,1.124,-.94,1.85,.024,.094)
    k.publish("Weathered pine boards show striped ends and blue ties","Alte Kieferndielen zeigen gestreifte Stirnseiten und blaue Gurte",[["8 board courses.","8 Dielenlagen."],["6 board courses.","6 Dielenlagen."],["4 board courses.","4 Dielenlagen."],["3 board courses.","3 Dielenlagen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
