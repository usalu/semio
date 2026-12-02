"""🌿 Three nodding yellow flower wheels share a low soil mound."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🌳️vegetation/sunflower",scale,pen={50:.09,100:.07,200:.045,500:.032}[scale])
    def pick(*values):
        return values[(50,100,200,500).index(scale)]
    b, loft, h = k.own_bead, k.own, k.noodle
    from math import cos,sin,tau
    k.egg("bed","root-plate","shade","sunflower-soil","y",[(0,0,.32,.28),(.035,0,.35,.30),(.072,.01,.23,.22)])
    for i,side in [(1,1),(2,-1),(3,1)]:
        a=f"stem-{i}a";c=f"stem-{i}b";f=f"head-{i}"
        for src,end in [(a,c),(c,f)]:k.rope(src,src,"grass","sunflower-stem",k.frame(src)[0],k.frame(end)[0],.033,.025)
        x,y,z=k.frame(c)[0]
        for j,(dx,dy,dz) in enumerate([(.22*side,-.16,.14),(-.21*side,.12,-.19),(.17,.33,-.13)][:pick(3,3,2,2)]):
            k.rope(c+"-petiole-"+str(j),c,"grass","sunflower-stem",(x,y+dy-.048,z),(x+dx,y+dy,z+dz),.025,.014)
            k.bead(c+"-leaf-"+str(j),c,"grass","sunflower-leaf",(x+dx,y+dy,z+dz),(.19,.084,.15))
        x,y,z=k.frame(f)[0];r=.173 if i==1 else .146
        k.bead(f+"-disc",f,"shade","sunflower-disc",(x,y,z),(.14,.14,.071))
        nr=pick(12,10,8,6)
        for j in range(nr):
            a=tau*j/nr
            k.bead(f+"-ray-"+str(j),f,"sunflower","sunflower-ray",(x+r*cos(a),y+r*sin(a),z+.009),(.079,.081,.043))
        if scale<=100:
            for j,(dx,dy) in enumerate([(-.051,.028),(.035,-.028),(.039,.042)][:pick(3,2,0,0)]):
                k.bead(f+"-seed-"+str(j),f,"cream","sunflower-disc",(x+dx,y+dy,z+.064),(.019,.019,.012))
    details=pick(text("Twelve rays with three seed lights.","Zwölf Strahlen mit drei hellen Kernen."),text("Ten rays with two seed lights.","Zehn Strahlen mit zwei hellen Kernen."),text("Eight large rays per disc.","Acht große Strahlen pro Scheibe."),text("Six golden lobes per disc.","Sechs goldene Lappen pro Scheibe."))
    k.carried()
    k.finish()
    story = text("Three nodding yellow flower wheels share a low soil mound.","Drei nickende gelbe Blütenräder wachsen auf einem niedrigen Erdhügel.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and fine veins.", "Oberflächenstruktur und feinste Adern."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
