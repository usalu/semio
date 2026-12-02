"""⛲ Drilled granite boulder in a paved gravel ring over a pump vault."""
import math
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-44-study"
def bubbler(s,setts,pebbles,leaves):
    f=Fig("used-bubbler-stone-fountain","🪑️objects/used-bubbler-stone-fountain",s,pen={50:.018,100:.014,200:.010,500:.007}[s])
    f.turned("buried-shaft","shaft",[(0,.59),(0,.72),(.78,.72),(.78,.594)],"burnt-orange-flat","concrete",1.01)
    f.turned("well-water","shaft",[(.12,0),(.12,.59),(.48,.59),(.48,0)],"teal-flat","water",1.04)
    f.turned("pump-casing","pump",[(0,0),(0,.104),(.040,.108),(.054,.084),(.142,.081),(.161,.064),(.161,0)],"mustard-flat","steel-galv",1.10)
    f.path("pump-handle","pump",[(.345,-.708,0,.009),(.345,-.663,0,.009),(.45,-.663,0,.009),(.45,-.708,0,.009)],"brown-black","stainless",1.12)
    f.path("delivery-hose","stone",[(.406,-.73,0,.017),(.454,-.55,0,.020),(.278,-.32,0,.022),(-.222,-.21,0,.021),(-.175,.747,0,.012)],"brown-black","pe-hose",1.15)
    f.stack("chamber-cover","slab",[(-.2,0,.72,.72,2),(-.050,0,.72,.72,2)],"mustard-flat","concrete",1.18)
    f.stack("gravel-bed","basin",[(-.05,0,.72,.72,2),(-.02,0,.72,.72,2)],"cream","gravel",1.20)
    for i in range(setts):
        a,b=2*math.pi*i/setts,2*math.pi*(i+1)/setts
        def arc(r,start,end):return [(r*math.cos(t),r*math.sin(t)) for t in (start,(start+end)/2,end)]
        f.board("joint-"+str(i),"basin",arc(1,a,b)+arc(.716,b,a),-.198,-.078,"burnt-orange-flat","mortar",1.19)
        f.board("granite-sett-"+str(i),"basin",arc(.998,a+.009,b-.009)+arc(.724,b-.009,a+.009),-.078,.019,"mustard-flat" if i%4!=1 else "burnt-orange-flat","granite-setts",1.24)
    for i,(x,z) in enumerate(pebbles):
        f.orb("gravel-"+str(i),"basin",(x,-.016,z),(.028,.014,.032),"burnt-orange-flat" if i%4==0 else "mustard-flat","gravel",1.25)
    f.stack("rough-granite","stone",[(-.05,-.247,.313,.256,3),(.034,-.25,.408,.315,3.8),(.205,-.230,.434,.359,3.1),(.411,-.207,.378,.330,3.3),(.588,-.186,.297,.261,3.4),(.693,-.18,.228,.201,4),(.742,-.174,.134,.112,3)],"teal-flat","granite-boulder",1.33)
    f.stack("scale-crust","stone",[(.740,-.175,.109,.099,3),(.750,-.175,.078,.073,3)],"cream","limescale",1.38)
    f.turned("water-bubble","bubble",[(0,0),(0,.039),(.016,.042),(.038,.032),(.052,.017),(.056,0)],"mustard-flat","water",1.41)
    f.stack("lid-socket","slab",[(-.111,.400,.244,.244,2),(-.019,.400,.244,.244,2)],"brown-black","steel-galv",1.26)
    f.stack("maintenance-lid","lid",[(-.029,.400,.189,.189,2),(-.016,.400,.189,.189,2)],"burnt-orange-flat","steel-galv",1.30)
    for i,z in enumerate([-.064,.064]):
        f.path("lid-rib-"+str(i),"lid",[(.259,-.015,z,.006),(.537,-.015,z,.006)],"mustard-flat","steel-galv",1.32)
    for i,(x,z) in enumerate(leaves):
        f.board("leaf-"+str(i),"basin",[(x-.042,z),(x-.014,z-.019),(x+.038,z-.014),(x+.008,z+.014)],.008,.012,"brown-black","leaf-litter",1.29)
    ch=decisions(("Drilled granite bubbler on a circular apron of gravel and paving setts.","Durchbohrter Granitquellstein auf rundem Kies- und Pflasterfeld."),("The offset boulder and round inspection cover share a buried water reservoir.","Der außermittige Findling und der runde Revisionsdeckel liegen über dem Wasserbehälter."),(f"{setts} separate paving stones around the circular margin.",f"{setts} einzelne Randsteine um das runde Kiesfeld."),("Fine mineral speckles are omitted.","Feine Mineralsprenkel entfallen."))
    f.write(ch,ch,{"en":"Used granite bubbler with concealed circulation pump.","de":"Gebrauchter Granitquellstein mit verdeckter Umwälzpumpe."} if s==50 else None)
if __name__=="__main__":
    bubbler(50,32,[(.06,.512),(.13,.57),(-.20,.52),(-.45,.42),(-.49,-.40),(.13,-.481),(.06,-.55),(.41,.34),(.51,-.31),(.26,-.37)],[(.14,.42),(.48,-.29),(-.38,-.44)])
    bubbler(100,24,[(.06,.512),(-.20,.52),(-.49,-.40),(.13,-.481),(.41,.34),(.51,-.31)],[(.14,.42),(.48,-.29)])
    bubbler(200,16,[(.06,.512),(-.49,-.40),(.41,.34)],[(.14,.42)])
    bubbler(500,12,[],[])
