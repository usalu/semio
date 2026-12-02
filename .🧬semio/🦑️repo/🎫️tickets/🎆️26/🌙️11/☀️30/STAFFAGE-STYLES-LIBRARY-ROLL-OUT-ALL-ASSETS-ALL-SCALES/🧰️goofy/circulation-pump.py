"""🎨 Brass union nuts flank the scarlet volute and round blue motor of a heating circulator."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/circulation-pump",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    bar("tails","housing","shade","copper",(-.094,.050,0),(.094,.050,0),.016)
    for side,x in [("in",-.083),("out",.083)]:
        k.egg("union-"+side,"housing","sunflower","brass","x",[(x-.012,.05,.024,.024),(x-.009,.05,.028,.028),(x+.009,.05,.028,.028),(x+.012,.05,.024,.024)],exponent=3)
    bead("volute","housing","cherry","cast-iron",(0,.05,.014),(.065,.050,.053))
    k.egg("motor","motor","sky","aluminium","z",[(-.062,0,.044,.045),(-.054,0,.052,.050),(-.015,0,.054,.05),(.005,0,.047,.045)],cz=.052)
    k.egg("glass","motor","cream","window-glass","z",[(-.066,0,.024,.024),(-.063,0,.027,.027),(-.06,0,.025,.025)],cz=.052)
    bar("needle","rotor","cherry","rotor-stainless",(-.011,.042,-.067),(.012,.062,-.067),.003)
    box("terminal","terminal","shade","polyamide",.008,.106,.007,.036,.020,.030)
    if scale<=100:
        for j in range(pick(4,2,0,0)):
            a=2*pi*j/pick(4,2,1,1)+pi/4
            bead("screw-"+str(j),"motor","cream","steel",(.035*cos(a),.052+.035*sin(a),-.061),(.004,.004,.003))
    k.publish("Brass union nuts flank the scarlet volute and round blue motor of a heating circulator.","Messingverschraubungen flankieren das rote Spiralgehäuse und den blauen Motor einer Heizkreispumpe.",[["Four motor screws and indicator.","Vier Motorschrauben und Zeiger."],["Two motor screws.","Zwei Motorschrauben."],["Sight glass and union nuts.","Schauglas und Überwurfmuttern."],["Volute, unions and motor head.","Spirale, Verschraubungen und Motorkopf."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
