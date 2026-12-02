"""🎨 Dark openings punctuate a cream hollow slab"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-hollow-core-slab",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,x in enumerate((.45,5.55)):
        box("skid-"+str(i),"bearer-"+("a" if not i else "b"),"sunflower","softwood",x,.055,0,.12,.055,.70)
    for j,y in enumerate((.125,.324)):
        box("skin-"+str(j),"slab","cream","concrete",3,y,0,3,.019,.60)
    n=pick(7,6,5,4)
    for j in range(n+1):
        z=-.583+j*1.166/n
        box("web-"+str(j),"slab","cream","sawn-concrete",3,.224,z,3,.085,.017)
    for i,x in enumerate((.6,5.4)):
        for j,z in enumerate((.47,-.47)):
            b="bail-"+("a" if i==0 else "b")+"-"+("l" if j==0 else "r")
            bead("eye-"+str(i)+"-"+str(j),b,"cherry","lifting-steel",(x,.347,z),(.048,.023,.02))
    k.publish("Dark openings punctuate a cream hollow slab","Dunkle Öffnungen gliedern die helle Hohlplatte",[["7 hollow cores.","7 Hohlkammern."],["6 hollow cores.","6 Hohlkammern."],["5 hollow cores.","5 Hohlkammern."],["4 hollow cores.","4 Hohlkammern."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
