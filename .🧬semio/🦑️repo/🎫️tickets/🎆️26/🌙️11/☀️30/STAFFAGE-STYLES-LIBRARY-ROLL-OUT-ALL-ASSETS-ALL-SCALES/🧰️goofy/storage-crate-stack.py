"""🎨 Five bright nesting crates sit rim to rim with hand openings and raised ribs."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/storage-crate-stack",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for i,c in enumerate(["sky","cherry","sunflower","grass","sky"]):
        f="crate-"+str(i+1);y=.30*i
        box(f+"-floor",f,c,"hdpe-crate",0,y+.016,0,.260,.016,.165)
        for j,z in enumerate([-.179,.179]):
            box(f+"-side-"+str(j),f,c,"hdpe-crate",0,y+.145,z,.282,.127,.013)
            box(f+"-rim-"+str(j),f,c,"hdpe-crate",0,y+.284,z*1.04,.300,.016,.014)
            for h in range(pick(4,3,2,0)):
                box(f+"-rib-"+str(j)+str(h),f,"shade","hdpe-crate",-.213+.106*h,y+.149,z*1.081,.006,.107,.004)
        for j,x in enumerate([-.282,.282]):
            box(f+"-end-"+str(j),f,c,"hdpe-crate",x,y+.120,0,.012,.101,.179)
            for h,z in enumerate([-.121,.121]):box(f+"-cheek-"+str(j)+str(h),f,c,"hdpe-crate",x,y+.253,z,.015,.037,.060)
            box(f+"-grip-"+str(j),f,c,"hdpe-crate",x,y+.287,0,.017,.013,.185)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Five bright nesting crates sit rim to rim with hand openings and raised ribs.","Fünf bunte Stapelkisten stehen Rand an Rand mit Grifflöchern und erhabenen Rippen.")
    details=pick(text("Four shell ribs.","Vier Kastenrippen."),text("Three shell ribs.","Drei Kastenrippen."),text("Two shell ribs.","Zwei Kastenrippen."),text("Broad hand slots.","Breite Griffschlitze."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
