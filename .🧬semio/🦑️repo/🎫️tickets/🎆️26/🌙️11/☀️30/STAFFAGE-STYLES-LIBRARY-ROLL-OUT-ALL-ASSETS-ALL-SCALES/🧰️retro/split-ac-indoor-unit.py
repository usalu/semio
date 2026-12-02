"""❄️ Wall-mounted split air conditioner with curved fascia, intake grille and swinging vane."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-58-study"
def wall_unit(s,cross,rails,fins,ribs):
    f=Fig("split-ac-indoor-unit","🔌️appliances/split-ac-indoor-unit",s,pen={50:.004,100:.003,200:.002,500:.0015}[s])
    f.slab("wrap","unit",cross,-.395,.395,"cream","abs-white",1.10)
    for name,lo,hi in [("left",-.425,-.395),("right",.395,.425)]:
        f.slab("end-"+name,"unit",[(.004,.020),(.055,.007),(.154,.046),(.203,.111),(.205,.218),(.181,.267),(.132,.285),(.008,.279)],lo,hi,"mustard-flat","abs-grey",1.13)
    f.slab("fascia","unit",[(.195,.118),(.210,.118),(.209,.220),(.197,.255),(.190,.248)],-.394,.394,"cream","abs-white",1.15)
    f.slab("intake-mat","unit",[(.030,.281),(.135,.281),(.135,.283),(.030,.283)],-.393,.393,"brown-black","aluminium-fin",1.16)
    for i,x in enumerate(rails):
        f.path("intake-strip-"+str(i),"unit",[(x,.287,-.390,.0025),(x,.287,.390,.0025)],"teal-flat","abs-grey",1.19)
    for i,z in enumerate(ribs):
        f.path("intake-rib-"+str(i),"unit",[(.031,.287,z,.002),(.134,.287,z,.002)],"mustard-flat","abs-grey",1.20)
    f.slab("outlet","unit",[(.100,.019),(.116,.018),(.174,.060),(.163,.066)],-.375,.375,"brown-black","abs-grey",1.16)
    for i,z in enumerate(fins):
        f.slab("guide-fin-"+str(i),"unit",[(.105,.019),(.115,.018),(.168,.057),(.155,.062)],z-.004,z+.004,"teal-flat","san-gf",1.18)
    f.slab("discharge-flap","vane",[(.1105,.0018),(.122,.0038),(.160,.023),(.185,.044),(.176,.046),(.141,.025)],-.392,.392,"burnt-orange-flat","abs-grey",1.22)
    f.slab("temperature-display","unit",[(.206,.119),(.2108,.12),(.2108,.154),(.207,.155)],.320,.380,"teal-flat","display",1.24)
    ch=decisions(("Split-system indoor unit with a curved cover and swinging lower vane.","Split-Innengerät mit gewölbter Haube und schwenkbarer unterer Klappe."),("The dark top intake contrasts with the cream fascia and orange flap.","Der dunkle Einlass oben hebt sich von der cremefarbenen Blende und der orangen Klappe ab."),(f"{len(rails)} intake strips and {len(fins)} outlet fins.",f"{len(rails)} Einlassstege und {len(fins)} Auslasslamellen."),("Individual coil fins are omitted.","Einzelne Registerlamellen entfallen."))
    f.write(ch if s!=500 else None,ch,{"en":"Wall-mounted indoor air conditioner.","de":"Wandhängendes Klima-Innengerät."} if s==50 else None)
if __name__=="__main__":
    wall_unit(50,[(0,.012),(.063,0),(.112,.014),(.175,.061),(.205,.112),(.210,.180),(.204,.238),(.181,.273),(.138,.290),(.014,.290),(0,.278)],[.039,.054,.069,.084,.099,.114,.129],[-.32,-.24,-.16,-.08,0,.08,.16,.24,.32],[-.31,-.155,0,.155,.31])
    wall_unit(100,[(0,.012),(.064,0),(.117,.017),(.182,.072),(.210,.132),(.206,.233),(.180,.273),(.138,.290),(.014,.290),(0,.277)],[.042,.063,.084,.105,.126],[-.30,-.20,-.10,0,.10,.20,.30],[-.27,0,.27])
    wall_unit(200,[(0,.013),(.063,0),(.127,.025),(.188,.082),(.210,.154),(.204,.237),(.139,.290),(0,.280)],[.046,.082,.122],[-.28,-.14,0,.14,.28],[-.21,.21])
    wall_unit(500,[(0,.014),(.065,0),(.136,.032),(.194,.093),(.210,.171),(.200,.246),(.137,.290),(0,.280)],[.053,.111],[-.24,0,.24],[])
