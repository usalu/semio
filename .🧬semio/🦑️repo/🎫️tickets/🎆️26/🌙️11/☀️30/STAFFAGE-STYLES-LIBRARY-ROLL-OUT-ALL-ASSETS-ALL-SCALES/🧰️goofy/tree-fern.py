"""🌿 A shaggy pillar lifts a pinwheel of feathered fronds."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/tree-fern",scale,pen={200:.09,500:.045}.get(scale))
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def join(src,end,r,t,sw,mat):
        k.rope(src+"-joint",src,sw,mat,k.frame(src)[0],k.frame(end)[0],r,t)
    k.egg("foot","root-plate","shade","tree-fern-mantle","y",[(0,0,.32,.30),(.26,0,.28,.26),(.60,0,.21,.21)])
    for a,z in [("trunk-1","trunk-2"),("trunk-2","crown")]:join(a,z,.23,.21,"shade","tree-fern-mantle")
    for j,tag in enumerate(["r1","l1","r2","l2","r3","l3","r4","l4","r5","l5","r6","l6"][:pick(12,10,8,7)]):
        a="fr-"+tag+"a";f="fr-"+tag+"b"
        x,y,z=k.frame(f)[0];dx=1 if x>0 else -1;dz=0
        k.rope(a,a,"grass","tree-fern-stem",k.frame(a)[0],(x,y,z),.075,.061)
        k.rope(f,f,"grass","tree-fern-frond",(x,y,z),(x+1.00*dx,y-.23,z),.094,.035)
        for n in range(pick(4,3,2,2)):
            u=.18+n*.22
            for side in (-1,1):
                px,pz=x+u*dx,z+u*dz
                label=f+"-pinna-"+str(n)+("l" if side<0 else "r")
                k.rope(label,f,"grass","tree-fern-frond",(px,y-.19*u,pz),(px+.29*dx-.33*side*dz,y+.07-.30*u,pz+.29*dz+.33*side*dx),.088,pick(.045,.054,.064,.08))
    k.bead("crozier","crown","grass","tree-fern-frond",(0,4.84,0),(.20,.57,.21))
    k.carried()
    k.finish()
    story=text("A shaggy pillar lifts a pinwheel of feathered fronds.","Eine zottige Säule trägt ein Windrad aus gefiederten Wedeln.")
    details=pick(text("Four paired pinnae per frond.","Vier Fiederpaare pro Wedel."),text("Three paired pinnae.","Drei Fiederpaare."),text("Eight fronds with paired tips.","Acht Wedel mit paarigen Spitzen."),text("Seven broad fronds.","Sieben breite Wedel."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
