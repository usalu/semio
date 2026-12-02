"""🧑‍🚀 Model the walking carrier and the small helmeted passenger on their shoulders."""
from repo_figure import figure
from bench_c import box,octa
f=figure("👤️humans/parent-with-child-on-shoulders")
f.mats={sw:"wool" for sw in ("hull","hull-deep","hull-lift","cyan","glow","magenta","holo","visor")}
f.bone_mat={}
for b in f.asset["rig"]["bones"]:
    n=b["id"]
    f.bone_mat[n]=("rubber" if "toddler-foot" in n else "padded-suit" if n.startswith("toddler") else "leather-glove" if n.startswith(("finger","hand","thumb")) else "denim" if n.startswith(("thigh","shank")) else "leather" if n.startswith(("foot","toe")) else "knit-hat" if n=="head" else "wool")

def jacket(d,bone,name,swatch,outline,half):
    d.plate(bone,name,swatch,outline,-half,half,role="body")

def sleeves(d,rows):
    for base,color,start,end,r0,r1,flat in rows:
        for side in "lr":
            bone=base+"-"+side
            d.tube(bone,bone,color,[(start,r0),(end,r1)],ls=flat,role="body")

def pairs(d,rows):
    for base,color,outline,width in rows:
        for side in "lr":
            bone=base+"-"+side
            jacket(d,bone,bone,color,outline,width)

def details(d,level):
    en,de,omit,fort=level
    d.decide(essence=(en,de), proportions=("The rider straddles the high collar; both adult hands follow the child's boots.","Das Kind sitzt über dem hohen Kragen, beide Hände der tragenden Person folgen den Kinderstiefeln."), simplified=("Outer coat plates move with the belt, the passenger has a separate spine, head and six paired limb segments.","Die Mantelplatten bewegen sich mit dem Gürtel, das Kind hat eigene Wirbelsäule, Kopf und sechs paarige Gliedabschnitte."),omitted=(omit,fort))

d=f.at(50)
jacket(d,"pelvis","coat-tails","hull-deep",[(-.316,-.138),(-.272,-.156),(-.016,-.14),(.019,-.098),(.008,.139),(-.253,.172),(-.318,.124)],.212)
jacket(d,"lumbar","waist-shell","hull",[(-.122,-.126),(-.059,-.181),(.171,-.173),(.207,-.112),(.184,.072),(-.067,.107),(-.12,.071)],.183)
jacket(d,"thorax","bolster","hull",[(-.048,-.143),(.035,-.194),(.24,-.186),(.314,-.116),(.327,.011),(.255,.101),(.001,.092)],.197)
jacket(d,"thorax","collar","hull-lift",[(.249,-.117),(.366,-.092),(.396,-.042),(.363,.079),(.276,.09),(.246,.04)],.121)
jacket(d,"neck","neck","hull-deep",box(-.016,-.056,.13,.048,.022),.052)
jacket(d,"head","pilot-helmet","hull",box(-.087,-.103,.157,.108,.056),.082)
jacket(d,"head","helm-crown","hull-lift",[(.077,-.103),(.129,-.09),(.171,-.047),(.167,.074),(.112,.111),(.071,.098)],.087)
jacket(d,"head","adult-visor","cyan",[(.002,-.1),(.081,-.107),(.099,-.078),(.053,-.04),(-.013,-.065)],.088)
jacket(d,"toddler-torso","pressure-suit","hull-lift",[(-.059,-.077),(.016,-.121),(.191,-.114),(.287,-.061),(.302,.034),(.248,.085),(.03,.095),(-.056,.067)],.107)
jacket(d,"toddler-neck","hood-coupling","hull-deep",box(-.014,-.044,.067,.041,.018),.04)
jacket(d,"toddler-head","bubble-shell","hull",box(-.046,-.091,.179,.099,.056),.075)
jacket(d,"toddler-head","signal-float","magenta",[(.196,-.03),(.222,-.031),(.242,-.008),(.232,.02),(.202,.026),(.189,.003)],.025)
jacket(d,"toddler-head","junior-visor","cyan",[(.001,-.088),(.099,-.094),(.138,-.05),(.068,-.024),(.005,-.05)],.078)
sleeves(d,[("upper-arm","hull",-.042,.35,.075,.061,.9),("forearm","hull-lift",-.028,.255,.057,.044,.96),("thigh","hull",-.042,.45,.102,.076,.88),("shank","hull-deep",-.051,.438,.08,.052,.85),("toddler-arm","hull-lift",-.024,.166,.054,.041,.98),("toddler-forearm","hull",-.021,.118,.039,.028,.96),("toddler-thigh","hull-lift",-.039,.218,.065,.054,.9),("toddler-shank","hull",-.031,.18,.054,.042,.92)])
pairs(d,[("hand","hull-deep",box(-.012,-.045,.111,.046,.023),.036),("fingers","hull",box(-.004,-.027,.049,.03,.013),.032),("fingertips","hull-deep",box(-.004,-.013,.048,.02,.01),.026),("thumb","hull",box(-.004,-.012,.059,.013,.008),.014),("thumbtip","hull-deep",box(0,-.013,.027,.014,.006),.013),("foot","hull",box(-.079,-.092,.147,.058,.024),.053),("toe","hull-deep",[(0,0),(.087,0),(.091,.027),(.053,.065),(0,.074)],.05),("toddler-hand","hull-deep",box(-.012,-.043,.082,.043,.023),.037),("toddler-foot","hull-deep",box(-.047,-.04,.119,.037,.021),.037)])
for side in "lr":
    d.bar("upper-arm-"+side,"guard-"+side,"hull-lift",octa(0,0,.079,.071),-.006,.087)
    d.bar("forearm-"+side,"cuff-light-"+side,"cyan",octa(0,0,.052,.051),.196,.213)
    d.bar("shank-"+side,"gaiter-"+side,"hull",octa(0,0,.067,.059),.315,.438)
    d.bar("toddler-shank-"+side,"boot-ring-"+side,"magenta",octa(0,0,.054,.049),.109,.143)
    d.bar("toddler-arm-"+side,"reflector-"+side,"cyan",octa(0,0,.049,.048),.071,.085)
jacket(d,"thorax","breast-light","cyan",box(.077,-.198,.219,-.181,.006),.071)
details(d,("A carrier in a double-tailed field coat holds the boots of a small rider in a pressure hood with a floating signal.","Eine tragende Person im geteilten Feldmantel hält die Stiefel eines Kindes mit Druckhaube und schwebendem Signal.","Woven wool, leather stitching and separate digits on the toddler's mitts.","Wollgewebe, Ledernähte und einzelne Finger an Kinderfäustlingen."))

d=f.at(100)
jacket(d,"pelvis","tail-panel","hull-deep",box(-.315,-.15,.011,.17,.055),.21)
jacket(d,"lumbar","belt-panel","hull",box(-.12,-.18,.207,.102,.046),.184)
jacket(d,"thorax","coat-front","hull",box(-.049,-.194,.318,.106,.066),.194)
jacket(d,"thorax","scarf","hull-lift",box(.256,-.117,.391,.083,.045),.121)
jacket(d,"neck","neck","hull-deep",box(-.018,-.058,.132,.054,.023),.051)
jacket(d,"head","field-helmet","hull",box(-.085,-.105,.171,.112,.062),.084)
jacket(d,"head","visorslit","cyan",[(.011,-.107),(.09,-.104),(.103,-.063),(.028,-.045)],.087)
jacket(d,"toddler-torso","hooded-suit","hull-lift",box(-.057,-.122,.3,.091,.068),.106)
jacket(d,"toddler-neck","neck-ring","hull-deep",box(-.017,-.046,.072,.041,.019),.04)
jacket(d,"toddler-head","helmet","hull",box(-.044,-.093,.178,.1,.058),.074)
jacket(d,"toddler-head","beacon","magenta",[(.192,-.027),(.22,-.034),(.242,-.004),(.224,.027),(.196,.026)],.029)
jacket(d,"toddler-head","shield","cyan",[(.001,-.089),(.115,-.09),(.131,-.057),(.071,-.023),(.012,-.046)],.077)
sleeves(d,[("upper-arm","hull",-.038,.355,.074,.062,.92),("forearm","hull-lift",-.027,.253,.057,.043,.96),("thigh","hull",-.039,.456,.1,.074,.89),("shank","hull-deep",-.051,.444,.079,.052,.87),("toddler-arm","hull",-.025,.168,.053,.041,.97),("toddler-forearm","hull-lift",-.02,.117,.038,.029,.98),("toddler-thigh","hull-lift",-.041,.219,.066,.053,.93),("toddler-shank","hull",-.028,.182,.053,.04,.95)])
pairs(d,[("hand","hull-deep",box(-.01,-.044,.192,.046,.027),.038),("foot","hull",box(-.078,-.092,.147,.057,.03),.053),("toe","hull-deep",box(-.003,0,.089,.072,.014),.049),("toddler-hand","hull-deep",box(-.012,-.043,.083,.043,.026),.037),("toddler-foot","hull-deep",box(-.044,-.043,.119,.038,.023),.037)])
for side in "lr":
    d.bar("toddler-shank-"+side,"boot-top-"+side,"magenta",octa(0,0,.052,.047),.111,.154)
details(d,("Two visor helmets and a single floating magenta beacon distinguish the rider and carrier.","Zwei Visierhelme und ein schwebendes magentafarbenes Signal unterscheiden Kind und tragende Person.","Finger hinges, ankle hardware, secondary sleeve lights and breast lighting.","Fingergelenke, Knöchelbeschläge, zusätzliche Ärmellichter und Brustlicht."))

d=f.at(200)
jacket(d,"pelvis","long-hem","hull-deep",box(-.313,-.149,.012,.17,.064),.211)
jacket(d,"lumbar","coat-waist","hull",box(-.124,-.183,.206,.103,.057),.181)
jacket(d,"thorax","coat","hull",box(-.047,-.194,.386,.101,.078),.19)
jacket(d,"neck","coupling","hull-deep",box(-.016,-.061,.132,.052,.027),.054)
jacket(d,"head","pilot-head","hull",box(-.085,-.106,.17,.113,.067),.084)
jacket(d,"toddler-torso","rider-shell","hull-lift",box(-.058,-.118,.298,.092,.074),.107)
jacket(d,"toddler-neck","hood-ring","hull-deep",box(-.018,-.043,.067,.041,.019),.039)
jacket(d,"toddler-head","signal-hood","hull",[( -.044,-.051),(.009,-.092),(.111,-.093),(.221,-.026),(.236,.006),(.172,.069),(.088,.098),(.009,.096),(-.044,.043)],.074)
jacket(d,"toddler-head","beacon-visor","cyan",[(.006,-.089),(.126,-.092),(.164,-.055),(.048,-.021),(.004,-.045)],.078)
sleeves(d,[("upper-arm","hull",-.037,.356,.075,.063,.94),("forearm","hull-deep",-.029,.25,.056,.046,.97),("thigh","hull",-.042,.454,.103,.076,.89),("shank","hull-deep",-.048,.445,.079,.054,.88),("toddler-arm","hull",-.024,.165,.053,.044,.98),("toddler-forearm","hull-deep",-.02,.119,.04,.03,.98),("toddler-thigh","hull",-.041,.22,.065,.056,.92),("toddler-shank","hull-deep",-.028,.184,.054,.041,.95)])
pairs(d,[("hand","hull-deep",box(-.011,-.045,.193,.047,.034),.037),("foot","hull-deep",box(-.079,-.092,.146,.055,.036),.053),("toe","hull-deep",box(-.004,0,.089,.07,.02),.049),("toddler-hand","hull",box(-.012,-.044,.082,.045,.028),.039),("toddler-foot","hull-deep",box(-.046,-.042,.118,.039,.026),.037)])
details(d,("A pointed signal hood and raised shoulder seat distinguish the passenger above the dark coat.","Spitze Signalhaube und erhöhter Schultersitz setzen das Kind vom dunklen Mantel ab.","Crown gap, separate adult visor and cuff panels.","Scheitelspalt, separates Erwachsenenvisier und Manschettenplatten."))

d=f.at(500,False)
jacket(d,"pelvis","coat-tail","hull-deep",box(-.311,-.145,.01,.17,.067),.21)
jacket(d,"lumbar","coat-belt","hull",box(-.121,-.181,.206,.101,.065),.181)
jacket(d,"thorax","shoulder-deck","hull",box(-.047,-.193,.383,.101,.084),.191)
jacket(d,"neck","pivot","hull-deep",box(-.017,-.061,.131,.051,.035),.053)
jacket(d,"head","pilot","hull-deep",box(-.084,-.103,.17,.112,.074),.084)
jacket(d,"toddler-torso","passenger","hull",box(-.058,-.121,.299,.092,.084),.108)
jacket(d,"toddler-head","crest","hull",[(-.043,-.043),(.022,-.091),(.122,-.092),(.233,-.005),(.151,.079),(.068,.102),(-.039,.042)],.074)
jacket(d,"toddler-head","signal","cyan",[(.008,-.088),(.137,-.09),(.187,-.041),(.082,-.006),(.012,-.029)],.077)
sleeves(d,[("upper-arm","hull",-.036,.356,.074,.063,.95),("forearm","hull-deep",-.031,.25,.056,.046,.98),("thigh","hull",-.039,.455,.101,.077,.9),("shank","hull-deep",-.048,.445,.078,.054,.9),("toddler-arm","hull",-.025,.162,.053,.044,1),("toddler-forearm","hull-deep",-.02,.119,.04,.03,1),("toddler-thigh","hull",-.039,.221,.067,.055,.93),("toddler-shank","hull-deep",-.029,.183,.053,.04,.98)])
pairs(d,[("hand","hull",box(-.011,-.044,.191,.047,.035),.038),("foot","hull-deep",box(-.08,-.092,.147,.056,.039),.054),("toe","hull-deep",box(-.006,0,.09,.071,.02),.05),("toddler-hand","hull",box(-.012,-.042,.083,.044,.03),.038),("toddler-foot","hull-deep",box(-.047,-.043,.12,.038,.029),.037)])
details(d,("The child sits on the carrier's two raised arms; a single cyan shield marks the high point of the pair.","Das Kind sitzt über den beiden erhobenen Armen der tragenden Person. Ein cyanfarbenes Schild markiert den Hochpunkt des Paars.","Jewellery, seams, individual fingers and secondary lights.","Schmuck, Fugen, einzelne Finger und Zusatzlichter."))
f.write(("The walking adult supports a separately articulated, helmeted child astride the shoulders.","Die gehende Person trägt ein separat gegliedertes Kind mit Helm rittlings auf den Schultern."))
