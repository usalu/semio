"""🎨 A blue microwave window and mismatched yellow and black dials sit on a cardboard pad."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/used-microwave-oven",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("pad","pad","shade","corrugated-board",.22,.004,0,.240,.004,.19)
    for tag,x in [("l",.008),("r",.431)]:box("side-"+tag,"side-"+tag,"cream","painted-steel",x,.143,.008,.008,.121,.169)
    box("top","top","cream","painted-steel",.219,.258,.009,.217,.008,.174)
    box("bottom","base","shade","galv-steel",.219,.023,.009,.214,.013,.172)
    box("cavity-back","cavity","cream","cavity-paint",.175,.145,.159,.159,.103,.011)
    bead("plate","turntable","sky","borosilicate",(.171,.047,.012),(.122,.007,.122))
    box("door","door","shade","abs-aged",.163,.144,-.154,.159,.103,.012)
    box("window","door","sky","door-glass",.163,.15,-.167,.126,.074,.003)
    box("panel","panel","cream","abs-aged",.379,.145,-.150,.051,.108,.015)
    for tag,y,bone,sw in [("power",.201,"knob-power","ink"),("timer",.127,"knob-timer","sunflower")]:bead("dial-"+tag,bone,sw,"abs-black" if tag=="power" else "abs-aged",(.38,y,-.172),(.024,.024,.014))
    for j in range(pick(6,4,3,2)):box("vent-"+str(j),"top","shade","painted-steel",.076+.179*j/(pick(6,4,3,2)-1),.265,.088,.006,.001,.030)
    bar("cord","cord","ink","pvc-cord",(.11,.017,.181),(.258,.013,.199),.006)
    k.publish("A blue microwave window and mismatched yellow and black dials sit on a cardboard pad.","Ein blaues Mikrowellenfenster und zwei unterschiedliche Regler sitzen auf einer Pappunterlage.",[["Six vents.","Sechs Lüftungsschlitze."],["Four vents.","Vier Schlitze."],["Three vents.","Drei Schlitze."],["Two vents.","Zwei Schlitze."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
