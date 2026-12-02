"""🎨 Four steel spigots rise from a cream heat-recovery box with a blue impeller window."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/mvhr-unit",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("cabinet","casing","cream","painted-steel",0,.298,0,.300,.298,.15)
    for j,x in enumerate([-.216,-.072,.072,.216]):
        k.egg("collar-"+str(j),"spigots","shade","galvanised-steel","y",[(.593,x,.063,.063),(.604,x,.068,.068),(.612,x,.060,.060),(.662,x,.060,.060)])
        bead("mouth-"+str(j),"spigots","ink","epdm-seal",(x,.662,0),(.052,.002,.052))
    bead("inspection","casing","sky","polycarbonate",(0,.302,-.146),(.108,.109,.009))
    for j in range(pick(7,5,4,3)):
        a=2*pi*j/pick(7,5,4,3)
        bar("vane-"+str(j),"impeller","shade","pp-impeller",(.021*cos(a),.30+.021*sin(a),-.153),(.075*cos(a+.48),.30+.075*sin(a+.48),-.153),.011,.020)
    bead("centre","impeller","sunflower","pp-impeller",(0,.3,-.155),(.029,.029,.005))
    box("service-line","casing","shade","epdm-seal",-.207,.299,-.15,.003,.222,.003)
    k.publish("Four steel spigots rise from a cream heat-recovery box with a blue impeller window.","Vier Stahlstutzen ragen über einem hellen Lüftungsgerät mit blauem Laufradfenster auf.",[["Seven impeller blades.","Sieben Laufradschaufeln."],["Five blades.","Fünf Schaufeln."],["Four broad blades.","Vier breite Schaufeln."],["Three grouped blades.","Drei gruppierte Schaufeln."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
