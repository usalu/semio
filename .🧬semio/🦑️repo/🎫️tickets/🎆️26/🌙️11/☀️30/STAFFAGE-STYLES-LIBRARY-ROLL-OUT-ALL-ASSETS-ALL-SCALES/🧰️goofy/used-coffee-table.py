"""🎨 A sun-faded coffee table rests upside down on a blue blanket atop a depot table."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🛋️furniture/used-coffee-table",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("depot-top","depot-table","shade","melamine-chipboard",0,.729,0,.4,.017,.6)
    for i,x in enumerate([-.36,.36]):
        for j,z in enumerate([-.56,.56]):
            box("depot-leg-"+str(i)+str(j),"depot-table","ink","powder-coated-steel",x,.356,z,.025,.356,.025)
    box("felt","blanket","sky","felt-blanket",0,.749,0,.361,.003,.576)
    box("pale-top","table","sunflower","veneered-chipboard",0,.765,0,.300,.013,.550)
    for i,x in enumerate([-.247,.247]):
        for j,z in enumerate([-.5,.5]):
            k.egg("oak-leg-"+str(i)+str(j),"frame","shade","oak-solid","y",[(.776,x,.031,.033),(.826,x,.035,.034),(1.182,x,.027,.028),(1.201,x,.025,.026)],exponent=4,cz=z)
        box("apron-"+str(i),"frame","cherry","oak-solid",x,.811,0,.017,.031,.501)
    box("low-shelf","shelf","shade","veneered-chipboard",0,1.083,0,.258,.012,.51)
    from math import tau,cos,sin
    n=pick(12,9,6,0)
    for j in range(n):
        a=tau*j/n;b=tau*(j+1)/n
        k.rope("ring-"+str(j),"table","shade","veneered-chipboard",(.110+.046*cos(a),.751,.270+.046*sin(a)),(.110+.046*cos(b),.751,.270+.046*sin(b)),.003,.003)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A sun-faded coffee table rests upside down on a blue blanket atop a depot table.","Ein ausgeblichener Couchtisch liegt umgedreht auf einer blauen Decke auf dem Lagertisch.")
    details=pick(text("Twelve small strokes in a cup ring.","Zwölf Striche im Tassenring."),text("Nine cup-ring segments.","Neun Ringsegmente."),text("Six cup-ring segments.","Sechs Ringsegmente."),text("Plain pale tabletop.","Glatte ausgebleichte Platte."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
