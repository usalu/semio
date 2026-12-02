"""🌿 Four-lobed leaf cushions climb a straight tulip-tree bole."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/tulip-tree",scale,pen=None)
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def join(src,end,r,t,sw,mat):
        k.rope(src+"-joint",src,sw,mat,k.frame(src)[0],k.frame(end)[0],r,t)
    k.egg("foot","root-plate","shade","tulip-bark","y",[(0,0,.72,.69),(.48,0,.48,.46),(.86,0,.39,.39)])
    for a,z,r in [("trunk","ld1",.43),("ld1","ld2",.36),("ld2","ld3",.29),("ld3","ld4",.23),("ld4","fol-top",.16)]:join(a,z,r,.72*r,"shade","tulip-bark")
    for j in [1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17][:pick(17,17,15,13)]+[0]:
        f="fol-top" if j==0 else f"fol-l{j}"
        if j:
            a=f"l{j}-a";b=f"l{j}-b"
            join(a,b,.19,.13,"shade","tulip-bark-young");join(b,f,.14,.08,"shade","tulip-bark-young")
        x,y,z=k.frame(f)[0];r=2.14 if 0<j<12 else 1.33
        k.bead(f,f,"grass","tulip-leaf-shade",(x,y+.56,z),(r,.91*r,1.04*r))
        for n,(dx,dz) in enumerate([(-.66,-.42),(.66,.42),(-.42,.66),(.42,-.66)][:pick(4,3,2,2)]):
            k.bead(f+"-lobe-"+str(n),f,"grass","tulip-leaf-sun",(x+r*dx,y+1.12,z+r*dz),(.65*r,.63*r,.64*r))
        if scale<=100 and j%2==0:k.bead(f+"-cup",f,"sunflower","tulip-leaf-sun",(x,y+1.48,z+.52*r),(.43*r,.36*r,.41*r))
    k.carried()
    k.finish()
    story=text("Four-lobed leaf cushions climb a straight tulip-tree bole.","Vierlappige Blattpolster steigen am geraden Tulpenbaumstamm empor.")
    details=pick(text("Four lobes and gold cups.","Vier Lappen und goldene Kelche."),text("Three rounded lobes.","Drei gerundete Lappen."),text("Fifteen crowned branches.","Fünfzehn bekrönte Äste."),text("Thirteen crowned branches.","Dreizehn bekrönte Äste."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
