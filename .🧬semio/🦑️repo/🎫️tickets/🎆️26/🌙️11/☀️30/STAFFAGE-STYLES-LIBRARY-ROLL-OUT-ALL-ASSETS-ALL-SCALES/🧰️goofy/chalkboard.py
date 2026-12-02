"""🎨 A rolling green leaf slides past two dark panels; a yellow sponge sits on the chalk tray."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/chalkboard",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("frame","frame","shade","aluminium-frame",0,.626,.021,1.996,.593,.014)
    for i,x in enumerate([-.994,.994]):box("enamel-"+str(i),"frame","ink","enamel-board",x,.635,.003,.974,.546,.006)
    box("header","frame","sky","aluminium-frame",0,1.231,0,2,.029,.026)
    box("leaf-frame","leaf","sunflower","aluminium-frame",-1,.640,-.014,.997,.570,.010)
    box("leaf-panel","leaf","grass","enamel-board",-1,.641,-.026,.974,.547,.004)
    for j,x in enumerate([-1.85,-.15]):box("pull-"+str(j),"leaf","shade","polyamide",x,.656,-.033,.013,.082,.005)
    box("tray","tray","sky","aluminium-frame",0,.010,0,1.987,.010,.040)
    box("sponge","tray","sunflower","sponge",.969,.036,-.007,.102,.018,.024)
    for j in range(pick(3,2,1,0)):
        x=-.412+.121*j
        k.rope("chalk-"+str(j),"tray","cream","chalk",(x,.028,-.010),(x+.082,.028,-.010),.006,.006)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A rolling green leaf slides past two dark panels; a yellow sponge sits on the chalk tray.","Ein grüner Schiebeflügel gleitet über zwei dunkle Tafeln. Ein gelber Schwamm liegt auf der Kreiderinne.")
    details=pick(text("Three chalk sticks.","Drei Kreidestücke."),text("Two chalk sticks.","Zwei Kreidestücke."),text("One chalk stick.","Ein Kreidestück."),text("Broad tray and yellow sponge.","Breite Rinne und gelber Schwamm."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
