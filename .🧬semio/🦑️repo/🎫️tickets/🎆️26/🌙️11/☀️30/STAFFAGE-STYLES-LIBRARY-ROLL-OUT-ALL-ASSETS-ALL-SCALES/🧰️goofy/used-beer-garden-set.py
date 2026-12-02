"""🎨 A fresh gold bench faces a weathered table with chipped green trestles."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/used-beer-garden-set",scale,pen={50:.10,100:.075,200:.045,500:.028}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for tag,x,h,half,z0 in [("table",0,.746,.251,.800),("bench-front",.433,.466,.124,.850),("bench-rear",-.433,.466,.124,.850)]:
        mat="spruce-fresh" if tag=="bench-front" else "spruce-weathered"
        box(tag+"-board",tag,"sunflower" if tag=="bench-front" else "shade",mat,x,h,0,half,.024,1.10)
        for side,sg in [("r",-1),("l",1)]:
            f=tag+"-trestle-"+side;z=sg*z0;w=half*.69
            toe=z+sg*(.047 if scale==500 else -.020)
            for j,dx in enumerate([-w,w]):
                k.rope(f+"-upright-"+str(j),f,"grass","steel-painted",(x+1.16*dx,.031,toe),(x+dx,h-.04,z),.021,.020)
                box(f+"-cap-"+str(j),f,"ink" if j else "cherry","polyethylene-black" if j else "steel-rusted",x+1.16*dx,.017,toe,.030,.017,.031)
            k.rope(f+"-foot",f,"grass","steel-painted",(x-1.16*w,.032,toe),(x+1.16*w,.032,toe),.021,.021)
            if scale<=200:
                brace=tag+"-brace-"+side
                k.rope(brace,brace,"cream","steel-galvanised",k.frame(brace)[0],k.world(brace,(.735 if tag=="table" else .469,0,0)),.011,.010)
    k.bead("burn","table","ink","spruce-weathered",(.093,.771,.275),(.022,.003,.036))
    if scale<=100:
        from math import tau,cos,sin
        n=pick(12,9,7,5)
        for j in range(n):
            a=tau*j/n;b=tau*(j+1)/n
            k.rope("beer-ring-"+str(j),"table","cream","spruce-weathered",(-.068+.050*cos(a),.772,.391+.050*sin(a)),(-.068+.050*cos(b),.772,.391+.050*sin(b)),.004,.004)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A fresh gold bench faces a weathered table with chipped green trestles.","Eine frischgoldene Bank steht einem verwitterten Tisch mit abblätternden grünen Böcken gegenüber.")
    details=pick(text("Twelve small strokes around a beer ring.","Zwölf kleine Striche um einen Bierglasrand."),text("Nine ring segments and braces.","Neun Ringsegmente und Streben."),text("Steel braces and a burn mark.","Stahlstreben und ein Brandfleck."),text("Plain trestles, fresh bench and one burn.","Glatte Böcke, frische Bank und ein Brandfleck."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
