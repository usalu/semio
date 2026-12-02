"""🎨 A golden timber bed holds a blue three-piece mattress and a cream pillow."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/single-bed",scale,pen={50:.10,100:.075,200:.045,500:.028}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for i,(x,z) in enumerate([(.095,-.426),(.095,.426),(2.025,-.426),(2.025,.426)]):
        box("leg-"+str(i),"frame","shade","pine-timber",x,.131,z,.056,.131,.055)
    box("headboard","frame","sunflower","pine-timber",.045,.576,0,.045,.374,.501)
    box("footboard","frame","sunflower","pine-timber",2.079,.365,0,.041,.161,.501)
    for i,z in enumerate([-.465,.465]):box("rail-"+str(i),"frame","sunflower","pine-timber",1.059,.282,z,.98,.080,.040)
    for part,x,rx in [("head",.433,.348),("mid",1.081,.300),("foot",1.707,.326)]:
        box("deck-"+part,"slat-"+part,"shade","birch-slat",x,.259,0,rx,.025,.449)
        box("foam-"+part,"mat-"+part,"sky","cold-foam",x,.377,0,rx,.096,.441)
    k.bead("pillow","mat-head","cream","quilted-cover",(.36,.508,0),(.21,.068,.333))
    for j in range(pick(5,3,2,1)):
        x=1.48+j*.094
        box("quilt-band-"+str(j),"mat-foot","cherry","quilted-cover",x,.471,0,.030,.008,.427)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A golden timber bed holds a blue three-piece mattress and a cream pillow.","Ein goldener Holzbettrahmen trägt eine dreiteilige blaue Matratze und ein helles Kissen.")
    details=pick(text("Five thin quilt stripes.","Fünf dünne Steppstreifen."),text("Three quilt stripes.","Drei Steppstreifen."),text("Two quilt stripes.","Zwei Steppstreifen."),text("One bright quilt stripe.","Ein heller Steppstreifen."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
