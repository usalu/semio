"""🧹 Low two-wheel canister, ten articulated hose sections, telescopic wand and brush head."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-62-study"
def cleaner(s,hull,lid,ribU,exhaust,brushes):
    f=Fig("vacuum-cleaner","🔌️appliances/vacuum-cleaner",s,pen={50:.0042,100:.0034,200:.0025,500:.0018}[s])
    f.stack("canister","body",hull,"burnt-orange-flat","abs-red",1.14)
    f.stack("perimeter-bumper","body",[(.171,0,.249,.126,3),(.181,0,.251,.128,3),(.188,0,.247,.125,3)],"brown-black","abs-grey",1.17)
    f.stack("hinged-lid","body",lid,"mustard-flat","abs-red",1.18)
    for i,z in enumerate([-.1375,.1375]):
        f.orb("rear-tyre-"+str(i),"wheel",(-.170,.060,z),(.060,.060,.0125),"brown-black","rubber-wheel",1.21)
        f.orb("rear-wheel-cap-"+str(i),"wheel",(-.170,.060,z*1.028),(.038,.038,.009),"teal-flat","abs-grey",1.22)
    f.orb("caster-wheel","caster",(.180,.020,0),(.020,.020,.013),"brown-black","rubber-wheel",1.10)
    if s!=500:f.path("carry-handle","body",[(-.100,.240,0,.009),(-.079,.274,0,.008),(.023,.274,0,.008),(.042,.239,0,.009)],"teal-flat","abs-grey",1.21)
    for i,z in enumerate([-.060,.060]):f.orb("foot-button-"+str(i),"body",(-.120,.230,z),(.032,.009,.017),"teal-flat","abs-grey",1.20)
    for i,z in enumerate(exhaust):f.path("exhaust-"+str(i),"body",[(-.247,.102,z,.0025),(-.239,.148,z,.0025)],"brown-black","abs-grey",1.18)
    f.run("socket","body",[(.235,.125,.032,.032,2),(.264,.125,.031,.031,2)],"teal-flat","abs-grey",1.20)
    for i in range(10):
        b="hose-"+str(i+1)
        f.turned(b+"-wall",b,[(-.007,0),(-.007,.017),(.016,.020),(.134,.020),(.152,.018),(.152,0)],"brown-black","hose-pvc",1.18)
        for j,u in enumerate(ribU):f.turned(b+"-rib-"+str(j),b,[(u,.019),(u+.002,.022),(u+.007,.022),(u+.009,.019)],"teal-flat","hose-pvc",1.19)
    f.turned("handgrip","grip",[(0,0),(0,.021),(.025,.025),(.145,.024),(.195,.020),(.195,0)],"burnt-orange-flat","abs-grey",1.22)
    f.orb("air-slider","grip",(1.859,.148,0),(.024,.006,.010),"brown-black","abs-grey",1.23)
    f.turned("outer-wand","wand",[(0,0),(0,.015),(.451,.015),(.451,0)],"mustard-flat","tube-steel",1.21)
    f.turned("wand-lock","wand",[(.411,0),(.411,.020),(.455,.020),(.465,.016),(.465,0)],"teal-flat","abs-grey",1.22)
    f.turned("telescopic-end","wand",[(.449,0),(.449,.012),(.855,.012),(.855,0)],"cream","tube-steel",1.20)
    f.path("nozzle-neck","nozzle",[(2.794,.125,0,.015),(2.817,.123,0,.014),(2.825,.103,0,.012)],"teal-flat","abs-grey",1.22)
    f.stack("floor-nozzle","nozzle",[(.082,2.815,.040,.130,7),(.091,2.815,.043,.133,8),(.109,2.815,.038,.129,7),(.114,2.812,.020,.087,6)],"teal-flat","abs-grey",1.21)
    for i,x in enumerate(brushes):f.path("brush-rail-"+str(i),"nozzle",[(x,.080,-.126,.003),(x,.080,.126,.003)],"brown-black","nylon-bristle",1.19)
    ch=decisions(("Two-wheel floor vacuum with an articulated corrugated hose.","Zweirädriger Bodenstaubsauger mit gegliedertem Wellschlauch."),("The wheeled canister leads to a grip, telescopic tube and broad brush.","Am rollenden Kessel schließen Griff, Teleskoprohr und breite Bürste an."),(f"{len(ribU)} ridges per hose segment.",f"{len(ribU)} Rippen je Schlauchabschnitt."),("Separate nylon filaments are omitted.","Einzelne Nylonborsten entfallen."))
    f.write(ch,ch,{"en":"Canister vacuum cleaner with telescopic wand.","de":"Bodenstaubsauger mit Teleskoprohr."} if s==50 else None)
if __name__=="__main__":
    cleaner(50,[(.035,-.028,.137,.080,3),(.052,-.015,.190,.104,3),(.084,-.006,.226,.120,3),(.132,0,.248,.125,3),(.185,0,.249,.124,3)],[(.185,0,.246,.124,3),(.210,-.006,.224,.119,3),(.230,-.014,.181,.101,3),(.245,-.029,.115,.069,3)],[.017,.041,.065,.089,.113,.137],[-.056,-.042,-.028,-.014,0,.014,.028,.042,.056],[2.780,2.846])
    cleaner(100,[(.035,-.027,.139,.081,3),(.061,-.012,.202,.110,3),(.122,0,.245,.125,3),(.185,0,.249,.124,3)],[(.185,0,.246,.124,3),(.211,-.007,.222,.118,3),(.231,-.015,.177,.100,3),(.245,-.028,.115,.069,3)],[.021,.059,.097,.135],[-.054,-.032,-.011,.011,.032,.054],[2.780,2.846])
    cleaner(200,[(.035,-.026,.141,.082,3),(.078,-.009,.217,.117,3),(.136,0,.248,.125,3),(.185,0,.249,.124,3)],[(.185,0,.246,.124,3),(.220,-.010,.205,.112,3),(.245,-.028,.117,.070,3)],[.032,.094],[-.050,-.017,.017,.050],[2.781])
    cleaner(500,[(.035,-.024,.144,.084,3),(.091,-.007,.229,.120,3),(.185,0,.249,.124,3)],[(.185,0,.246,.124,3),(.222,-.011,.200,.110,3),(.245,-.028,.119,.071,3)],[.066],[-.037,.037],[2.781])
