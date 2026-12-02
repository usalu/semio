"""🎨 A little sky-blue cup carries cream wax and a pointed gold flame with a red heart."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/tealight",scale,pen={50:.016,100:.010,200:.006,500:.004}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    k.egg("cup","cup","sky","aluminium-cup","y",[(0,0,.017,.017),(.002,0,.0186,.0186),(.0154,0,.019,.019),(.0162,0,.019,.019)])
    k.egg("wax","wax","cream","paraffin","y",[(.0144,0,.0176,.0176),(.0165,0,.0180,.0180)])
    k.rope("wick","wick","ink","wick-cotton",(0,.015,0),(.0006,.020,0),.0014,.0010)
    k.egg("flame","flame-body","sunflower","flame","y",[(.0185,0,.0009,.0009),(.0225,-.0005,.0048,.0041),(.0276,0,.0053,.0045),(.035,.001,.0028,.0022),(.0405,.0021,.0002,.0002)])
    if scale<=200:k.bead("heart","flame-body","cherry","flame",(0,.024,-.0027),(.0028,.0041,.0020))
    if scale<=100:k.bead("melt","wax","sunflower","paraffin",(.002,.0167,0),(.006,.0007,.005))
    if scale==50:k.bead("spark","flame-tip","cream","flame",(.0002,.034,-.0017),(.0008,.0016,.0006))
    if scale<=200:
        k.carried()
        k.finish()
    story=text("A little sky-blue cup carries cream wax and a pointed gold flame with a red heart.","Ein hellblaues Schälchen trägt helles Wachs und eine spitze goldene Flamme mit rotem Kern.")
    details=pick(text("Wax pool and tip light.","Wachspfütze und Spitzenlicht."),text("Small wax pool.","Kleine Wachspfütze."),text("Flame with red core.","Flamme mit rotem Kern."),text("Single gold flame.","Einzelne goldene Flamme."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
