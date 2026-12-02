"""🎨 Two honey-coloured tabletop halves open over a blue extension leaf and four stout legs."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/dining-table",scale,pen={50:.10,100:.075,200:.045,500:.028}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for i,(x,z) in enumerate([(.14,-.33),(.14,.33),(1.46,-.33),(1.46,.33)]):
        k.egg("leg-"+str(i),"frame","shade","oak-timber","y",[(0,x,.055,.054),(.057,x,.061,.061),(.641,x,.047,.048),(.705,x,.060,.062)],exponent=6,cz=z)
    for i,z in enumerate([-.307,.307]):
        box("apron-"+str(i),"frame","shade","oak-timber",.8,.642,z,.663,.048,.031)
        if scale<=100:box("slide-"+str(i),"frame","ink","steel-slides",.8,.680,z*.85,.552,.014,.021)
    for f,x in [("top-left",.400),("top-right",1.200)]:
        box(f,f,"sunflower","oak-timber",x,.731,0,.400,pick(.020,.022,.026,.030),.449)
        if scale==50:k.bead(f+"-knot",f,"shade","oak-timber",(x+.10,.752,.21),(.059,.003,.017))
    box("leaf","leaf","sky","oak-timber",.8,.685,0,.296,.016,.434)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Two honey-coloured tabletop halves open over a blue extension leaf and four stout legs.","Zwei honigfarbene Plattenhälften öffnen sich über einer blauen Einlegeplatte und vier kräftigen Beinen.")
    details=pick(text("Oak knots and dark slide rails.","Astaugen und dunkle Auszugsschienen."),text("Plain oak and dark slides.","Glattes Holz und dunkle Schienen."),text("Thicker tops without visible slides.","Stärkere Platten ohne sichtbare Schienen."),text("Bold gold halves and a blue insert.","Kräftige goldene Hälften und blauer Einsatz."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
