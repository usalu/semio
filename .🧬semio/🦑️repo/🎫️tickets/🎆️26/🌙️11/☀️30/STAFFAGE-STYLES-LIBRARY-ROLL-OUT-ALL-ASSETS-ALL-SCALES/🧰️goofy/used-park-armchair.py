"""🎨 A moss-green park armchair has rusty feet, bright rubbed arm tips and punctured seat plates."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🛋️furniture/used-park-armchair",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for j,z in enumerate([-.256,.256]):
        for f,x,y,xx in [("leg-rear",.023,.599,.075),("leg-front",.588,.603,.503)]:
            k.rope(f+"-shoe-"+str(j),f,"cherry","rusted-steel",(x,.015,z*1.12),(x+.008,.075,z*1.09),.014,.016)
            k.rope(f+"-rail-"+str(j),f,"grass","painted-steel",(x+.008,.075,z*1.09),(xx,y,z),.016,.016)
        k.rope("arm-"+str(j),"armrest","grass","painted-steel",(.077,.601,z),(.446,.609,z),.016,.017)
        k.rope("worn-tip-"+str(j),"armrest","cream","bare-steel",(.446,.609,z),(.505,.602,z),.017,.017)
    box("seat","seat","grass","perforated-sheet",.300,.396,0,.222,.013,.242)
    for j,(x,y) in enumerate([(.095,.518),(.060,.700)]):
        box("back-panel-"+str(j),"back","grass","perforated-sheet",x,y,0,.015,.101,.241)
    n=pick(6,4,3,1)
    for i in range(n):
        for j,y in enumerate([.512,.700]):
            k.bead("hole-"+str(i)+str(j),"back","ink","perforated-sheet",(.112 if j==0 else .077,y,-.177+(.354*i/max(1,n-1))),(.004,.009,.009))
    if scale<=100:box("sticker","back","cream","sticker-paper",.077,.746,.131,.004,.019,.032)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A moss-green park armchair has rusty feet, bright rubbed arm tips and punctured seat plates.","Ein moosgrüner Parksessel hat rostige Füße, blanke Armenden und gelochte Sitzplatten.")
    details=pick(text("Two rows of six dark perforations.","Zwei Reihen mit sechs dunklen Löchern."),text("Four holes per row and sticker.","Vier Löcher je Reihe und Aufkleber."),text("Three marks per row.","Drei Punkte je Reihe."),text("One mark on each plate.","Je ein Punkt pro Platte."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
