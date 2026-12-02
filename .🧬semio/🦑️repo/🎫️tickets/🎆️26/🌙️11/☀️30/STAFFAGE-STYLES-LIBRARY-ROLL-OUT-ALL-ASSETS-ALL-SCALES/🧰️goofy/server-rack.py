"""🎨 A tall blue equipment rack shows striped server faces behind its hinged dark mesh door."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/server-rack",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("roof","frame","sky","rack-steel",0,1.96,0,.299,.040,.496)
    box("floor","frame","sky","rack-steel",0,.131,0,.299,.041,.495)
    for tag,x,z in [("fl",-.268,-.453),("fr",.268,-.453),("rl",-.268,.453),("rr",.268,.453)]:
        box("post-"+tag,"frame","shade","rack-steel",x,1.038,z,.025,.879,.034)
        bead("foot-"+tag,"feet","ink","caster-rubber",(x,.052,z),(.041,.052,.045))
    for tag,x in [("n",-.286),("f",.286)]:box("skin-"+tag,"frame","sky","rack-steel",x,1.046,0,.013,.875,.43)
    for j in range(8):
        y=.282+.196*j
        box("server-"+str(j),"equipment","shade","chassis",0,y,0,.234,.088,.405)
        box("face-"+str(j),"equipment","cream" if j<6 else "sky","chassis",0,y,-.418,.225,.070,.013)
        if scale<=100:bead("led-"+str(j),"equipment","grass","chassis",(-.164,y,-.435),(.011,.011,.004))
    for tag,x in [("a",-.139),("b",.139)]:box("rear-"+tag,"rear-door-"+tag,"shade","mesh-steel",x,1.025,.492,.139,.899,.010)
    for tag,x in [("l",-.257),("r",.257)]:box("stile-"+tag,"door","shade","mesh-steel",x,1.028,-.497,.018,.905,.014)
    for tag,y in [("b",.14),("t",1.914)]:box("door-rail-"+tag,"door","shade","mesh-steel",0,y,-.498,.263,.024,.016)
    for j in range(pick(7,5,3,2)):
        x=-.196+.392*j/(pick(7,5,3,2)-1)
        bar("mesh-"+str(j),"door","ink","mesh-steel",(x,.161,-.506),(x,1.892,-.506),.006)
    bead("pull","door","sunflower","rack-steel",(.237,1.06,-.508),(.019,.084,.013))
    k.publish("A tall blue equipment rack shows striped server faces behind its hinged dark mesh door.","Ein hoher blauer Geräteschrank zeigt gestreifte Serverfronten hinter einer dunklen Gittertür.",[["Seven front bars and eight equipment lamps.","Sieben Gitterstäbe und acht Geräteleuchten."],["Five front bars.","Fünf Gitterstäbe."],["Three front bars.","Drei Gitterstäbe."],["Two bars frame the equipment stack.","Zwei Stäbe rahmen die Gerätestapel."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
