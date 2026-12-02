"""🎨 Golden treads climb between two cherry stringers"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/stair-flight",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,z in enumerate((-.52,.52)):
        bar("stringer-"+str(i),"stringer","cherry","steel",(.074,.077,z),(4.36,2.94,z),.075)
        bar("handrail-"+str(i),"stringer","shade","steel",(.072,1.016,z),(4.44,3.951,z),.035)
        for j in range(5):
            x=.08+j*1.074
            y=.085+j*.718
            bar("post-"+str(i)+"-"+str(j),"stringer","cherry","steel",(x,y,z),(x,y+.934,z),.03)
    n=pick(16,14,12,10)
    for j in range(n):
        x=(j+.50)*4.47/n
        y=.115+j*2.85/(n-1)
        box("step-"+str(j),"stringer","sunflower","timber",x,y,0,2.21/n,.037,.60)
    k.publish("Golden treads climb between two cherry stringers","Goldene Stufen steigen zwischen kirschroten Wangen auf",[["16 treads.","16 Tritte."],["14 treads.","14 Tritte."],["12 treads.","12 Tritte."],["10 treads.","10 Tritte."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
