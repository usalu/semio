"""🎨 Three cherry vessels sit in an open steel cage"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/used-expansion-vessels",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("deck","cage","shade","galvanised-weathered",.62,.077,0,.62,.077,.41)
    for i,x in enumerate((.029,1.211)):
        for j,z in enumerate((-.392,.392)):
            bar("post-"+str(i)+str(j),"cage","sky","galvanised-weathered",(x,.14,z),(x,.948,z),.021)
    for i,z in enumerate((-.39,.39)):
        bar("rim-"+str(i),"cage","sky","galvanised-weathered",(.03,.95,z),(1.21,.95,z),.02)
    for i,(b,x,y,z,rx,ry) in enumerate((("vessel-80",.32,.52,-.122,.246,.35),("vessel-50",.74,.47,.170,.192,.295),("vessel-35",.994,.431,-.175,.166,.253))):
        bead("tank-"+str(i),b,"cherry","powder-red",(x,y,z),(rx,ry,rx))
        bead("cap-"+str(i),b,"cream","pe-cap",(x,y+ry,z),(.041,.032,.041))
    n=pick(6,5,4,3)
    for j in range(n):
        x=.11+j*1.00/(n-1)
        bar("wire-"+str(j),"cage","shade","mesh-wire",(x,.16,-.398),(x,.93,-.398),.009)
    k.publish("Three cherry vessels sit in an open steel cage","Drei kirschrote Gefäße sitzen in einem offenen Stahlkorb",[["6 front cage wires.","6 vordere Gitterstäbe."],["5 front cage wires.","5 vordere Gitterstäbe."],["4 front cage wires.","4 vordere Gitterstäbe."],["3 front cage wires.","3 vordere Gitterstäbe."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
