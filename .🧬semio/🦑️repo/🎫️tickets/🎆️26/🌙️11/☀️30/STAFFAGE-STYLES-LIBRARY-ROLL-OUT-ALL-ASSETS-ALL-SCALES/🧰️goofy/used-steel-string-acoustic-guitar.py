"""🎨 A steel-string dreadnought travels in a dark blue rectangular case with brass catches."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🪑️objects/used-steel-string-acoustic-guitar",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("trunk","case","shade","tolex-ply",0,.055,0,.224,.055,.552)
    box("velvet","case","grass","plush",0,.110,0,.213,.006,.537)
    box("lid","lid","sky","tolex-ply",0,.152,0,.226,.030,.553)
    for j,z in enumerate([-.42,-.18,.18,.42]):
        box("clasp-"+str(j),"latch-"+str(j+1),"sunflower","nickel-steel",.229,.112,z,.007,.026,.017)
    bar("handle","handle","ink","handle-vinyl",(.246,.102,-.098),(.246,.102,.056),.009)
    if scale<500:
        rot=k.rotation("guitar",(1,0,0),(0,1,0))
        rows=[(-.51,.060),(-.47,.137),(-.39,.191),(-.30,.197),(-.22,.144),(-.17,.120),(-.10,.154),(-.044,.129),(-.016,.040)]
        sec=[{"at":k.point("guitar",(0,.091,z)),"rx":r,"ry":.05,"exponent":2.5,"rotation":rot} for z,r in rows]
        k._both("dreadnought","guitar","sunflower","spruce-lacquer","body",sec,(0,.091,-.27),None)
        bead("rosette","guitar","ink","rosewood",(0,.141,-.139),(.055,.003,.055))
        box("bridge","guitar","shade","rosewood",0,.146,-.346,.077,.005,.014)
        bar("neck","neck","shade","mahogany",(0,.124,-.031),(0,.14,.355),.029,.025)
        box("headstock","head","shade","mahogany",0,.137,.418,.041,.018,.083)
        for j in range(pick(6,4,2,1)):
            x=(j-(pick(6,4,2,1)-1)/2)*.005
            bar("wire-"+str(j),"guitar","cream","string-metal",(x,.154,-.350),(x*.69,.161,.392),.0014)
        bar("capo","capo","sunflower","capo-brass",(.069,.085,.12),(.153,.085,.12),.009)
    for j,(z,x) in enumerate([(-.32,.081),(.19,-.072)][:pick(2,2,1,1)]):bead("sticker-"+str(j),"lid","cream","paper-label",(x,.183,z),(.031,.001,.052))
    k.layers.update(trunk=dict(e=2,f=2),lid=dict(e=2,f=2,p=2))
    for key in k.centre:
        if key.startswith(("sticker-","clasp-")):k.layers[key]=dict(e=3,f=3,p=3)
    k.publish("A steel-string dreadnought travels in a dark blue rectangular case with brass catches.","Eine Westerngitarre reist in einem dunkelblauen Rechteckkoffer mit Messingverschlüssen.",[["Six wires and two stickers.","Sechs Saiten und zwei Aufkleber."],["Four grouped wires.","Vier gruppierte Saiten."],["Two wires and one label.","Zwei Saiten und ein Schild."],["Closed outer case and handle.","Geschlossener Koffer mit Tragegriff."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
