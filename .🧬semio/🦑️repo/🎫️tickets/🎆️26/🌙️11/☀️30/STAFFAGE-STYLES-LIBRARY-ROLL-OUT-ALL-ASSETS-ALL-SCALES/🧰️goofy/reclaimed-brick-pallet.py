"""🎨 Salvaged bricks buckle beneath two blue bands"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🧱️components/reclaimed-brick-pallet",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,z in enumerate((-.32,0,.32)):
        box("runner-"+str(i),"pallet","shade","pallet-softwood",.6,.049,z,.6,.049,.066)
    box("deck","pallet","sunflower","pallet-softwood",.6,.116,0,.599,.027,.397)
    n=pick(7,6,4,3)
    h=1.04/n
    for j in range(n):
        b="stack" if j<n-2 else ("layer-14" if j==n-2 else "layer-16")
        m=3 if j%2 else 4
        for i in range(m):
            box("brick-"+str(j)+"-"+str(i),b,"cherry" if (i+j)%3 else "sunflower","clay-brick-reclaimed",(i+.5)*1.17/m+.015,.142+(j+.5)*h,0,.57/m,.49*h,.386)
    for i,x in enumerate((.27,.93)):
        box("binding-"+str(i),"straps","sky","pet-strap",x,.663,0,.017,.52,.390)
    k.publish("Salvaged bricks buckle beneath two blue bands","Gebrauchte Ziegel liegen unter zwei blauen Bändern",[["7 brick layers.","7 Ziegellagen."],["6 brick layers.","6 Ziegellagen."],["4 brick layers.","4 Ziegellagen."],["3 brick layers.","3 Ziegellagen."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
