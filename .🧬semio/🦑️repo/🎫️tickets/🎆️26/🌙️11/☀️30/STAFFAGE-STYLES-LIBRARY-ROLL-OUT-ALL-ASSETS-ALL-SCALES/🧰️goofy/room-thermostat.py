"""🎨 A blue display and red call lamp sit above the yellow set-point dial of a square thermostat."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/room-thermostat",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("shell","housing","cream","abs-plastic",0,0,.001,.045,.045,.0125)
    box("display","housing","sky","lcd-glass",-.003,.018,-.012,.029,.012,.0015)
    bead("call","housing","cherry","led-lens",(.032,.024,-.011),(.005,.005,.002))
    bead("knob","dial","sunflower","abs-plastic",(0,-.017,-.010),(.018,.017,.0035))
    bar("pointer","dial","shade","abs-plastic",(0,-.017,-.013),(.008,-.009,-.013),pick(.0015,.002,.0025,.003))
    if scale==50:box("readout","housing","shade","lcd-glass",-.008,.018,-.013,.011,.003,.001)
    k.publish("A blue display and red call lamp sit above the yellow set-point dial of a square thermostat.","Ein blaues Display und eine rote Leuchte sitzen über dem gelben Sollwertregler eines quadratischen Thermostats.",[["Readout, call lamp and indexed dial.","Anzeige, Signalleuchte und Drehknopf mit Zeiger."],["One large display.","Ein großes Display."],["Body-only housing and controls.","Gehäuse und Regler als Körper."],["Body-only housing with thicker pointer.","Gehäuse mit kräftigerem Zeiger als Körper."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
