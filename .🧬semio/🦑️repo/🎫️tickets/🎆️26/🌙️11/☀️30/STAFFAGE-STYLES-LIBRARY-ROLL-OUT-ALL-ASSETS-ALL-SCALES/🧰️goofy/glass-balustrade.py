"""🎨 Blue glass toes into a cherry channel"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/glass-balustrade",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("sole","shoe","shade","steel",0,.032,0,.148,.032,.998)
    box("channel","shoe","cherry","steel",0,.093,0,.055,.05,.996)
    box("glazing","panel","sky","glass",0,.607,0,.016,.488,.99)
    n=pick(4,3,2,1)
    for j in range(n):
        z=(j+.45)/n*1.72-.86
        box("glimmer-"+str(j),"panel","cream","pvb",.018,.83-.055*(j%2),z,.003,.121,.011)
    box("crown","panel","ink","steel",0,1.083,0,.022,.017,.993)
    k.publish("Blue glass toes into a cherry channel","Blaues Glas steckt in einer kirschroten Schiene",[["4 glints.","4 Lichtreflexe."],["3 glints.","3 Lichtreflexe."],["2 glints.","2 Lichtreflexe."],["1 glints.","1 Lichtreflexe."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
