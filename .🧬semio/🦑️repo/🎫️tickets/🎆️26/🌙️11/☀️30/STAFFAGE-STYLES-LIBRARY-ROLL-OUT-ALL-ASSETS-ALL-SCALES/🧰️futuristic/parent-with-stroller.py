"""🛞 A caregiver pushes a suspended nursery pod on open ring wheels."""
from repo_figure import figure
from bench_c import box,octa
f=figure("👤️humans/parent-with-stroller")
f.mats={s:"stroller-textile" for s in ("hull","hull-deep","hull-lift","cyan","glow","holo","visor","magenta")}
f.bone_mat={b["id"]:("rubber" if "wheel" in b["id"] else "stroller-textile" if "stroller" in b["id"] else "snowsuit" if "child" in b["id"] else "leather-shoe" if b["id"].startswith(("toe","foot")) else "winter-jacket") for b in f.asset["rig"]["bones"]}

def shells(d,rows):
    for name,color,start,end,back,front,w,cut in rows:
        names=[name+s for s in ("-l","-r")] if name in ("upper-arm","forearm","hand","thigh","shank","foot","toe","child-upper-arm","child-forearm","child-thigh","child-shin","child-foot") else [name]
        for bone in names:
            d.plate(bone,bone,color,box(start,back,end,front,cut),-w,w,role="body")

def carriage(d,seat,binshape,push,back,front,hood,bar,hoodbone):
    d.plate("stroller","pod-seat","hull",seat,.003,.381)
    d.plate("stroller","belly","hull-deep",binshape,-.003,.386)
    d.plate("stroller","push-grip","hull-deep",box(-.021,-.021,.02,.021,.009),-.028,.411)
    for side,lo,hi in [("near",-.064,-.037),("far",.422,.45)]:
        for id,shape in (("handle",push),("rear-stay",back),("front-stay",front)):
            d.plate("stroller",id+"-"+side,"hull-lift" if id=="handle" and d.scale<200 else "hull",shape,lo,hi,mat="aluminium",role="body")
    d.plate(hoodbone,"hood-shell","hull",hood,-.007,.39,role="body")
    d.plate("stroller","guard","hull-deep",bar,-.012,.393)

def tyres(d,rear,front,rim,smallrim,lit):
    for side,back,small in [("near",(-.107,-.059),(-.038,-.006)),("far",(.444,.493),(.392,.424))]:
        for bone,id,r,t,span in [("wheel-rear","drive",rear,rim,back),("wheel-front","castor",front,smallrim,small)]:
            d.ring(bone,id+"-"+side,"hull-deep",(0,0),r,t,*span,role="body")
            if lit:
                d.ring(bone,"light-"+id+"-"+side,"cyan",(0,0),t+.009,t-.009,span[0]-.001,span[1]+.001,role="body")

def describe(d,english,german,omit,omitted):
    d.decide(essence=(english,german),proportions=("A tall rear wheel and small front castor support a deep seat and a separate under-seat basket.","Ein großes Hinterrad und eine kleine vordere Lenkrolle tragen eine tiefe Sitzschale und den separaten Unterkorb."),simplified=("Push arms meet the yoke at the rear axle. The canopy folds above the passenger.","Die Schubarme treffen den Bügel an der Hinterachse. Das Verdeck faltet sich über dem Kind."),omitted=(omit,omitted))

d=f.at(50)
shells(d,[("pelvis","hull-deep",-.093,.116,-.11,.115,.151,.038),("torso","hull",-.018,.482,-.138,.13,.188,.064),("neck","hull-deep",-.026,.09,-.058,.061,.055,.022),("head","hull",-.124,.167,-.109,.092,.084,.057),("upper-arm","hull",-.044,.35,-.074,.074,.066,.032),("forearm","hull-lift",-.024,.27,-.046,.048,.045,.02),("hand","hull-deep",-.012,.116,-.023,.038,.038,.013),("thigh","hull",-.033,.446,-.1,.089,.082,.042),("shank","hull-deep",-.029,.437,-.069,.063,.058,.032),("foot","hull",-.077,.135,-.08,.011,.044,.018),("toe","hull-deep",-.022,.09,0,.065,.044,.014),("child","hull-lift",-.096,.049,-.061,.255,.09,.032),("child-head","hull",-.03,.154,-.095,.067,.067,.038)])
carriage(d,[(.109,-.081),(.138,-.057),(.177,-.081),(.293,-.503),(.507,-.504),(.584,-.66),(.548,-.704),(.475,-.619),(.259,-.604),(.222,-.557)],[(.309,-.685),(.742,-.678),(.695,-.805),(.644,-.832),(.364,-.829)], [(-.016,.005),(.017,.017),(.374,-.482),(.365,-.513),(.336,-.506)],[(.34,-.487),(.375,-.505),(.297,-.851),(.259,-.84)],[(.348,-.509),(.366,-.481),(.808,-.728),(.819,-.759),(.785,-.769)],[(.001,.003),(.031,-.001),(.274,.093),(.267,.139),(.176,.226),(.122,.263),(.092,.235)],[(.332,-.408),(.463,-.354),(.496,-.358),(.492,-.387),(.347,-.438)],"stroller-hood")
tyres(d,.159,.079,.102,.049,True)
d.plate("stroller","chassis-light","cyan",[(.345,-.708),(.707,-.706),(.694,-.732),(.357,-.736)],-.006,.389)
d.plate("stroller-hood","tinted-roof","holo",[(.037,.044),(.228,.117),(.17,.189),(.122,.219),(.09,.17)],-.012,.395,role="body")
d.plate("head","visor","cyan",[(.004,-.109),(.086,-.111),(.105,-.077),(.024,-.054)],-.088,.088)
d.plate("child-head","face-window","cyan",[(.016,-.095),(.089,-.09),(.121,-.055),(.049,-.039)],-.07,.07)
for side in "lr":
    d.bar("upper-arm-"+side,"pauldron-"+side,"hull-lift",octa(0,0,.081,.072),-.012,.095)
    d.bar("forearm-"+side,"glove-cuff-"+side,"magenta",octa(0,0,.054,.047),.217,.25)
d.plate("torso","shoulder-yoke","hull-lift",box(.31,-.141,.435,.103,.034),-.192,.192)
describe(d,"A ring-wheeled nursery pod with a floating glazed hood, mounted on a folding yoke and pushed by a suited caregiver.","Eine Kinderkapsel auf Ringrädern mit schwebender Glashaube auf einem Faltbügel wird von einer Person im Schutzanzug geschoben.","Spokes, textile wrinkles and tyre texture.","Speichen, Stofffalten und Reifenprofil.")

d=f.at(100)
shells(d,[("pelvis","hull-deep",-.092,.117,-.109,.114,.151,.044),("torso","hull",-.014,.483,-.139,.128,.187,.076),("neck","hull-deep",-.027,.091,-.057,.06,.055,.025),("head","hull",-.123,.168,-.108,.091,.084,.063),("upper-arm","hull",-.042,.348,-.073,.075,.066,.039),("forearm","hull-lift",-.025,.27,-.047,.048,.045,.024),("hand","hull-deep",-.011,.114,-.024,.037,.036,.016),("thigh","hull",-.032,.446,-.101,.088,.083,.05),("shank","hull-deep",-.031,.437,-.069,.064,.058,.036),("foot","hull",-.076,.136,-.08,.012,.044,.021),("toe","hull-deep",-.023,.09,0,.066,.044,.017),("child","hull-lift",-.092,.05,-.063,.254,.09,.037),("child-neck","hull-deep",-.011,.065,-.035,.035,.034,.016),("child-head","hull",-.028,.154,-.095,.065,.066,.045),("child-upper-arm","hull",0,.107,-.035,.035,.035,.015),("child-forearm","hull-deep",0,.104,-.034,.035,.034,.014),("child-thigh","hull",-.023,.18,-.052,.046,.048,.025),("child-shin","hull-deep",-.024,.149,-.039,.035,.043,.023)])
carriage(d,[(.109,-.072),(.168,-.053),(.297,-.493),(.508,-.502),(.581,-.653),(.544,-.706),(.465,-.618),(.251,-.608),(.208,-.539)],[(.31,-.684),(.74,-.676),(.706,-.787),(.638,-.831),(.366,-.824)],[(-.018,.006),(.016,.021),(.376,-.485),(.36,-.518),(.327,-.50)],[(.335,-.485),(.377,-.505),(.296,-.85),(.259,-.839)],[(.339,-.508),(.365,-.478),(.808,-.723),(.818,-.755),(.779,-.774)],[(0,.007),(.035,-.002),(.273,.09),(.267,.141),(.185,.222),(.119,.263),(.075,.204)],[(.329,-.405),(.466,-.351),(.497,-.357),(.49,-.391),(.343,-.437)],"stroller-hood")
tyres(d,.158,.08,.096,.043,True)
d.plate("head","visor","cyan",[(.004,-.108),(.098,-.109),(.103,-.063),(.028,-.047)],-.087,.087)
d.plate("stroller-hood","solar-panel","holo",[(.05,.056),(.229,.119),(.17,.196),(.12,.214)],-.012,.394,role="body")
describe(d,"A glazed hood sits above the infant's segmented suit. Cyan rings pick out all four wheels.","Eine Glashaube sitzt über dem gegliederten Kinderanzug. Cyanfarbene Ringe markieren alle vier Räder.","Glove lights, under-basket lamps and individual hood ribs.","Handschuhlichter, Unterkorbleuchten und einzelne Verdeckrippen.")

d=f.at(200)
shells(d,[("pelvis","hull-deep",-.09,.116,-.11,.113,.151,.049),("torso","hull",-.015,.482,-.137,.128,.186,.08),("neck","hull-deep",-.025,.09,-.057,.06,.055,.028),("head","hull",-.121,.17,-.109,.092,.083,.068),("upper-arm","hull",-.041,.349,-.074,.073,.066,.042),("forearm","hull-deep",-.024,.271,-.047,.048,.046,.028),("hand","hull",-.012,.115,-.024,.036,.037,.018),("thigh","hull",-.031,.446,-.101,.088,.084,.058),("shank","hull-deep",-.03,.438,-.07,.064,.058,.04),("foot","hull",-.076,.136,-.08,.011,.044,.025),("toe","hull-deep",-.024,.089,0,.066,.044,.02),("child","hull",-.096,.049,-.062,.253,.09,.043),("child-head","hull-lift",-.029,.155,-.093,.065,.066,.05)])
carriage(d,[(.107,-.066),(.168,-.057),(.301,-.488),(.501,-.493),(.581,-.651),(.538,-.706),(.458,-.627),(.244,-.608)],[(.311,-.683),(.739,-.68),(.694,-.791),(.63,-.83),(.365,-.824)],[(-.02,.005),(.016,.024),(.382,-.482),(.354,-.522),(.325,-.502)],[(.33,-.486),(.383,-.504),(.3,-.849),(.254,-.841)],[(.332,-.509),(.365,-.473),(.816,-.72),(.822,-.757),(.774,-.777)],[(.001,.003),(.049,-.001),(.275,.097),(.258,.153),(.123,.263),(.071,.198)],[(.328,-.409),(.472,-.348),(.5,-.361),(.482,-.397),(.35,-.441)],"stroller-hood")
tyres(d,.159,.08,.091,.037,False)
d.plate("stroller-hood","canopy-light","cyan",[(.056,.059),(.232,.12),(.215,.154),(.083,.12)],-.013,.397,role="body")
describe(d,"An angular luminous nursery hood rises above four open wheel modules.","Eine kantige leuchtende Kinderhaube erhebt sich über vier offene Radmodule.","Visor slit, wheel pinstripes and inset glass.","Visierschlitz, Radzierstreifen und eingelassene Scheibe.")

d=f.at(500,False)
shells(d,[("pelvis","hull-deep",-.093,.117,-.107,.112,.151,.052),("torso","hull",-.015,.481,-.138,.129,.188,.084),("head","hull",-.123,.166,-.109,.093,.083,.07),("upper-arm","hull",-.041,.35,-.074,.074,.066,.045),("forearm","hull-deep",-.024,.27,-.048,.047,.046,.03),("hand","hull",-.011,.114,-.024,.035,.037,.019),("thigh","hull",-.031,.447,-.101,.089,.083,.063),("shank","hull-deep",-.03,.439,-.069,.064,.059,.044),("foot","hull",-.077,.136,-.08,.011,.044,.029),("toe","hull-deep",-.022,.09,0,.065,.044,.023),("child","hull",-.094,.049,-.063,.254,.09,.045),("child-neck","hull-deep",-.011,.064,-.036,.034,.034,.02),("child-head","hull",-.028,.154,-.093,.065,.066,.054),("child-upper-arm","hull",0,.108,-.036,.035,.035,.019),("child-forearm","hull-deep",0,.103,-.034,.035,.034,.017),("child-thigh","hull",-.021,.182,-.052,.046,.047,.031),("child-foot","hull-deep",-.014,.084,-.038,.041,.035,.022)])
carriage(d,[(.104,-.069),(.168,-.055),(.306,-.482),(.491,-.492),(.58,-.647),(.531,-.711),(.448,-.632),(.238,-.609)],[(.308,-.678),(.742,-.677),(.699,-.786),(.622,-.832),(.366,-.825)],[(-.021,.005),(.019,.025),(.384,-.479),(.357,-.526),(.32,-.504)],[(.324,-.484),(.389,-.5),(.302,-.851),(.25,-.84)],[(.326,-.51),(.364,-.465),(.82,-.718),(.827,-.756),(.77,-.781)],[(.124,-.219),(.181,-.224),(.447,-.118),(.436,-.062),(.313,.053),(.222,.028)],[(.321,-.407),(.465,-.345),(.504,-.358),(.484,-.404),(.348,-.447)],"stroller")
tyres(d,.159,.08,.078,.028,False)
d.plate("stroller","canopy-signal","cyan",[(.18,-.177),(.39,-.105),(.367,-.046),(.203,-.113)],-.014,.397,role="body")
describe(d,"The lit canopy and unequal wheel diameters identify the nursery pod.","Leuchthaube und unterschiedliche Raddurchmesser kennzeichnen die Kinderkapsel.","Separate hood glazing, wheel lamps and trim.","Separate Haubenverglasung, Radlichter und Blenden.")
f.write(("A layered armoured caregiver pushes a pram with a glazed folding canopy and four independently posed wheel rings.","Eine Betreuungsperson im gegliederten Schutzanzug schiebt einen Wagen mit gläsernem Faltverdeck und vier beweglichen Radringen."))
