"""🎨 A cream heat-pump dryer sits on a red blanket with a blue porthole and yellowed tank drawer."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/used-tumble-dryer",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("blanket","blanket","cherry","moving-blanket",0,.008,0,.45,.008,.375)
    for tag,z in [("n",-.281),("o",.281)]:box("wall-"+tag,"unit","cream","enamel-steel",-.006,.437,z,.308,.405,.016)
    box("rear","unit","shade","enamel-steel",-.309,.434,0,.013,.396,.285)
    box("base","unit","shade","base-pp",-.004,.061,0,.304,.044,.289)
    box("top","unit","cream","top-pp",-.008,.852,0,.313,.014,.297)
    box("fascia","unit","cream","fascia-abs",.285,.785,0,.023,.052,.286)
    box("tank","tank","sunflower","tank-pp",.153,.793,.172,.158,.037,.096)
    box("display","unit","shade","display-glass",.311,.789,-.106,.005,.024,.066)
    box("lower-front","unit","cream","enamel-steel",.281,.165,0,.020,.10,.281)
    for tag,z in [("l",-.247),("r",.247)]:box("cheek-"+tag,"unit","cream","enamel-steel",.28,.485,z,.02,.237,.044)
    box("upper-front","unit","cream","enamel-steel",.28,.714,0,.020,.038,.284)
    bead("cavity","unit","shade","stainless-steel",(.26,.465,0),(.033,.222,.223))
    bead("door","door","cream","door-abs",(.304,.464,0),(.025,.216,.216))
    bead("window","door","sky","door-glass",(.325,.462,0),(.013,.169,.169))
    box("filter","lint-filter","shade","filter-pp",.268,.265,0,.032,.018,.116)
    for j in range(pick(7,5,3,2)):box("grille-"+str(j),"unit","shade","base-pp",.298,.122,-.116+.232*j/(pick(7,5,3,2)-1),.008,.021,.005)
    box("tape","door","sunflower","packing-tape",.331,.48,.142,.004,.079,.017)
    k.publish("A cream heat-pump dryer sits on a red blanket with a blue porthole and yellowed tank drawer.","Ein heller Wärmepumpentrockner steht auf roter Decke und trägt ein blaues Bullauge sowie eine vergilbte Tanklade.",[["Seven lower grille bars.","Sieben untere Gitterstäbe."],["Five bars.","Fünf Stäbe."],["Three bars.","Drei Stäbe."],["Two bars.","Zwei Stäbe."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
