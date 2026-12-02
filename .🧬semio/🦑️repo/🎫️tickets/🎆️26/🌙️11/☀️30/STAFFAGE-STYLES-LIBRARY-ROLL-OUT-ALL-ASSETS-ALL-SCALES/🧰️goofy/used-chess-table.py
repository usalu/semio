"""🎨 A chipped granite chessboard and two mushroom stools share a long concrete footing."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/used-chess-table",scale,pen={50:.09,100:.066,200:.040,500:.025}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("footing","footing","shade","concrete-weathered",0,-.060,0,1,.100,.45)
    box("column","column","shade","granite-grey",0,.357,0,.149,.305,.149)
    box("slab","top","cream","granite-light",0,.702,0,.350,.040,.350)
    for f,x in [("stool-white",-.68),("stool-black",.68)]:
        k.egg(f+"-stem",f,"shade","granite-grey","y",[(.044,x,.134,.134),(.117,x,.143,.143),(.358,x,.126,.126),(.404,x,.161,.161)],exponent=4)
        box(f+"-cap",f,"sky" if x<0 else "cherry","granite-grey",x,.422,0,.182,.030,.182)
    n=pick(8,8,6,4);step=.400/n
    box("board","top","sunflower","granite-light",0,.743,0,.201,.001,.201)
    for i in range(n):
        for j in range((i%2),n,2):
            box("square-"+str(i)+"-"+str(j),"top","ink","granite-dark",-.20+(i+.5)*step,.745,-.20+(j+.5)*step,.49*step,.001,.49*step)
    if scale<=100:
        k.bead("gum","stool-white","cherry","chewing-gum",(-.711,.454,.102),(.026,.004,.014))
        if scale==50:k.bead("bird-mark","top","cream","guano",(.281,.744,-.184),(.027,.004,.012))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A chipped granite chessboard and two mushroom stools share a long concrete footing.","Eine angeschlagene Schachplatte und zwei pilzförmige Hocker stehen auf einem langen Betonfundament.")
    details=pick(text("Eight ranks, gum and a bird mark.","Acht Reihen, Kaugummi und Vogelfleck."),text("Eight ranks and gum.","Acht Reihen und Kaugummi."),text("Six checker rows.","Sechs Karoreihen."),text("Four checker rows.","Vier Karoreihen."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
