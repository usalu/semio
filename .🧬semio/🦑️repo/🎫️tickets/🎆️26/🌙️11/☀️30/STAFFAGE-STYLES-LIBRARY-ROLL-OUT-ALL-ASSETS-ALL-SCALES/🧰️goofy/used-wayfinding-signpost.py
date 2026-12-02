"""🎨 Four coloured arrow fingers point away from a stickered park post."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🪑️objects/used-wayfinding-signpost",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("footing","footing","shade","concrete-weathered",0,-.40,0,.191,.40,.192)
    bar("post","post","cream","zinc-weathered",(0,-.662,0),(0,2.935,0),.039)
    bead("rust","post","shade","steel-rusted",(0,.072,0),(.043,.079,.043))
    for j,(sw,y) in enumerate([("sunflower",2.25),("sky",2.42),("cherry",2.60),("grass",2.78)],1):
        bone="finger-"+str(j);u,v,w=k.frame(bone)[1:]
        rot=k.rotation(bone,w,v)
        sec=[{"at":k.point(bone,k.world(bone,(along,0,0))),"rx":.012,"ry":h,"rotation":rot,"exponent":8} for along,h in [(0,.077),(.520,.077),(.535,.11),(.65,.004)]]
        k._both("arrow-"+str(j),bone,sw,"sign-foil-weathered","body",sec,k.world(bone,(.32,0,0)),None)
        bead("clamp-"+str(j),"clamp-"+str(j),"ink","aluminium-cast-coated",(0,y,0),(.055,.039,.055))
        for h in range(pick(3,2,1,1)):
            bar("mark-"+str(j)+str(h),bone,"cream","sign-foil-weathered",k.world(bone,(.10+h*.113,.008,.013)),k.world(bone,(.17+h*.113,.008,.013)),.007)
    for j in range(pick(3,2,1,0)):bead("sticker-"+str(j),"post","cherry","sign-foil-sprayed",(.038,1.31+j*.102,0),(.003,.032,.018))
    k.publish("Four coloured arrow fingers point away from a stickered park post.","Vier farbige Pfeile weisen von einem beklebten Parkpfosten weg.",[["Three sign marks and three stickers.","Drei Schildmarken und drei Aufkleber."],["Two sign marks and two stickers.","Zwei Schildmarken und zwei Aufkleber."],["One mark and one sticker.","Eine Marke und ein Aufkleber."],["One broad mark per finger.","Eine breite Marke je Wegweiser."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
