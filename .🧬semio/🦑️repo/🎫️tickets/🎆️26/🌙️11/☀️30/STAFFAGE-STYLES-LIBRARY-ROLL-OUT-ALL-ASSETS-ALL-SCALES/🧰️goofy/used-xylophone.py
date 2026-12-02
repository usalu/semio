"""🎨 Rows of warm rosewood bars sit above blue resonator pipes, with a red replacement bar and two mallets."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🪑️objects/used-xylophone",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    for end,x in [("bass",-.69),("treble",.69)]:
        bar("leg-"+end,"leg-"+end,"ink","steel-powder",(x,.10,.08),(x,.792,.08),.025)
        bar("cross-"+end,"leg-"+end,"ink","steel-powder",(x,.096,-.23),(x,.096,.39),.023)
        for side,z in [("l",.39),("r",-.23)]:
            bead("wheel-"+end+side,"wheel-"+end+"-"+side,"shade","rubber",(x-.032,.038,z),(.038,.038,.020))
    for j,z in enumerate([-.139,.261]):bar("rail-"+str(j),"keyboard","sunflower","beech",(-.699,.786,z),(.699,.786,z),.023)
    count=pick(19,13,9,7)
    for j in range(count):
        f=j/(count-1);x=-.661+1.322*f;depth=.201-.091*f
        box("bar-"+str(j),"naturals","cherry" if j==count//3 else "shade","padauk" if j==count//3 else "rosewood",x,.851,-.086+.06*f,.61/count,pick(.021,.034,.05,.058),depth)
        if j%7 not in (2,6):box("sharp-"+str(j),"accidentals","shade","rosewood",x+.5/count,.878,.214-.026*f,.53/count,pick(.020,.030,.044,.052),depth*.90)
        if j%2==0:
            bar("pipe-"+str(j),"resonators-naturals","sky","alu-lacquer",(x,.776,.001),(x,.27+.33*f,.001),pick(.031,.041,.054,.061))
    for j,b in enumerate(["bass","treble"]):
        bar("mallet-"+b,"mallet-"+b,"sunflower","rattan",(-.44+.10*j,.861,-.465),(-.342+.14*j,.879,-.095),.005)
        bead("mallet-head-"+b,"mallet-"+b,"ink","phenolic",(-.342+.14*j,.879,-.095),(.021,.021,.021))
    k.publish("Rows of warm rosewood bars sit above blue resonator pipes, with a red replacement bar and two mallets.","Reihen warmer Palisanderstäbe liegen über blauen Resonanzrohren, mit rotem Ersatzstab und zwei Schlägeln.",[["Nineteen grouped naturals.","Neunzehn gruppierte Stammtöne."],["Thirteen grouped naturals.","Dreizehn gruppierte Stammtöne."],["Nine broad naturals.","Neun breite Stammtöne."],["Seven broad naturals.","Sieben breite Stammtöne."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
