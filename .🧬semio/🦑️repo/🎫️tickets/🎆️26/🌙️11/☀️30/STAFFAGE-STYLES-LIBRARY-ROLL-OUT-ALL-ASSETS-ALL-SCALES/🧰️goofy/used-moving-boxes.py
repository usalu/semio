"""🎨 Three slightly battered cartons tower over a flattened fourth, with broad packing tape, dark handholes and crossed-out labels."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-moving-boxes",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("flattened","flat-box","shade","kraft-board-worn",0,.007,0,.480,.007,.35)
    for i,(bottom,top,sw) in enumerate([(.014,.356,"shade"),(.356,.709,"sunflower"),(.710,1.055,"shade")]):
        b="box-"+str(i+1);x=[0,-.005,0][i];z=[0,.006,-.003][i]
        box("carton-"+str(i),b,sw,"kraft-board",x,(bottom+top)/2,z,.306,(top-bottom)/2,.172)
        box("label-"+str(i),b,"cream","paper-label",.305+x,top-.109,z-.038,.0018,.048,.077)
        if scale<=200:k.rope("marker-"+str(i),b,"ink","paper-label",(.309+x,top-.138,z-.10),(.309+x,top-.079,z+.019),.005,.004)
        k.bead("handhole-"+str(i),b,"ink","kraft-board-worn",(-.307+x,top-.077,z),(.002,.019,.053))
        if i<2:box("edge-tape-"+str(i),b,"cream","packing-tape",x,top-.012,.171+z,.048,.012,.002)
    for side,z in [("l",.083),("r",-.083)]:box("top-flap-"+side,"flap-"+side,"sunflower","kraft-board",0,1.059,z,.301,.004,.082)
    for side,x in [("f",.219),("b",-.219)]:box("end-flap-"+side,"flap-"+side,"shade","kraft-board",x,1.052,0,.080,.003,.164)
    box("seam-tape","flap-l","cream","packing-tape",0,1.064,.010,.304,.001,.012)
    for j in range(pick(3,2,1,0)):
        k.rope("crease-"+str(j),"box-1","ink","kraft-board-worn",(-.22+.087*j,.088,.173),(-.143+.087*j,.064+.008*j,.173),.003,.002)
    if scale<=200:
        k.carried()
        k.finish()
    story=text("Three slightly battered cartons tower over a flattened fourth, with broad packing tape, dark handholes and crossed-out labels.","Drei leicht zerbeulte Kartons türmen sich über einem flachgelegten vierten, mit breitem Klebeband, dunklen Grifflöchern und gestrichenen Etiketten.")
    details=pick(text("Three creases, handholes and struck labels.","Drei Knicke, Grifflöcher und gestrichene Etiketten."),text("Two creases and a divided top.","Zwei Knicke und ein geteilter Deckel."),text("One crease and broad labels.","Ein Knick und breite Etiketten."),text("Box volumes and four movable flaps.","Kartonvolumen und vier bewegliche Laschen."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
