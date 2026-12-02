"""🎨 A ladder bookcase folds its five pale shelves between red pine rails on a blue blanket."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🛋️furniture/used-folding-bookcase-ladder",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("blanket","blanket","sky","felt-blanket",.80,.006,0,.25,.006,.45)
    for j,z in enumerate([-.275,.275]):
        k.rope("front-rail-"+str(j),"ladder","cherry","pine-aged",(.33,.018,z),(.050,1.779,z),.020,.021)
        k.rope("rear-rail-"+str(j),"rear","shade","pine-aged",(.027,.018,z),(.056,1.761,z),.018,.021)
        k.bead("pin-"+str(j),"ladder","cream","steel-zinc",(.056,1.759,z*1.065),(.019,.019,.012))
    for j,(f,x,y,h) in enumerate([("shelf-1",.29,.251,.15),("shelf-2",.235,.611,.124),("shelf-3",.188,.911,.097),("shelf-4",.142,1.211,.076),("shelf-5",.095,1.511,.052)]):
        box(f,f,"sunflower" if j>1 else "shade","pine-board",x-h+.006,y,0,h,.012,.270)
        if j<pick(5,4,2,0):box(f+"-cleat","rear","cream","beech",.035,y-.024,0,.018,.012,.266)
    box("anchor","wall-anchor","cream","pine-raw",.014,1.713,0,.014,.028,.064)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A ladder bookcase folds its five pale shelves between red pine rails on a blue blanket.","Ein Leiterregal klappt fünf helle Böden zwischen roten Kiefernholmen über einer blauen Decke ein.")
    details=pick(text("Five rear cleats.","Fünf hintere Leisten."),text("Four rear cleats.","Vier hintere Leisten."),text("Two rear cleats.","Zwei hintere Leisten."),text("Plain graduated shelves.","Glatte gestufte Böden."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
