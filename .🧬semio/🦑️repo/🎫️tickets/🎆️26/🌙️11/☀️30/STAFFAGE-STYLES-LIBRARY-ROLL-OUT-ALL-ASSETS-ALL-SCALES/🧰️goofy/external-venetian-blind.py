"""🎨 Sunflower slats hang over a tall blue window"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/external-venetian-blind",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("window","facade","sky","glass",-.06,1.31,0,.026,1.28,.556)
    for j,z in enumerate((-.573,.573)):
        box("reveal-"+str(j),"facade","cream","masonry",-.09,1.375,z,.18,1.375,.03)
    box("head","box","cherry","aluminium",.006,2.55,0,.144,.20,.599)
    box("foot","bottom-rail","shade","aluminium",.087,.978,0,.049,.026,.555)
    step=pick(1,2,3,4)
    for j in range(0,18,step):
        b="slat-"+str(j)
        x,y,z=k.frame(b)[0]
        box("leaf-"+str(j),b,"sunflower","aluminium",x,y,z,.044,.015+.004*step,.55)
        if scale==50:
            box("lip-"+str(j),b,"cream","aluminium",x+.037,y+.009,z,.008,.009,.545)
    k.publish("Sunflower slats hang over a tall blue window","Sonnengelbe Lamellen hängen vor einem hohen blauen Fenster",[["18 visible slats.","18 sichtbare Lamellen."],["9 visible slats.","9 sichtbare Lamellen."],["6 visible slats.","6 sichtbare Lamellen."],["5 visible slats.","5 sichtbare Lamellen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
