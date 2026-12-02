"""🎨 A honey guitar leans on its folding green stand beside a loose blue bag and a little red footstool."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-classical-guitar",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    outline=[(.079,.050),(.105,.114),(.185,.174),(.252,.183),(.322,.132),(.382,.111),(.438,.145),(.497,.126),(.544,.050)]
    if scale>=200:outline=[outline[j] for j in (0,1,3,5,6,8)]
    k.egg("spanish-waist","guitar","sunflower","spruce-top","y",[(y,-.269*(y-.07),.05,w) for y,w in outline])
    k.rope("neck","guitar","shade","cedar-neck",(-.124,.51,0),(-.222,.902,0),.032,.024)
    k.rope("board","guitar","ink","rosewood",(-.067,.48,0),(-.188,.918,0),.029,.022)
    k.bead("rosette","guitar","cherry","rosewood",(-.037,.39,0),(.009,.058,.056))
    k.bead("mouth","guitar","ink","rosewood",(-.027,.39,0),(.007,.041,.039))
    k.bead("bridge","guitar","shade","rosewood",(.011,.222,0),(.011,.016,.072))
    k.rope("head","guitar","shade","cedar-neck",(-.220,.897,0),(-.257,1.005,0),.029,.033)
    for j in range(pick(3,3,2,1)):
        y=.925+j*.027
        k.rope("pegs-"+str(j),"guitar","cream","tuner-plastic",(-.23-j*.008,y,-.040),(-.23-j*.008,y,.040),.007,.007)
    for j in range(pick(6,4,2,1)):
        z=(j-(pick(6,4,2,1)-1)/2)*.006
        k.rope("nylon-"+str(j),"guitar","cream","nylon-string",(.021,.222,z),(-.185,.915,z*.72),.0014,.0012)
    for j,side in enumerate([-1,1]):
        k.rope("rack-"+str(j),"stand","grass","steel-powder",(.10,.012,.124*side),(-.176,.485,.042*side),.012,.013)
        k.rope("hinge-"+str(j),"stand-rear","grass","steel-powder",(-.176,.485,.042*side),(-.33,.012,.12*side),.012,.011)
        k.rope("horn-"+str(j),"stand","ink","pe-foam",(.077,.067,.129*side),(.12,.13,.129*side),.014,.016)
    k.egg("soft-bag","bag","sky","padded-nylon","x",[(-1.466,.058,.058,.052),(-1.39,.07,.07,.085),(-1.08,.054,.054,.075),(-.96,.07,.07,.144),(-.84,.064,.064,.12),(-.67,.074,.074,.202),(-.49,.067,.067,.155),(-.421,.032,.032,.044)],exponent=2.7)
    k.rope("bag-piping","bag-lid","cream","webbing",(-1.39,.14,0),(-.52,.118,0),.008,.012)
    box("footboard","footstool","cherry","steel-black",.264,.145,.296,.14,.006,.049)
    for j,z in enumerate([.255,.335]):
        k.rope("front-scissor-"+str(j),"footstool-front-leg","ink","steel-black",(.37,.14,z),(.155,.006,z),.006,.006)
        k.rope("rear-scissor-"+str(j),"footstool-rear-leg","ink","steel-black",(.16,.14,z),(.389,.006,z),.006,.006)
    if scale<=500:
        k.carried()
        for part in k.near:
            if part.startswith(("rack-","hinge-")):k.near[part].update(f=-2)
        k.finish()
    story=text("A honey guitar leans on its folding green stand beside a loose blue bag and a little red footstool.","Eine honigfarbene Gitarre lehnt auf dem grünen Klappständer neben blauer Tasche und roter Fußbank.")
    details=pick(text("Six fresh strings and three peg pairs.","Sechs frische Saiten und drei Wirbelpaare."),text("Four strings span the rosette.","Vier Saiten überbrücken die Rosette."),text("Two strings and shortened bag contours.","Zwei Saiten und vereinfachte Taschenkonturen."),text("One bright string crosses the waist.","Eine helle Saite kreuzt die Taille."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
