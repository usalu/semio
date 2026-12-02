"""🎨 An oak wall unit pairs a tall linen cupboard with a blue glass cabinet, a red bar flap and an open television niche."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🛋️furniture/used-wall-unit",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("blankets","blankets","sky","moving-blanket",.248,.006,0,.278,.006,1.35)
    for f,z in [("linen-body",.9),("centre-body",0),("tv-body",-.9)]:
        for i,dz in enumerate([-.437,.437]):box(f+"-side-"+str(i),f,"shade","oak-decor-chipboard",.243,.995,z+dz,.239,.983,.012)
        box(f+"-back",f,"shade","hardboard",.014,1.036,z,.009,.935,.434)
        box(f+"-bottom",f,"shade","oak-decor-chipboard",.249,.070,z,.242,.051,.435)
        box(f+"-cornice",f,"sunflower","oak-decor-mdf",.258,1.985,z,.256,.027,.449)
    for j,y in enumerate([.790,1.358]):box("tv-shelf-"+str(j),"tv-body","sunflower","oak-decor-chipboard",.248,y,-.9,.237,.013,.434)
    box("bar-mirror","centre-body","sky","mirror-glass",.027,.660,0,.006,.197,.429)
    for f,z,y,h in [("linen-door-p",1.123,1.01,.916),("linen-door-m",.675,1.01,.916),("centre-door-p",.224,1.406,.535),("centre-door-m",-.224,1.406,.535),("tv-door-lp",-.675,.434,.337),("tv-door-lm",-1.122,.434,.337),("tv-door-up",-.675,1.658,.285),("tv-door-um",-1.122,1.658,.285)]:
        glass=f.startswith("centre")
        box(f,f,"sunflower" if glass else "shade","oak-decor-mdf",.488,y,z,.011,h,.222)
        if glass:box(f+"-pane",f,"sky","float-glass",.503,y,z,.004,h-.054,.173)
        if f!="tv-door-lm":k.bead(f+"-knob",f,"sunflower","beech-knob",(.512,y,z+(-.169 if f.endswith("p") else .169)),(.019,.019,.018))
    box("bar","flap","cherry","oak-decor-mdf",.493,.659,0,.013,.205,.44)
    for j,y in enumerate([.199,.379]):
        f="drawer-"+str(j+1);box(f,f,"shade","oak-decor-mdf",.488,y,0,.010,.082,.438)
        box(f+"-pull",f,"sky" if j else "sunflower","chrome-steel" if j else "beech-knob",.514,y,0,.012,.013,.081)
    if scale<=200:box("price","centre-door-p","cream","float-glass",.510,1.648,.263,.004,.046,.048)
    for i in range(pick(3,2,0,0)):box("price-line-"+str(i),"centre-door-p","ink","float-glass",.516,1.623+i*.016,.264,.001,.002,.023)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("An oak wall unit pairs a tall linen cupboard with a blue glass cabinet, a red bar flap and an open television niche.","Eine Eichenschrankwand verbindet hohen Wäscheschrank, blaue Vitrine, rote Barfachklappe und offene Fernsehnische.")
    details=pick(text("Three price-label lines.","Drei Zeilen auf dem Preisetikett."),text("Two label lines.","Zwei Etikettzeilen."),text("Blank price tag.","Leeres Preisetikett."),text("Simple display panes.","Einfache Schaufenster."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
