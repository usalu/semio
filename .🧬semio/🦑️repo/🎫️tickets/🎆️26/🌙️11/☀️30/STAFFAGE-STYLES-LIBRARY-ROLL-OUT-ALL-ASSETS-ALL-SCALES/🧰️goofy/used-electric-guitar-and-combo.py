"""🎨 A red double-cutaway guitar stands beside a blue valve combo with a loose instrument lead."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/used-electric-guitar-and-combo",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("combo","amp","sky","tolex",.310,.26,0,.309,.243,.132)
    box("speaker-cloth","amp","shade","grille-cloth",.310,.257,-.132,.277,.189,.008)
    bead("woofer","amp","ink","speaker",(.31,.259,-.139),(.139,.146,.006))
    box("control","amp","cream","steel-chassis",.308,.468,-.134,.284,.026,.007)
    for j in range(pick(7,5,3,2)):bead("knob-"+str(j),"amp","shade","knob-plastic",(.09+.437*j/(pick(7,5,3,2)-1),.471,-.145),(.014,.014,.009))
    bar("handle","amp","ink","leather",(.219,.510,0),(.399,.510,0),.014)
    k.egg("body","guitar","cherry","alder-poly","y",[(.147,.901,.097,.022),(.196,.900,.152,.025),(.274,.90,.164,.025),(.353,.91,.107,.025),(.408,.909,.129,.024),(.472,.902,.066,.023)])
    bead("horn-long","guitar","cherry","alder-poly",(.808,.44,0),(.037,.102,.024))
    bead("horn-short","guitar","cherry","alder-poly",(1.001,.425,0),(.041,.071,.024))
    bar("neck","guitar","sunflower","maple-neck",(.899,.438,0),(.902,1.022,.052),.026,.018)
    bead("headstock","guitar","sunflower","maple-neck",(.913,1.072,.053),(.037,.064,.019))
    for j in range(pick(6,4,2,1)):
        x=.90+(j-(pick(6,4,2,1)-1)/2)*.005
        bar("string-"+str(j),"guitar","cream","nickel-steel",(x,.242,-.026),(x,1.020,.034),.0014)
    for j,(b,p,q) in enumerate([("cable-1",(.559,.445,-.144),(.473,.218,-.161)),("cable-2",(.473,.218,-.161),(.59,.009,-.131)),("cable-3",(.590,.009,-.131),(.911,.006,-.089)),("cable-4",(.911,.006,-.089),(1.095,.079,-.04)),("mains-cord-1",(.067,.20,.130),(.067,.009,.169)),("mains-cord-2",(.067,.009,.169),(.248,.008,.373))]):bar("lead-"+str(j),b,"ink","pvc-cable",p,q,.006)
    for tag,x,z in [("a",.693,.08),("b",1.14,.074),("c",.907,.27)]:bar("leg-"+tag,"stand","shade","stand-steel",(x,.011,z),(.9,.53,.08),.011)
    k.publish("A red double-cutaway guitar stands beside a blue valve combo with a loose instrument lead.","Eine rote E-Gitarre mit zwei Cutaways steht neben einem blauen Röhrencombo mit lockerem Kabel.",[["Six strings and seven knobs.","Sechs Saiten und sieben Regler."],["Four strings.","Vier Saiten."],["Two strings.","Zwei Saiten."],["One string.","Eine Saite."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
