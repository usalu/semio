"""🌀 Wet-rotor pipe circulator with bronze unions, enamel volute and sight-glass dial."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-55-study"
def circulator(s,n,bolts,ticks,housing):
    f=Fig("circulation-pump","🔌️appliances/circulation-pump",s,pen={50:.0014,100:.0011,200:.0009,500:.0007}[s])
    def disc(tag,b,x,y,r,z0,z1,col,mat,z,seg=n):
        pts=[(x+r*math.cos(math.tau*j/seg),y+r*math.sin(math.tau*j/seg)) for j in range(seg)]
        f.slab(tag,b,pts,z0,z1,col,mat,z)
    f.slab("iron-volute","housing",housing,.008,.0665,"burnt-orange-flat","cast-iron",1.14)
    for k,sg in [("west",-1),("east",1)]:
        f.path("neck-"+k,"housing",[(sg*.037,.051,.035,.020),(sg*.078,.051,.035,.020)],"burnt-orange-flat","cast-iron",1.12)
        f.run("union-"+k,"housing",[(x,.051,.030,.026,5) for x in sorted([sg*.078,sg*.097])],"mustard-flat","brass",1.15,zc=.035)
        f.run("tail-"+k,"housing",[(x,.051,.014,.014,2) for x in sorted([sg*.094,sg*.110])],"burnt-orange-flat","copper",1.12,zc=.035)
    disc("mount-flange","housing",0,.051,.042,.005,.015,"mustard-flat","cast-iron",1.16)
    disc("motor-head","motor",0,.051,.042,-.060,.004,"teal-flat","aluminium",1.19)
    disc("bezel","motor",0,.051,.032,-.065,-.059,"mustard-flat","brass",1.22)
    disc("sight-glass","motor",0,.051,.0265,-.0667,-.064,"teal-flat","window-glass",1.23)
    for j in range(ticks):
        a=math.pi*(.10+.80*j/max(1,ticks-1))
        f.path("dial-tick-"+str(j),"motor",[(.017*math.cos(a),.051+.017*math.sin(a),-.0666,.00055),(.022*math.cos(a),.051+.022*math.sin(a),-.0666,.00055)],"cream","steel",1.25)
    f.slab("indicator","rotor",[(-.004,.047),(.023,.051),(-.003,.055)],-.06695,-.0655,"burnt-orange-flat","polyamide",1.27)
    for i,(x,y) in enumerate(bolts):disc("flange-bolt-"+str(i),"motor",x,y,.0034,-.062,-.058,"cream","steel",1.24,6)
    f.stack("junction-box","terminal",[(.093,0,.029,.031,7),(.099,0,.030,.033,9),(.114,0,.030,.033,9),(.119,0,.028,.031,7)],"brown-black","polyamide",1.25,zc=-.028)
    f.stack("terminal-lid","terminal",[(.117,0,.030,.033,8),(.124,0,.030,.033,8),(.126,0,.028,.031,8)],"teal-flat","polyamide",1.27,zc=-.028)
    f.orb("status-light","terminal",(0,.119,-.062),(.0045,.0045,.0035),"mustard-flat","window-glass",1.28)
    f.path("cable-gland","terminal",[(-.027,.104,-.027,.011),(-.0465,.104,-.027,.011)],"brown-black","polyamide",1.25)
    ch=decisions(("Inline wet-rotor heating circulator with unions and a separate electrical box.","Nassläufer-Heizungsumwälzpumpe mit Verschraubungen und aufgesetztem Klemmenkasten."),("The ochre bezel frames a moving pointer on the teal motor head.","Eine ockerfarbene Fassung umrahmt den beweglichen Zeiger am türkisen Motorkopf."),(f"{ticks} dial graduations.",f"{ticks} Skalenstriche."),("Fine thread pitch is omitted.","Einzelne Gewindegänge entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Wet-rotor circulation pump.","de":"Nassläufer-Umwälzpumpe."} if s==50 else None)
if __name__=="__main__":
    circulator(50,24,[(-.027,.078),(.027,.078),(-.027,.024),(.027,.024)],7,[(-.046,.043),(-.043,.026),(-.030,.009),(-.007,0),(.016,.004),(.036,.015),(.0495,.036),(.049,.061),(.035,.081),(.015,.095),(-.010,.096),(-.031,.083),(-.045,.066)])
    circulator(100,20,[(-.027,.078),(.027,.078),(-.027,.024),(.027,.024)],5,[(-.046,.040),(-.035,.014),(-.007,0),(.016,.004),(.041,.023),(.0495,.047),(.040,.075),(.015,.095),(-.012,.096),(-.035,.079),(-.045,.064)])
    circulator(200,16,[(-.027,.078),(.027,.024)],3,[(-.046,.040),(-.032,.012),(-.007,0),(.021,.006),(.0495,.038),(.044,.067),(.014,.096),(-.015,.094),(-.043,.068)])
    circulator(500,12,[],0,[(-.046,.039),(-.031,.012),(-.005,0),(.024,.009),(.0495,.041),(.039,.077),(.010,.096),(-.016,.093),(-.043,.067)])
