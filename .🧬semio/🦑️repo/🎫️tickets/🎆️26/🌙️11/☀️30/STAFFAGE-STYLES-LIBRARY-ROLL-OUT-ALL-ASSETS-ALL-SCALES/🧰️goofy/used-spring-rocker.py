"""🎨 A cherry rocking horse bobs on a three-part green spring."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🪑️objects/used-spring-rocker",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("footing","footing","shade","concrete-c20-25",0,-.20,0,.25,.20,.25)
    box("plate","lift","cream","steel-galvanised-weathered",0,.014,0,.138,.014,.134)
    n=pick(8,7,6,5)
    for h in range(3):
        bone="spring-"+str(h+1)
        for j in range(n):
            t=2*pi*j/n;u=2*pi*(j+1)/n;y=.037+h*.093
            bar("coil-"+str(h)+"-"+str(j),bone,"grass","spring-steel-painted",(.072*cos(t),y+.093*j/n,.072*sin(t)),(.072*cos(u),y+.093*(j+1)/n,.072*sin(u)),.014)
    for j,z in enumerate([-.068,.068]):
        bead("flank-"+str(j),"body","cherry","hdpe-red-faded",(-.027,.466,z),(.356,.140,.018))
        bar("neck-"+str(j),"body","cherry","hdpe-red-faded",(.156,.484,z),(.282,.705,z),.090,.078)
        bead("muzzle-"+str(j),"body","cherry","hdpe-red-faded",(.355,.706,z),(.139,.090,.028))
        bead("ear-"+str(j),"body","cherry","hdpe-red-faded",(.275,.785,z),(.037,.035,.021))
        bead("eye-"+str(j),"body","ink","hdpe-red-faded",(.346,.731,z*1.35),(.015,.016,.005))
    box("saddle","body","sky","hdpe-blue-faded",-.077,.577,0,.224,.029,.10)
    bar("tail","body","cherry","hdpe-red-faded",(-.296,.48,0),(-.406,.618,0),.043,.038)
    bar("grips","body","grass","hdpe-green-faded",(.230,.650,-.189),(.230,.650,.212),.029)
    bar("footbar","body","grass","hdpe-green-faded",(.12,.36,-.18),(.12,.36,.18),.025)
    k.publish("A cherry rocking horse bobs on a three-part green spring.","Ein rotes Schaukelpferd wippt auf einer dreiteiligen grünen Feder.",[["Eight arcs per coil.","Acht Bögen je Windung."],["Seven arcs per coil.","Sieben Bögen je Windung."],["Six arcs per coil.","Sechs Bögen je Windung."],["Five broad arcs in each body coil.","Fünf breite Bögen je Federwindung."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
