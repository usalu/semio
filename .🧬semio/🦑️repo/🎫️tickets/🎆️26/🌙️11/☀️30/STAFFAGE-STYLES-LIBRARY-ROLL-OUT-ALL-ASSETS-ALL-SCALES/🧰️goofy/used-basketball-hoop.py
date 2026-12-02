"""🎨 A green hinged post holds a cream backboard, cherry hoop and a net with one loose chain."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-basketball-hoop",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    from math import tau,cos,sin
    box("footing","footing","shade","concrete-weathered",0,.029,0,.199,.029,.198)
    box("base","hinge","cherry","steel-galvanised-rusty",0,.075,0,.133,.019,.132)
    k.egg("post","pole","grass","steel-powder-coated","y",[(.092,0,.064,.064),(.26,0,.058,.058),(3.554,0,.057,.057)])
    k.rope("arm","arm","grass","steel-powder-coated",(0,3.55,0),(1.241,3.55,0),.059,.047)
    k.rope("strut","arm","grass","steel-powder-coated",(.012,2.77,0),(1.050,3.52,0),.035,.035)
    box("board","board","cream","steel-perforated",1.25,3.35,0,.016,.449,.599)
    for j,z in enumerate([-.241,.241]):box("target-side-"+str(j),"board","cherry","steel-perforated",1.269,3.252,z,.003,.161,.012)
    for j,y in enumerate([3.098,3.412]):box("target-rail-"+str(j),"board","cherry","steel-perforated",1.269,y,0,.003,.012,.250)
    k.rope("mount","ring","cherry","steel-ring-painted",(1.265,3.040,0),(1.415,3.040,0),.024,.023)
    n=pick(16,12,10,8)
    for j in range(n):
        a=tau*j/n;b=tau*(j+1)/n
        def rim(t):return (1.634+.228*cos(t),3.037-.008*cos(t),.228*sin(t))
        k.rope("rim-"+str(j),"ring","cherry","steel-ring-painted",rim(a),rim(b),.012,.012)
        if j%2==0:
            end=(1.634+.118*cos(b),2.614 if j else 2.533,.118*sin(b))
            k.rope("net-"+str(j),"net","sky","chain-galvanised",rim(a),end,.008,.007)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A green hinged post holds a cream backboard, cherry hoop and a net with one loose chain.","Ein grüner Klapppfosten trägt ein helles Brett, einen roten Ring und ein Netz mit einer losen Kette.")
    details=pick(text("Sixteen rim arcs and eight chain strands.","Sechzehn Ringbögen und acht Kettenstränge."),text("Twelve arcs.","Zwölf Bögen."),text("Ten arcs.","Zehn Bögen."),text("Eight robust arcs.","Acht kräftige Bögen."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
