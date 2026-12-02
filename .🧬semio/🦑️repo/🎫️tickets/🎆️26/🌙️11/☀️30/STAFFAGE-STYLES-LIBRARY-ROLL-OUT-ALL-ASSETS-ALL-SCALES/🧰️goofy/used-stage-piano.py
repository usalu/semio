"""🎨 A blue stage piano shares a red travel case with its folded X-stand, sustain pedal and adapter."""
from objects_board import Board,cos,sin,pi
import sys


def build(scale):
    k=Board("🔌️appliances/used-stage-piano",scale)
    box,bar,bead,pick=k.box,k.bar,k.bead,k.pick
    box("case","case","cherry","case-nylon",-.757,.046,0,.189,.044,.694)
    box("lid","case-lid","shade","case-nylon",-.758,.144,0,.188,.024,.694)
    bar("handle","case","ink","webbing",(-.948,.081,-.086),(-.948,.081,.087),.010)
    box("chassis","piano","sky","housing-steel",-.755,.078,0,.165,.058,.663)
    box("bed","piano","cream","key-acrylic",-.657,.139,0,.063,.010,.619)
    count=pick(28,19,13,8)
    for j in range(count):
        if j%7 not in (2,6):box("sharp-"+str(j),"piano","ink","key-black",-.681,.152,-.585+1.17*j/(count-1),.033,.006,.22/count)
    box("display","piano","shade","lcd-glass",-.829,.141,.174,.035,.005,.054)
    for tag,b,x,y in [("a","stand-leg-a",-.014,.026),("b","stand-leg-b",.015,.042)]:
        bar("leg-"+tag,b,"ink","stand-steel",(x,y,-.479),(x,y,.479),.016)
        for label,z in [("n",-.48),("f",.48)]:bar("end-"+tag+label,b,"shade","foam-sleeve",(-.193,y,z),(.193,y,z),.016)
    bead("hub","stand-hub","cream","zinc-steel",(0,.034,0),(.031,.024,.029))
    box("pedal","pedal","shade","rubber",-1.064,.025,.151,.093,.025,.039)
    box("footplate","pedal-plate","cream","chrome-steel",-1.06,.051,.151,.072,.011,.029)
    box("adapter","psu","ink","housing-steel",-1.045,.032,-.451,.066,.032,.043)
    k.layers["lid"]=dict(p=.40,e=.20,f=.20)
    k.publish("A blue stage piano shares a red travel case with its folded X-stand, sustain pedal and adapter.","Ein blaues Stagepiano liegt mit gefaltetem X-Ständer, Haltepedal und Netzteil im roten Transportensemble.",[["Twenty-eight grouped key positions.","Achtundzwanzig gruppierte Tastenpositionen."],["Nineteen groups.","Neunzehn Gruppen."],["Thirteen groups.","Dreizehn Gruppen."],["Eight groups.","Acht Gruppen."]])


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
