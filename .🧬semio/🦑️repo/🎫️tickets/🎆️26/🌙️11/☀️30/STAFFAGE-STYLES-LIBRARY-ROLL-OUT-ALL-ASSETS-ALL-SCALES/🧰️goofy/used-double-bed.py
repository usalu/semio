"""🎨 Two faded mattresses sit beside their dismantled pine frame and a little bag of bolts."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🛋️furniture/used-double-bed",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("blanket","blanket","shade","moving-blanket",1.180,.003,0,1.20,.003,.900)
    k.bead("bolts","blanket","grass","hardware-bag",(2.245,.033,-.602),(.105,.026,.072))
    for f,z in [("rail-l",.822),("rail-r",-.822),("beam",0)]:
        box(f,f,"sunflower" if z else "shade","pine-aged" if z else "spruce-batten",1.10,.094,z,1.00,.086,.016 if z else .023)
    for tag,z in [("l",.398),("r",-.398)]:
        f="base-"+tag;n=pick(10,8,6,4)
        for j in range(n):
            new=(tag=="r" and j==n//2)
            box(f+"-slat-"+str(j),f,"sunflower" if new else "cream","birch-slat-new" if new else "birch-slat",.159+j*1.88/(n-1),.148,z,.029,.010,.388)
        f="mattress-"+tag
        box(f,f,"sky" if tag=="r" else "cream","ticking-faded",1.103,.376,z,.996,.100,.392)
        if scale<=100:
            for j,x in enumerate([.62,1.58]):box(f+"-handle-"+str(j),f,"cherry","webbing",x,.371,z*1.98,.058,.015,.009)
    for f,x,rx in [("headboard",.463,.371),("footboard",1.897,.228)]:
        box(f,f,"sunflower","pine-aged",x,.213,0,rx,.017,.813)
        for j,z in enumerate([-.837,.837]):box(f+"-post-"+str(j),f,"shade","pine-aged",x,.219,z,rx+.011,.024,.024)
    box("loose-leg","leg","shade","pine-aged",1.207,.207,0,.105,.021,.022)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Two faded mattresses sit beside their dismantled pine frame and a little bag of bolts.","Zwei ausgeblichene Matratzen liegen beim zerlegten Kiefernrahmen und einem kleinen Schraubenbeutel.")
    details=pick(text("Ten slats per frame and fabric handles.","Zehn Latten je Rahmen und Stoffgriffe."),text("Eight slats and red handles.","Acht Latten und rote Griffe."),text("Six slats per frame.","Sechs Latten je Rahmen."),text("Four broad slats.","Vier breite Latten."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
