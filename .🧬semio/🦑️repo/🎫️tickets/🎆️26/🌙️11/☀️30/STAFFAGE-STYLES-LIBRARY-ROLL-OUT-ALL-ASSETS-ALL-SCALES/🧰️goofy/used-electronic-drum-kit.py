"""🎨 Blue mesh toms and red cymbal pads cluster around a black rack and a cocoa drum throne."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/used-electronic-drum-kit",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for s,z in [("l",.49),("r",-.49)]:
        bar("post-"+s,"rack","shade","alu-anodised",(.037,.031,z),(.037,.931,z),.023)
        bar("foot-"+s,"rack","ink","rubber-epdm",(-.22,.026,z),(.264,.026,z),.026)
    bar("rail","rack","shade","alu-anodised",(.038,.72,-.510),(.038,.72,.510),.024)
    for tag,x,y,z,r in [("snare",-.317,.61,.233,.15),("tom-a",-.037,.785,.21,.103),("tom-b",-.025,.792,-.023,.103),("tom-c",-.131,.632,-.37,.108),("hihat",-.364,.811,.49,.136)]:
        bar("arm-"+tag,"rack","shade","steel-chrome",(.038,.712,z),(x,y-.025,z),.014)
        bead("shell-"+tag,"rack","sky","abs-shell",(x,y-.011,z),(r,.040,r))
        bead("head-"+tag,"rack","cream","mesh-polyester",(x,y+.018,z),(r*.91,.014,r*.91))
    for tag,z in [("crash",.595),("ride",-.623)]:
        bar("boom-"+tag,tag+"-boom","cream","steel-chrome",(.041,.732,z*.8),(.014,.977,z),.015)
        bead("disc-"+tag,tag,"cherry","rubber-epdm",(.011,.976,z),(.148,.018,.157))
        bead("bell-"+tag,tag,"shade","rubber-epdm",(.011,.987,z),(.043,.013,.043))
    box("kick-foot","kick-tower","shade","alu-cast",.064,.040,0,.137,.04,.123)
    bead("kick-pad","kick-tower","sky","rubber-epdm",(.066,.236,0),(.052,.153,.151))
    for tag,z,bone in [("kick",0,"kick-footboard"),("hat",.25,"hihat-footboard")]:box("pedal-"+tag,bone,"cream","alu-cast",-.336,.049,z,.176,.022,.061)
    bar("striker","kick-beater","shade","steel-chrome",(-.14,.149,0),(-.009,.276,0),.009)
    bead("felt","kick-beater","cream","felt",(-.009,.276,0),(.033,.035,.034))
    bar("throne-post","throne-base","cream","steel-chrome",(-.849,.07,0),(-.849,.406,0),.027)
    for j in range(3):
        a=2*pi*j/3+pi
        bar("stool-leg-"+str(j),"throne-base","shade","steel-black",(-.849,.234,0),(-.849+.282*cos(a),.019,.282*sin(a)),.017)
    bead("stool","throne-seat","shade","pvc-vinyl",(-.849,.435,0),(.170,.054,.17))
    box("module","rack","shade","abs-module",-.043,.842,.46,.085,.054,.06)
    for j in range(pick(5,4,3,2)):bead("button-"+str(j),"rack","sunflower","abs-module",(-.097+.108*j/(pick(5,4,3,2)-1),.897,.46),(.007,.005,.009))
    k.publish("Blue mesh toms and red cymbal pads cluster around a black rack and a cocoa drum throne.","Blaue Netzfelltoms und rote Beckenpads gruppieren sich um ein schwarzes Rack und einen braunen Schlagzeughocker.",[["Five module buttons.","Fünf Modultasten."],["Four buttons.","Vier Tasten."],["Three buttons.","Drei Tasten."],["Two buttons.","Zwei Tasten."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
