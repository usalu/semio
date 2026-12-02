"""🗄️ Forty-two-unit cabinet with a perforated hinged front and two narrow rear leaves."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-58-study"
def rack(s,vents,blankRows,perfs,bays):
    f=Fig("server-rack","🔌️appliances/server-rack",s,pen={50:.008,100:.006,200:.004,500:.003}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    for i,(x,z) in enumerate([(-.248,-.424),(.248,-.424),(-.248,.424),(.248,.424)]):
        f.orb("castor-"+str(i),"feet",(x,.038,z),(.032,.038,.026),"brown-black","caster-rubber",1.01)
        box("post-"+str(i),"frame",x-.018,x+.018,.070,1.966,z-.027,z+.027,"burnt-orange-flat","rack-steel",1.08)
    box("plinth","frame",-.280,.280,.070,.104,-.475,.475,"brown-black","rack-steel",1.06)
    box("top","frame",-.299,.299,1.936,2.0,-.474,.474,"teal-flat","rack-steel",1.24)
    for k,sg in [("left",-1),("right",1)]:
        lo,hi=sorted([sg*.28,sg*.30])
        for j,(z0,z1) in enumerate([(-.475,-.003),(.003,.475)]):box("side-"+k+str(j),"frame",lo,hi,.072,1.962,z0,z1,"teal-flat","rack-steel",1.17)
        for i,y in enumerate(vents):box("side-slot-"+k+str(i),"frame",sg*.301-.003,sg*.301+.003,y,y+.015,-.366,.343,"brown-black","mesh-steel",1.19)
        for end,z in [("front",-.407),("back",.409)]:box("mount-rail-"+k+end,"equipment",sg*.254-.006,sg*.254+.006,.099,1.937,z-.010,z+.010,"mustard-flat","rack-steel",1.12)
    box("disk-shelf","equipment",-.242,.242,.100,.277,-.408,.378,"burnt-orange-flat","chassis",1.14)
    for i in range(bays):
        x=-.219+.431*i/bays
        box("drive-"+str(i),"equipment",x,x+.390/bays,.116,.261,-.414,-.408,"brown-black","chassis",1.16)
    for i in range(6):
        y=.278+i*.0888
        box("server-"+str(i),"equipment",-.241,.241,y,y+.081,-.408,.365,"mustard-flat" if i%2==0 else "burnt-orange-flat","chassis",1.14)
        box("server-led-"+str(i),"equipment",-.212,-.197,y+.031,y+.047,-.413,-.408,"cream","chassis",1.17)
    for i in range(blankRows):
        y=.812+i*.978/blankRows
        box("blank-"+str(i),"equipment",-.241,.241,y,y+.978/blankRows-.007,-.408,-.399,"teal-flat","blank-steel",1.14)
    for j,(tag,y) in enumerate([("patch",1.79),("brush",1.835),("switch",1.880)]):
        box(tag,"equipment",-.241,.241,y,y+.040,-.410,.152,"burnt-orange-flat","chassis",1.16)
        for k in range(bays):box(tag+"-jack-"+str(k),"equipment",-.215+k*.422/bays,-.215+k*.422/bays+.22/bays,y+.011,y+.025,-.414,-.410,"brown-black","chassis",1.17)
    for k,x in [("left",-.272),("right",.272)]:box("door-stile-"+k,"door-hinge",x-.011,x+.011,.100,1.941,-.500,-.479,"burnt-orange-flat","rack-steel",1.22)
    for k,y in [("base",.100),("head",1.896)]:box("door-rail-"+k,"door-hinge",-.268,.268,y,y+.043,-.500,-.479,"burnt-orange-flat","rack-steel",1.23)
    for i in range(perfs):
        x=-.246+.492*i/(perfs-1)
        box("mesh-wire-"+str(i),"door-hinge",x-.003,x+.003,.139,1.908,-.498,-.494,"brown-black","mesh-steel",1.24)
    for tag,b,lo,hi in [("left","rear-door-a",-.277,0),("right","rear-door-b",0,.277)]:
        box("back-leaf-"+tag,b,lo,hi,.100,1.942,.481,.500,"mustard-flat","mesh-steel",1.20)
        x=lo+.019 if lo>=0 else hi-.019
        box("back-pull-"+tag,b,x-.009,x+.009,.98,1.10,.499,.503,"brown-black","rack-steel",1.22)
    box("front-latch","door-hinge",.226,.250,.95,1.07,-.515,-.499,"brown-black","rack-steel",1.26)
    for i,z in enumerate([.102,.314]):
        f.stack("roof-fan-"+str(i),"frame",[(1.989,0,.074,.074,2),(2.0,0,.074,.074,2)],"brown-black","mesh-steel",1.27,zc=z)
    for shape in f.views["elevation"]:
        if shape["id"].startswith(("back-leaf-","back-pull-","side-","post-")):shape["z"]=1.07
    ch=decisions(("Forty-two-unit rack with a hinged mesh door and split rear leaves.","42-HE-Schrank mit Gitterfronttür und geteilter Rücktür."),("Six servers sit between the low storage array and the blank panels.","Sechs Server sitzen zwischen dem Speicher unten und den Blindplatten."),(f"{perfs} vertical mesh wires and {blankRows} blank bands.",f"{perfs} senkrechte Gitterdrähte und {blankRows} Blindfelder."),("Individual screw heads are omitted.","Einzelne Schraubenköpfe entfallen."))
    f.write(ch,ch,{"en":"Forty-two-unit server cabinet.","de":"Serverschrank mit 42 Höheneinheiten."} if s==50 else None)
if __name__=="__main__":
    rack(50,[.32,.37,.42,.47,1.44,1.49,1.54,1.59,1.64],11,19,10)
    rack(100,[.34,.40,.46,1.46,1.53,1.60],8,13,7)
    rack(200,[.35,.44,1.48,1.59],5,9,5)
    rack(500,[.39,1.54],3,6,3)
