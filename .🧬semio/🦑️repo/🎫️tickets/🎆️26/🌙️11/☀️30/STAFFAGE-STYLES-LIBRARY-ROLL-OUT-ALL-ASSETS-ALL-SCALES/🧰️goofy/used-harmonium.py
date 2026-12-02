"""🎨 A walnut pedal organ has a scalloped gold crest, a bank of ivory keys and two worn green treadles."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-harmonium",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("back-chest","case","shade","veneered-softwood",.137,.53,0,.136,.514,.563)
    for j,z in enumerate([-.578,.578]):
        box("pilaster-"+str(j),"case","shade","veneered-softwood",.253,.501,z,.248,.497,.033)
        box("toe-"+str(j),"case","shade","beech",.249,.032,z,.249,.032,.034)
    box("console","case","sunflower","veneered-softwood",.361,.674,0,.159,.041,.568)
    box("ivory-bank","case","cream","celluloid",.442,.719,0,.086,.009,.516)
    count=pick(24,18,12,8)
    for j in range(count):
        z=-.486+.972*j/(count-1)
        if j%7 not in (2,6):box("sharp-"+str(j),"case","ink","ebonised-wood",.407,.731,z,.045,.009,.011)
    box("fallboard","fall","shade","veneered-softwood",.365,.797,0,.026,.057,.538)
    box("lid","lid","shade","veneered-softwood",.21,.992,0,.19,.018,.605)
    box("music-desk","desk","cherry","veneered-softwood",.331,1.039,0,.022,.031,.31)
    for j,z in enumerate([-.38,-.24,0,.24,.38]):
        k.bead("crest-"+str(j),"case","sunflower","beech",(.055,1.066-.080*abs(z),z),(.034,.083-.065*abs(z),.135))
    for j in range(pick(10,8,6,4)):
        z=-.431+j*.862/(pick(10,8,6,4)-1)
        k.bead("stop-"+str(j),"stops","cream","beech",(.413,.903,z),(.023,.017,.024))
    for side,z in [("l",.171),("r",-.171)]:
        box("pump-"+side,"treadle-"+side,"grass","wool-carpet",.328,.088,z,.136,.023,.098)
        k.rope("strap-"+side,"strap-"+side,"ink","leather",(.219,.10,z),(.155,.322,z),.015,.009)
        box("bellows-"+side,"exhauster-"+side,"cherry","rubber-cloth",.211,.325,z,.10,.032,.104)
    box("label","case","cream","paper-label",.495,.642,.43,.005,.021,.043)
    if scale<=200:
        k.carried()
        k.finish()
    story=text("A walnut pedal organ has a scalloped gold crest, a bank of ivory keys and two worn green treadles.","Ein Nussbaumharmonium trägt einen goldenen Zieraufsatz, helle Tasten und zwei abgetretene grüne Pedale.")
    details=pick(text("Ten stop knobs and groups of short black keys.","Zehn Registerzüge und Gruppen kurzer schwarzer Tasten."),text("Eight stops and two pump straps.","Acht Züge und zwei Pumpenriemen."),text("Six stops and a scalloped crest.","Sechs Züge und ein geschwungener Aufsatz."),text("Four stops remain in the volume.","Vier Züge bleiben im Volumen."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
