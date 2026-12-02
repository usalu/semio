"""🎨 Three slim shoe trays tip out beneath a torn wall bracket, the bottom one sporting a blue replacement grip."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🛋️furniture/used-shoe-cabinet",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("blanket","blanket","sky","polyester-nonwoven",.27,.0075,0,.300,.0075,.450)
    for j,z in enumerate([-.392,.392]):box("side-"+str(j),"carcass","shade","chipboard-foil",.085,.737,z,.085,.720,.008)
    box("back","carcass","shade","hdf-back",.003,.754,0,.004,.694,.385)
    for j,y in enumerate([.060,.520,.975,1.455]):box("rail-"+str(j),"carcass","cream","chipboard-foil",.084,y,0,.084,.013,.388)
    box("bracket","carcass","sky","zinc-plated-steel",.022,1.473,-.319,.024,.017,.031)
    for j,y in enumerate([.299,.757,1.215]):
        f="flap-"+str(j+1)
        box(f+"-front",f,"sunflower" if j==0 else "cream","chipboard-foil",.170,y,0,.010,.216,.383)
        box(f+"-tray",f,"shade","chipboard-foil",.100,y-.156,0,.061,.012,.361)
        for h,z in enumerate([-.357,.357]):box(f+"-cheek-"+str(h),f,"shade","chipboard-foil",.100,y-.073,z,.064,.084,.009)
        box(f+"-grip",f,"sky" if j==0 else "ink","brushed-steel" if j==0 else "aluminium-handle",.193,y+.144,0,.013,.013,.081)
    for j in range(pick(3,2,1,0)):
        z=-.286+j*.073
        k.rope("scuff-"+str(j),"flap-1","shade","chipboard-foil",(.181,.166,z),(.181,.181,z+.035),.004,.003)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Three slim shoe trays tip out beneath a torn wall bracket, the bottom one sporting a blue replacement grip.","Drei schmale Schuhfächer kippen unter einem ausgerissenen Wandwinkel auf. Das unterste trägt einen blauen Ersatzgriff.")
    details=pick(text("Three bottom scuffs.","Drei untere Schrammen."),text("Two scuffs.","Zwei Schrammen."),text("One broad scuff.","Eine breite Schramme."),text("Contrasting bottom grip.","Abgesetzter unterer Griff."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
