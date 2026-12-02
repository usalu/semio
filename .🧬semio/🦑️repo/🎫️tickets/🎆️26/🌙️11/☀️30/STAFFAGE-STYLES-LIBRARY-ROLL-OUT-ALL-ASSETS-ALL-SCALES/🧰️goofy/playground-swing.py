"""🎨 A cherry seat hangs between gold chains on a blue double A-frame."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/playground-swing",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for f,x in [("leg-left",0),("leg-right",2)]:
        for j,z in enumerate([-.851,.851]):
            box(f+"-plate-"+str(j),f,"shade","steel-galvanised",x,.010,z,.088,.010,.092)
            k.rope(f+"-"+str(j),f,"sky","steel-galvanised",(x,.035,z),(1,2.447,z),.037,.038)
    for j,z in enumerate([-.851,.851]):k.rope("brace-"+str(j),"brace","cream","steel-galvanised",(.243,.598,z),(1.754,.598,z),.018,.018)
    k.rope("beam","beam","cherry","steel-galvanised",(1,2.452,-.903),(1,2.452,.903),.051,.051)
    for f,z in [("chain-left",-.205),("chain-right",.205)]:
        k.bead(f+"-hanger","beam","shade","aluminium",(1,2.393,z),(.041,.045,.039))
        k.rope(f,f,"sunflower","steel-galvanised",(1,2.366,z),(1,.469,z),.013,.013)
        for j in range(pick(7,5,3,1)):
            k.bead(f+"-link-"+str(j),f,"cream","steel-galvanised",(1,.603+.22*j,z),(.015,.021,.015))
    box("seat","seat","cherry","rubber",1,.459,0,.108,.023,.255)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A cherry seat hangs between gold chains on a blue double A-frame.","Ein roter Sitz hängt zwischen goldenen Ketten an zwei blauen A-Rahmen.")
    details=pick(text("Seven chain glints per side.","Sieben Kettenlichter je Seite."),text("Five chain glints.","Fünf Kettenlichter."),text("Three chain glints.","Drei Kettenlichter."),text("One bright link per chain.","Ein helles Glied je Kette."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
