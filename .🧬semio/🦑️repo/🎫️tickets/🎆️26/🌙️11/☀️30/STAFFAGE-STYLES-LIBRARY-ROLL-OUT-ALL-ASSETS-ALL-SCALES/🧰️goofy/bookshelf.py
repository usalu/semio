"""🎨 Five golden shelves stand between blue cheeks and a cream back."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/bookshelf",scale,pen={50:.10,100:.075,200:.045,500:.028}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for i,x in enumerate([.019,.781]):box("cheek-"+str(i),"frame","sky","melamine-chipboard",x,.90,0,.019,.90,.151)
    box("back","frame","cream","hardboard-back",.40,.90,.141,.373,.884,.010)
    for part,y in [("plinth",.050),("cap",1.779)]:box(part,"frame","sky","melamine-chipboard",.40,y,0,.383,.020,.15)
    for j in range(1,6):
        f=f"shelf-{j}";x,y,z=k.frame(f)[0]
        for tag,xx in [("l",.206),("r",.594)]:
            box(f+"-"+tag,f+"-"+tag,"sunflower","melamine-chipboard",xx,y,0,.192,pick(.016,.017,.021,.025),.145)
        if scale<=100:
            for tag,xx in [("l",.045),("r",.755)]:k.bead(f+"-pin-"+tag,f+"-"+tag,"ink","zinc-plated-steel",(xx,y-.017,-.124),(.009,.009,.009))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Five golden shelves stand between blue cheeks and a cream back.","Fünf goldene Regalböden stehen zwischen blauen Wangen vor heller Rückwand.")
    details=pick(text("Five divided shelves with paired dark pins.","Fünf geteilte Böden mit dunklen Stiften."),text("Thicker boards with paired pins.","Dickere Böden mit Stiftpaaren."),text("Broad plain boards.","Breite glatte Böden."),text("Five thick golden bars.","Fünf dicke goldene Balken."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
