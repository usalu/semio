"""🎨 Four dark louvres shade a warm yellow diffuser on a scratched blue path light."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-bollard-light",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    k.egg("socket","footing","shade","concrete","y",[(-.600,0,.248,.248),(-.568,0,.25,.25),(-.012,0,.25,.25),(0,0,.241,.241)])
    for i,(x,z) in enumerate([(-.074,-.074),(-.074,.074),(.074,-.074),(.074,.074)]):
        k.rope("anchor-"+str(i),"cage","shade","steel-galv",(x,-.418,z),(x,.025,z),.009,.009)
    k.egg("column","bollard","sky","alu-tube","y",[(.004,0,.105,.105),(.044,0,.108,.108),(.124,0,.100,.100),(.16,.003,.095,.099),(.213,0,.10,.10),(.708,0,.10,.10)])
    k.egg("diffuser","head","sunflower","pmma-opal","y",[(.702,0,.081,.081),(.739,0,.089,.089),(.877,0,.082,.082)])
    for j in range(4):
        y=.712+j*.041
        k.egg("louvre-"+str(j),"head","shade","alu-cast","y",[(y,0,.115,.115),(y+.008,0,.115,.115),(y+.024,0,.087,.087)])
    k.bead("cap","head","shade","alu-cast",(0,.886,0),(.106,.014,.106))
    for j in range(pick(4,3,2,0)):
        y=.209+j*.059
        k.rope("scratch-"+str(j),"bollard","cream","alu-tube",(.023,y,-.098),(.048,y+.032,-.089),.003,.003)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Four dark louvres shade a warm yellow diffuser on a scratched blue path light.","Vier dunkle Lamellen beschatten den warmgelben Diffusor einer verkratzten blauen Wegeleuchte.")
    details=pick(text("Four shell scratches.","Vier Gehäusekratzer."),text("Three scratches.","Drei Kratzer."),text("Two scratches.","Zwei Kratzer."),text("Four broad louvres.","Vier breite Lamellen."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
