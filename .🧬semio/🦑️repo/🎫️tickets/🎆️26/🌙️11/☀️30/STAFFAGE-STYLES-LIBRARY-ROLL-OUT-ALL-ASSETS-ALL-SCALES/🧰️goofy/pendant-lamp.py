"""🎨 A blue enamel pendant hangs from a black textile cord over a small yellow bulb tip."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/pendant-lamp",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    k.egg("rose","rose","cream","rose-polymer","y",[(.771,0,.029,.029),(.783,0,.043,.043),(.8,0,.043,.043)])
    bar("cord","cord","ink","textile-cord",(0,.183,0),(0,.776,0),pick(.003,.004,.006,.008))
    k.egg("socket","holder","sunflower","brass-lacquered","y",[(.105,0,.021,.021),(.145,0,.025,.025),(.176,0,.020,.020),(.186,0,.013,.013)])
    k.egg("enamel","shade","sky","enamel-white","y",[(.029,0,.132,.132),(.043,0,.131,.131),(.076,0,.113,.113),(.118,0,.074,.074),(.146,0,.032,.032)])
    k.egg("lining","shade","cream","enamel-white","y",[(.027,0,.126,.126),(.032,0,.129,.129)])
    bead("bulb","bulb","sunflower","bulb-glass",(0,.043,0),(.033,.043,.033))
    k.publish("A blue enamel pendant hangs from a black textile cord over a small yellow bulb tip.","Eine blaue Emaillependelleuchte hängt am schwarzen Textilkabel über einer kleinen gelben Glühlampenspitze.",[["Fine textile cord and enamel lip.","Feines Textilkabel und Emaillekante."],["Thicker cord.","Dickeres Kabel."],["Bold cord and bell.","Kräftiges Kabel und Glocke."],["Thick cord and visible bulb tip.","Dickes Kabel und sichtbare Lampenspitze."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
