"""🎨 A curved run of weathered slats follows green stringers down from the headrest, with pale shoulder and hip boards."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🛋️furniture/used-sun-lounger-bench",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    profile=[(0,.745),(.20,.702),(.48,.519),(.72,.391),(.91,.351),(1.24,.375),(1.58,.383),(1.82,.361),(2,.328)]
    for tag,x,ht in [("head",.50,.469),("foot",1.55,.338)]:
        f="footing-"+tag
        box(f,f,"shade","concrete-c25",x,-.250,0,.115,.250,.400)
        for j,z in enumerate([-.258,.258]):
            box(tag+"-foot-"+str(j),"frame","cherry","steel-rusted",x,.044,z,.037,.044,.036)
            box(tag+"-post-"+str(j),"frame","grass","steel-coated-weathered",x,ht/2+.033,z,.029,ht/2-.022,.027)
    for j,z in enumerate([-.26,.26]):
        for i,((x,y),(xx,yy)) in enumerate(zip(profile,profile[1:])):
            k.rope("stringer-"+str(j)+"-"+str(i),"frame","grass","steel-coated-weathered",(x+.009,y-.057,z),(xx-.009,yy-.057,z),.020,.020)
    n=pick(24,18,12,8)
    for i in range(n):
        x=(i+.5)*2/n
        a,b=next((a,b) for a,b in zip(profile,profile[1:]) if a[0]<=x<=b[0]);y=a[1]+(b[1]-a[1])*(x-a[0])/(b[0]-a[0])
        box("timber-"+str(i),"frame","sunflower" if .20<x<.57 or .91<x<1.18 else "shade","robinia-weathered",x,y,0,.87/n,.023,.349)
    if scale<=100:k.bead("split","frame","ink","robinia-weathered",(.737,.403,.143),(.007,.005,.113))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A curved run of weathered slats follows green stringers down from the headrest, with pale shoulder and hip boards.","Eine geschwungene Folge verwitterter Latten fällt von der Kopfstütze über grüne Träger ab. Helle Bretter markieren Schulter und Hüfte.")
    details=pick(text("Twenty-four separate boards.","Vierundzwanzig einzelne Bretter."),text("Eighteen boards.","Achtzehn Bretter."),text("Twelve broad boards.","Zwölf breite Bretter."),text("Eight broad boards.","Acht breite Bretter."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
