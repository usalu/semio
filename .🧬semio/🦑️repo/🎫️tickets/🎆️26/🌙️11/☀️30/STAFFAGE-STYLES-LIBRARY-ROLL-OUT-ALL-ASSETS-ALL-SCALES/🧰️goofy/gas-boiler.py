"""🎨 A cream wall boiler carries a blue control panel, a flame window and five brass service tails."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/gas-boiler",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    k.egg("cabinet","casing","cream","painted-steel","y",[(.068,0,.205,.157),(.092,0,.22,.173),(.729,0,.218,.173),(.77,0,.205,.16)],exponent=8)
    box("panel","casing","sky","polycarbonate",0,.152,-.169,.167,.063,.007)
    box("display","casing","ink","sight-glass",-.06,.157,-.177,.049,.023,.003)
    bead("knob","mode-knob","sunflower","polycarbonate",(.076,.15,-.174),(.03,.03,.008))
    bead("port","casing","shade","sight-glass",(0,.542,-.171),(.048,.053,.008))
    bead("flame","flame","cherry","burner-mesh",(0,.537,-.176),(.029,.032,.005))
    bead("tip","flame-tall","sunflower","burner-mesh",(0,.553,-.18),(.014,.019,.004))
    k.egg("collar","collar","shade","flue-pipe","y",[(.767,0,.066,.066),(.782,0,.066,.066),(.7825,0,.053,.053),(.820,0,.053,.053)])
    for j,x in enumerate([-.153,-.076,0,.076,.153]):
        bar("union-"+str(j),"connections","sunflower","brass",(x,.015,.013),(x,.074,.013),pick(.014,.015,.016,.018))
        if scale<=100:box("hex-"+str(j),"connections","shade","brass",x,.038,.013,.019,.011,.019)
    k.publish("A cream wall boiler carries a blue control panel, a flame window and five brass service tails.","Ein helles Wandgerät trägt eine blaue Steuerblende, ein Flammensichtfenster und fünf Messinganschlüsse.",[["Five hex unions and a flame window.","Fünf Sechskantmuttern und ein Flammenfenster."],["Five unions.","Fünf Verschraubungen."],["Five brass service tails.","Fünf Messingstutzen."],["Thick service tails and broad controls.","Kräftige Stutzen und breite Regler."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
