"""🎨 A blue inverted hoop has friendly gold bends and a red low cross rail."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/bicycle-stand",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    from math import pi,cos,sin
    for f,x in [("leg-left",-.351),("leg-right",.351)]:
        k.egg(f,f,"sky","galv-steel","y",[(0,x,.024,.024),(.028,x,.024,.024),(.599,x,.024,.024)])
    for f,x,ang in [("bend-left",-.171,pi),("bend-right",.171,pi/2)]:
        n=pick(8,6,4,3)
        for j in range(n):
            a=ang-j*pi/(2*n);b=a-pi/(2*n)
            k.rope(f+str(j),f,"sunflower","galv-steel",(x+.180*cos(a),.596+.180*sin(a),0),(x+.180*cos(b),.596+.180*sin(b),0),.024,.024)
    k.rope("crown","top-rail","sky","galv-steel",(-.171,.776,0),(.171,.776,0),.024,.024)
    k.rope("cross","crossbar","cherry","galv-steel",(-.345,.400,0),(.345,.400,0),.020,.020)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A blue inverted hoop has friendly gold bends and a red low cross rail.","Ein blauer umgekehrter Bügel hat goldene Bögen und eine rote Querstrebe.")
    details=pick(text("Eight sections per elbow.","Acht Segmente je Bogen."),text("Six sections per elbow.","Sechs Segmente je Bogen."),text("Four sections per elbow.","Vier Segmente je Bogen."),text("Three bold bends.","Drei kräftige Bogensegmente."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
