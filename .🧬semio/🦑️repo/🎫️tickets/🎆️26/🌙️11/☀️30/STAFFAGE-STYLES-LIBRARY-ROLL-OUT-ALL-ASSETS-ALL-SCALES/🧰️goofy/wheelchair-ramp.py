"""🎨 A long cream ramp rises between cherry handrails"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/wheelchair-ramp",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    k.egg("lower-landing","body","cream","concrete","x",[(1.20,.034,.034,.70),(2.7,.035,.035,.70)],12)
    k.egg("incline","body","cream","concrete","x",[(2.69,.035,.035,.70),(10.20,.286,.286,.70)],12)
    box("high-landing","body","cream","concrete",10.95,.286,0,.75,.286,.70)
    n=pick(8,7,6,5)
    for j,z in enumerate((-.651,.651)):
        for i in range(n):
            x=1.27+i*10.36/(n-1)
            rise=max(0,min(1,(x-2.70)/7.50))*.504
            bar("post-"+str(j)+"-"+str(i),"handrail","shade","steel",(x,.067+rise,z),(x,.934+rise,z),.027)
        for i,(l,r,yl,yr) in enumerate(((1.24,2.7,.94,.94),(2.70,10.2,.94,1.444),(10.20,11.65,1.444,1.444))):
            bar("top-"+str(j)+"-"+str(i),"handrail","cherry","steel",(l,yl,z),(r,yr,z),.027)
    k.publish("A long cream ramp rises between cherry handrails","Eine lange helle Rampe steigt zwischen kirschroten Handläufen",[["8 posts per side.","8 Pfosten je Seite."],["7 posts per side.","7 Pfosten je Seite."],["6 posts per side.","6 Pfosten je Seite."],["5 posts per side.","5 Pfosten je Seite."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
