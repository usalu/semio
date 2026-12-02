"""🎨 A thick golden quilt shows beside the masonry"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/etics-brick-wall-30",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("plaster","root","cream","lime-plaster",.009,.5,0,.009,.5,.5)
    box("brick","root","cherry","solid-brick",.199,.5,0,.181,.5,.50)
    box("glue","root","ink","etics-adhesive",.389,.5,0,.009,.5,.5)
    box("quilt","root","sunflower","mineral-wool",.546,.5,0,.148,.5,.5)
    box("outer-coat","root","cream","mineral-render",.702,.5,0,.008,.5,.50)
    n=pick(5,4,3,2)
    for j in range(n):
        y=(j+.5)/n
        for side in (-1,1):
            bar("wool-tuft-"+str(j)+("l" if side<0 else "r"),"root","cream","mineral-wool",(.43,y-.045,side*.5),(.651,y+.047,side*.5),.008)
        if j and scale<=200:
            box("course-"+str(j),"root","shade","masonry-mortar",.20,j/n,0,.18,.009,.501)
    if scale<=100:
        bead("dowel","root","sky","etics-anchor",(.706,.42,-.22),(.008,.04,.04))
    k.publish("A thick golden quilt shows beside the masonry","Ein dicker goldener Dämmquerschnitt liegt neben dem Mauerwerk",[["5 wool tufts per cut face.","5 Wollsträhnen pro Schnittfläche."],["4 wool tufts per cut face.","4 Wollsträhnen pro Schnittfläche."],["3 wool tufts per cut face.","3 Wollsträhnen pro Schnittfläche."],["2 wool tufts per cut face.","2 Wollsträhnen pro Schnittfläche."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
