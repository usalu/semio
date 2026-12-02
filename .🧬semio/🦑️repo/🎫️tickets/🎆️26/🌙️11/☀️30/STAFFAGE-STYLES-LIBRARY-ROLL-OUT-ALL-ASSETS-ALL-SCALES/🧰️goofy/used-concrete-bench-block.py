"""🎨 Five timber strips crown a low concrete block with a mossy cheek and two rust-red lifting eyes."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🛋️furniture/used-concrete-bench-block",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("block","block","cream","concrete-weathered",1,.203,0,1,.203,.25)
    for i,z in enumerate([-.193,-.097,0,.097,.193]):
        box("timber-"+str(i),"battens","shade","robinia-greyed",1,.426,z,.806,.023,.043)
    k.bead("algae","block","grass","algae-biofilm",(1.050,.121,-.247),(.701,.087,.007))
    for j,x in enumerate([.118,1.882]):
        k.bead("rust-"+str(j),"block","cherry","concrete-weathered",(x,.405,0),(.051,.004,.046))
        k.bead("eye-"+str(j),"block","ink","steel-galvanised",(x,.408,0),(.022,.005,.021))
    for j,x in enumerate([.32,.68,1.17,1.61][:pick(4,3,2,0)]):
        k.rope("check-"+str(j),"battens","cream","robinia-greyed",(x,.450,.189),(x+.061+.015*j,.450,.196),.004,.003)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Five timber strips crown a low concrete block with a mossy cheek and two rust-red lifting eyes.","Fünf Holzleisten krönen einen niedrigen Betonblock mit moosiger Wange und zwei rostroten Hebeösen.")
    details=pick(text("Four timber checks.","Vier Holzrisse."),text("Three checks.","Drei Holzrisse."),text("Two checks.","Zwei Holzrisse."),text("Five broad battens.","Fünf breite Latten."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
