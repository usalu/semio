"""🎨 Long dark stock pipes cross a cherry storage rack"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/used-steel-pipe-rack",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,z in enumerate((-1.69,1.69)):
        box("foot-"+str(i),"rack","shade","rack-steel",.48,.055,z,.60,.055,.11)
        box("upright-"+str(i),"rack","cherry","rack-steel",.08,.811,z,.069,.799,.068)
        for j,y in enumerate((.44,1.15)):
            box("arm-"+str(i)+"-"+str(j),"rack","sunflower","rack-steel",.54,y,z,.47,.045,.066)
    n=pick(8,6,5,3)
    for j in range(n):
        x=.226+(j%4)*.154
        y=1.263+.113*(j//4)
        bar("stock-"+str(j),"stock","shade","black-steel",(x,y,-2.945),(x,y,2.978),.056)
    for j in range(3):
        bar("bundle-"+str(j),"bundle","sky","black-steel",(.29+.119*j,.551,-2.84),(.29+.119*j,.551,2.84),.056)
    k.publish("Long dark stock pipes cross a cherry storage rack","Lange dunkle Stahlrohre liegen quer im kirschroten Lagergestell",[["8 upper stock pipes.","8 obere Lagerrohre."],["6 upper stock pipes.","6 obere Lagerrohre."],["5 upper stock pipes.","5 obere Lagerrohre."],["3 upper stock pipes.","3 obere Lagerrohre."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
