"""🎨 A cherry fan peeks from a blue outdoor heat pump"""
import sys
from objects_board import Board,cos,sin,pi

def build(scale):
    k=Board("🏗️machinery/heat-pump-outdoor-unit",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for i,z in enumerate((-.391,.391)):
        box("foot-"+str(i),"unit","shade","rubber",0,.051,z,.231,.051,.056)
    box("case","unit","sky","powder-coat",-.040,.744,0,.19,.644,.552)
    box("lid","lid","cream","galvanised-steel",-.009,1.416,0,.223,.034,.556)
    bead("well","unit","shade","aluminium",(.151,.804,-.149),(.020,.359,.359))
    n=pick(8,6,5,4)
    for j in range(n):
        ang=2*pi*j/n
        bar("vane-"+str(j),"fan","cherry","painted-steel",(.176,.8+.044*cos(ang),-.15+.044*sin(ang)),(.176,.8+.262*cos(ang+.33),-.15+.262*sin(ang+.33)),.035,.059)
    bead("boss","fan","sunflower","stainless-steel",(.204,.80,-.15),(.028,.079,.079))
    if scale<=200:
        for j in range(3):
            box("vent-"+str(j),"unit","shade","aluminium",.155,.73+j*.075,.337,.008,.015,.092)
    k.publish("A cherry fan peeks from a blue outdoor heat pump","Ein kirschroter Lüfter sitzt in einer blauen Wärmepumpe",[["8 fan blades.","8 Lüfterflügel."],["6 fan blades.","6 Lüfterflügel."],["5 fan blades.","5 Lüfterflügel."],["4 fan blades.","4 Lüfterflügel."]])

for scale in sys.argv[1:] or (50,100,200,500):
    build(int(scale))
