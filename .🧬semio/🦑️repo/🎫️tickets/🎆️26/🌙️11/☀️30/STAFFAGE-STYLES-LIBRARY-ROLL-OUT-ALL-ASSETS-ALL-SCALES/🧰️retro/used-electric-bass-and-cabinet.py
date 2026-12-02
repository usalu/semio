"""🎸 Four-string bass in a padded A-stand beside a separate amplifier head and four-driver cabinet."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-60-study"
def bass(s,outline,frets,ventY,strings,controls):
    f=Fig("used-electric-bass-and-cabinet","🔌️appliances/used-electric-bass-and-cabinet",s,pen={50:.0045,100:.0035,200:.0025,500:.0018}[s])
    def box(tag,b,x0,x1,y0,y1,z0,z1,col,mat,z):
        f.slab(tag,b,[(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1,col,mat,z)
    box("cabinet-tolex","cabinet",-.210,.198,.095,.755,-.310,.310,"teal-flat","plywood-tolex",1.14)
    box("front-frame","cabinet",.192,.210,.095,.755,-.310,.310,"burnt-orange-flat","plywood-tolex",1.16)
    box("grille","cabinet",.206,.211,.123,.727,-.282,.282,"brown-black","grille-steel",1.18)
    for i,(y,z) in enumerate([(.273,-.139),(.273,.139),(.576,-.139),(.576,.139)]):
        f.run("cone-"+str(i),"cabinet",[(.211,y,.120,.120,2),(.212,y,.115,.115,2)],"teal-flat","grille-steel",1.19,zc=z)
        f.run("dust-cap-"+str(i),"cabinet",[(.212,y,.043,.043,2),(.213,y,.038,.038,2)],"brown-black","grille-steel",1.20,zc=z)
    for i,y in enumerate(ventY):f.path("grille-bar-"+str(i),"cabinet",[(.214,y,-.273,.002),(.214,y,.273,.002)],"brown-black","grille-steel",1.21)
    for name,x,z in [("front-l",.115,.255),("front-r",.115,-.255),("rear-l",-.165,.255),("rear-r",-.165,-.255)]:
        f.orb("wheel-"+name,"wheel-"+name,(x,.0375,z),(.0375,.0375,.013),"brown-black","pu-wheel",1.08)
        f.path("castor-"+name,"castor-"+name,[(x,.038,z,.006),(x+.011,.074,z,.008),(x+.011,.100,z,.008)],"mustard-flat","zinc-steel",1.10)
    box("amp-head","head",-.150,.150,.765,1.005,-.275,.275,"burnt-orange-flat","chassis-steel",1.14)
    box("faceplate","head",.149,.152,.785,.985,-.259,.259,"mustard-flat","aluminium",1.19)
    for i,z in enumerate(controls):
        f.run("control-"+str(i),"head",[(.152,.875,.014,.014,2),(.167,.875,.012,.012,2)],"brown-black","knob-abs",1.22,zc=z)
    f.path("carry-handle","head",[(0,1.007,-.095,.008),(0,1.029,-.069,.008),(0,1.029,.069,.008),(0,1.007,.095,.008)],"brown-black","handle-vinyl",1.18)
    for j,z in enumerate([-.650,-.390]):
        f.path("stand-leg-"+str(j),"stand",[(.574,.008,z,.008),(.516,.331,z,.008),(.447,.607,z,.008)],"brown-black","stand-steel",1.11)
        f.path("cradle-"+str(j),"stand",[(.528,.195,z,.009),(.586,.182,z,.010),(.606,.211,z,.009)],"mustard-flat","pe-foam",1.13)
    f.path("rear-foot","stand-rear-leg",[(.216,.008,-.520,.008),(.447,.607,-.520,.008)],"brown-black","stand-steel",1.10)
    f.path("crossbar","stand",[(.447,.607,-.650,.008),(.447,.607,-.390,.008)],"teal-flat","stand-steel",1.11)
    f.path("upright-yoke","stand",[(.446,.598,-.520,.009),(.445,.780,-.520,.009)],"brown-black","stand-steel",1.13)
    f.path("yoke","stand",[(.458,.788,-.573,.007),(.447,.778,-.553,.009),(.447,.778,-.490,.009),(.458,.788,-.469,.007)],"mustard-flat","pe-foam",1.15)
    f.board("offset-body","bass",outline,-.023,.024,"burnt-orange-flat","alder-finish",1.24)
    f.board("pickguard","bass",[(.149,-.110),(.157,-.059),(.238,.072),(.338,.080),(.339,.031),(.292,-.028),(.300,-.093),(.247,-.125)],-.025,-.023,"cream","pickguard-pvc",1.25)
    f.board("maple-neck","bass",[(.341,-.032),(.951,-.021),(.956,.022),(.342,.032)],-.017,.018,"mustard-flat","maple",1.26)
    f.board("dark-fretboard","bass",[(.343,-.032),(.955,-.021),(.955,.021),(.343,.032)],-.022,-.017,"brown-black","rosewood",1.27)
    f.board("headstock","bass",[(.945,-.022),(.994,-.038),(1.079,-.055),(1.152,-.057),(1.169,-.032),(1.162,.007),(1.129,.026),(1.075,.029),(.998,.015),(.945,.022)],-.015,.015,"mustard-flat","maple",1.26)
    for i,u in enumerate([.989,1.035,1.081,1.128]):
        f.board("machine-head-"+str(i),"bass",[(u-.010,-.068),(u+.009,-.071),(u+.010,-.040),(u-.006,-.035)],-.006,.008,"cream","chrome-hardware",1.28)
    for tag,u,w,h,col,mat in [("bridge",.083,.037,.021,"mustard-flat","chrome-hardware"),("split-pickup-low",.218,.026,.008,"brown-black","pickup-abs"),("split-pickup-high",.240,.024,.008,"brown-black","pickup-abs")]:
        shift=.017 if tag.endswith("low") else -.017 if tag.endswith("high") else 0
        f.board(tag,"bass",[(u-h,shift-w),(u+h,shift-w),(u+h,shift+w),(u-h,shift+w)],-.031,-.025,col,mat,1.29)
    for i,u in enumerate(frets):f.board("fret-"+str(i),"bass",[(u,-.025),(u+.002,-.025),(u+.002,.025),(u,.025)],-.023,-.022,"mustard-flat","chrome-hardware",1.28)
    for i,w in enumerate(strings):f.board("string-"+str(i),"bass",[(.083,w-.0007),(.957,w*.63-.0007),(1.124-i*.043,-.027),(1.125-i*.043,-.026),(.957,w*.63+.0007),(.083,w+.0007)],-.033,-.032,"cream","nickel-string",1.30)
    for shape in f.views["plan"]:
        if shape["id"]=="cabinet-tolex" or shape["id"]=="amp-head":shape["z"]+=.055
    ch=decisions(("Long-scale four-string bass and portable bass stack.","Langmensuriger Viersaiter mit transportablem Bassstack."),("The offset body sits in its own A-stand, beside four speaker cones and a separate head.","Der versetzte Korpus steht im A-Ständer neben vier Lautsprechern und separatem Topteil."),(f"{len(frets)} fret marks and {len(ventY)} grille bars.",f"{len(frets)} Bundmarken und {len(ventY)} Gitterstäbe."),("Individual grille apertures are omitted.","Einzelne Gitteröffnungen entfallen."))
    f.write(ch,ch,{"en":"Used four-string electric bass and cabinet.","de":"Gebrauchter E-Bass mit Lautsprecherbox."} if s==50 else None)
if __name__=="__main__":
    bass(50,[(0,-.038),(.011,-.096),(.040,-.140),(.090,-.163),(.156,-.165),(.211,-.145),(.265,-.113),(.301,-.110),(.360,-.122),(.449,-.103),(.505,-.067),(.494,-.053),(.439,-.063),(.397,-.043),(.373,-.018),(.370,.037),(.417,.072),(.426,.096),(.401,.110),(.356,.090),(.311,.086),(.267,.106),(.212,.145),(.155,.169),(.088,.159),(.043,.124),(.010,.068)],[.362,.397,.434,.474,.516,.560,.608,.659,.713,.770,.831,.894], [.150,.196,.242,.288,.334,.380,.426,.472,.518,.564,.610,.656,.702],[-.025,-.008,.008,.025],[-.211,-.163,-.115,-.067,-.019,.029,.077,.125,.173])
    bass(100,[(0,-.046),(.034,-.138),(.102,-.165),(.161,-.162),(.266,-.112),(.315,-.109),(.366,-.122),(.451,-.101),(.503,-.066),(.490,-.054),(.435,-.062),(.375,-.017),(.374,.038),(.424,.082),(.417,.105),(.354,.089),(.306,.087),(.214,.144),(.149,.168),(.079,.156),(.019,.094)],[.376,.438,.502,.573,.650,.733,.826,.918],[.165,.239,.313,.387,.461,.535,.609,.683],[-.025,-.008,.008,.025],[-.205,-.147,-.089,-.031,.027,.085,.143,.201])
    bass(200,[(0,-.052),(.043,-.145),(.110,-.165),(.180,-.156),(.284,-.109),(.367,-.121),(.503,-.068),(.488,-.053),(.428,-.059),(.374,-.012),(.378,.044),(.423,.082),(.410,.103),(.316,.085),(.208,.148),(.146,.168),(.069,.150),(.015,.084)],[.400,.501,.615,.749,.895],[.193,.316,.439,.562,.685],[-.023,0,.023],[-.202,-.120,-.039,.042,.123,.204])
    bass(500,[(0,-.054),(.049,-.148),(.140,-.163),(.286,-.108),(.368,-.121),(.500,-.069),(.474,-.051),(.427,-.058),(.370,.008),(.420,.083),(.407,.102),(.314,.085),(.204,.149),(.132,.167),(.052,.141)],[.442,.625,.852],[.221,.426,.633],[-.019,.019],[-.196,-.066,.066,.196])
