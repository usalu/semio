"""🎨 Sunflower treads spiral around a cherry newel"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/spiral-stair",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    bar("newel","column","cherry","steel",(0,.071,0),(0,2.84,0),.071)
    n=pick(15,13,11,9)
    last=None
    for i in range(n):
        j=round(i*14/(n-1))
        b="tread-"+str(j+1)
        ang=(j/14)*2*pi*1.25
        x,z=.754*cos(ang),.754*sin(ang)
        y=(j+1)*.1867
        bar("tread-"+str(i),b,"sunflower","steel",(.04*cos(ang),y, .04*sin(ang)),(.69*cos(ang),y,.69*sin(ang)),.091)
        end=(x,y+.90,z)
        bar("baluster-"+str(i),"balustrade","shade","steel-bright",(x,y,z),end,.021)
        if last:
            bar("rail-"+str(i),"balustrade","cherry","steel",last,end,.030)
        last=end
    box("landing","tread-15","sunflower","steel",.581,2.78,0,.548,.046,.273)
    k.publish("Sunflower treads spiral around a cherry newel","Sonnengelbe Tritte winden sich um eine kirschrote Spindel",[["15 visible spiral treads.","15 sichtbare Wendestufen."],["13 visible spiral treads.","13 sichtbare Wendestufen."],["11 visible spiral treads.","11 sichtbare Wendestufen."],["9 visible spiral treads.","9 sichtbare Wendestufen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
