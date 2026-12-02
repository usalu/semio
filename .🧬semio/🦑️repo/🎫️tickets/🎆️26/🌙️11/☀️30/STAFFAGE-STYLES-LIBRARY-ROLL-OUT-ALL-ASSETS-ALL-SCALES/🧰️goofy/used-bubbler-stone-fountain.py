"""🎨 A blue bead of water crowns a squat granite boulder inside a ring of setts and a gravel basin."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-bubbler-stone-fountain",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    from math import tau,cos,sin
    k.egg("reservoir","shaft","shade","concrete","y",[(-.98,0,.628,.628),(-.928,0,.64,.64),(-.127,0,.64,.64)])
    k.egg("cover","slab","cream","concrete","y",[(-.13,0,.715,.715),(-.054,0,.715,.715)])
    k.egg("gravel","basin","shade","gravel","y",[(-.043,0,.963,.963),(-.011,0,.965,.965)])
    n=pick(24,18,12,8)
    for j in range(n):
        a=tau*j/n;b=tau*(j+.91)/n
        k.rope("sett-"+str(j),"basin","cream","granite-setts",(.957*cos(a),-.006,.957*sin(a)),(.957*cos(b),-.006,.957*sin(b)),.043,.043)
    k.egg("boulder","stone","shade","granite-boulder","y",[(-.053,-.237,.354,.322),(.094,-.232,.416,.358),(.349,-.25,.421,.337),(.598,-.210,.332,.275),(.724,-.178,.180,.144),(.751,-.175,.076,.067)],exponent=2.7)
    k.bead("rim","stone","cream","limescale",(-.175,.748,0),(.066,.010,.061))
    k.bead("dome","bubble","sky","water",(-.175,.765,0),(.050,.041,.048))
    k.bead("hatch","lid","sky","steel-galv",(.588,.003,0),(.133,.013,.142))
    box("pump","pump","grass","stainless",.407,-.773,0,.068,.084,.066)
    for j,x in enumerate([.102,.213,.335][:pick(3,2,1,0)]):k.bead("leaf-"+str(j),"basin","sunflower","leaf-litter",(x,-.002,.514-.061*j),(.037,.006,.020))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A blue bead of water crowns a squat granite boulder inside a ring of setts and a gravel basin.","Eine blaue Wasserperle krönt einen gedrungenen Granitstein in einem Ring aus Pflaster und Kies.")
    details=pick(text("Twenty-four setts and three leaves.","Vierundzwanzig Randsteine und drei Blätter."),text("Eighteen setts and two leaves.","Achtzehn Steine und zwei Blätter."),text("Twelve setts and one leaf.","Zwölf Steine und ein Blatt."),text("Eight broad edges.","Acht breite Randsteine."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
