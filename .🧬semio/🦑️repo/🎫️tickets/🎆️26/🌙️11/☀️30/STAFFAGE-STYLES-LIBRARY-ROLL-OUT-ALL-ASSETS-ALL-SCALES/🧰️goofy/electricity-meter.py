"""🎨 A Ferraris meter shows its red rotor stripe beneath black register rollers in a cream housing."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/electricity-meter",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("back","body","shade","abs-plastic",0,0,.043,.066,.106,.016)
    k.egg("cover","body","cream","abs-plastic","z",[(-.051,0,.060,.094),(-.040,0,.064,.098),(.031,0,.065,.1)],exponent=7)
    box("window","body","sky","polycarbonate",0,.028,-.052,.050,.052,.006)
    box("register","body","ink","abs-plastic",0,.053,-.058,.040,.011,.002)
    for j in range(pick(5,4,3,2)):
        x=-.030+.060*j/(pick(5,4,3,2)-1)
        box("roller-"+str(j),"body","cream","abs-plastic",x,.053,-.060,.003,.006,.001)
    k.egg("flywheel","disc","shade","aluminium-disc","y",[(-.010,0,.040,.039),(-.004,0,.040,.039)],cz=-.020)
    bead("stripe","disc","cherry","aluminium-disc",(.011,-.006,-.057),(.007,.005,.003))
    box("terminals","body","shade","abs-plastic",0,-.076,-.023,.061,.027,.026)
    k.publish("A Ferraris meter shows its red rotor stripe beneath black register rollers in a cream housing.","Ein Ferrariszähler zeigt unter schwarzen Zählrollen einen roten Rotorstrich im hellen Gehäuse.",[["Five register marks.","Fünf Zählwerkmarken."],["Four marks.","Vier Marken."],["Three marks.","Drei Marken."],["Two broad marks.","Zwei breite Marken."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
