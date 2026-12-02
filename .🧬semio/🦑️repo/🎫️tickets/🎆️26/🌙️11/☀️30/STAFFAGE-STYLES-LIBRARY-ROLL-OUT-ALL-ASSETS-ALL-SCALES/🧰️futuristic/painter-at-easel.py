"""🎨 Draw a field illustrator at an inclined holographic drafting easel."""
from repo_figure import figure
from bench_c import box, octa

folder="👤️humans/painter-at-easel"
artist=figure(folder)
artist.mats={s:"tweed" for s in ["hull-deep","hull","hull-lift","cyan","glow","holo","magenta","visor"]}
artist.bone_mat={b["id"]:("oiled-beech" if b["id"].startswith("easel") else "wool-trouser" if b["id"].startswith(("pelvis","thigh","shank")) else "leather-shoe" if b["id"].startswith(("foot","toe")) else "tweed") for b in artist.asset["rig"]["bones"]}
artist.bone_mat.update(head="cap-tweed",neck="skin",canvas="primed-canvas",brush="lacquered-brush",palette="palette-plywood")

def field(sheet, rows):
    for bone,swatch,u0,u1,v0,v1,corner,width in rows:
        names=[bone+"-"+s for s in "lr"] if bone in ("arm","forearm","hand","thigh","shank","foot","toe") else [bone]
        for name in names:
            profile=box(u0,v0,u1,v1,corner)
            if bone=="foot":
                shoes={50:[(-.058,-.014),(.159,-.014),(.166,.025),(.086,.073),(-.012,.094),(-.061,.052)],100:[(-.06,-.014),(.162,-.014),(.168,.026),(.077,.078),(-.018,.092),(-.063,.043)],200:[(-.064,-.014),(.199,-.014),(.215,.012),(.149,.061),(.001,.093),(-.065,.047)],500:[(-.065,-.014),(.206,-.014),(.216,.012),(.126,.071),(-.013,.09),(-.062,.046)]}
                profile=artist.sag(name,shoes[sheet.scale])
            if bone=="toe":
                profile=box(-.009,0,.065,.044,.008) if sheet.scale==50 else box(-.012,0,.066,.046,.012)
            sheet.plate(name,name,swatch,profile,-width,width,role="body")

def tripod(sheet,legs,mast,support,panel,slate,stylus):
    for name,length,foot,tip in legs:
        sheet.plate(name,name,"hull-deep" if name.endswith("back") else "hull",[(0,-foot),(length-.07,-tip),(length,0),(length-.055,tip),(.045,foot),(0,foot*.72)],-foot,foot)
    length,half=mast
    sheet.bar("easel-mast","slide","hull-lift",octa(0,0,half,half),0,length)
    low,high,r=support
    sheet.plate("easel","locking-arm","hull-deep",[(.13,low),(.61,low),(.651,(low+high)/2),(.607,high),(.159,high)],-r,r)
    drawing,depth=panel
    sheet.slab("canvas","display","hull",drawing,-depth,0)
    outline,thickness=slate
    sheet.slab("palette","palette","hull-lift",outline,-thickness,thickness)
    length,half=stylus
    sheet.plate("brush","stylus","hull-deep",[(0,-half),(.13,-half*1.25),(length,0),(.14,half),(0,half)],-half,half)

def inscribe(sheet, profile, low, high, swatch, name):
    sheet.slab("canvas",name,swatch,profile,low,high,role="body" if sheet.scale==500 else None,lift=2)

def copy(sheet,description,de,omit,omitted):
    sheet.decide(essence=(description,de),proportions=("An inclined three-legged easel towers above the illustrator's cap.","Die geneigte Staffelei auf drei Beinen überragt die Kappe der zeichnenden Person."),simplified=("Segmented drawing arm, separate hand-held stylus and palette, drafting screen on the mast.","Gegliederter Zeichenarm, separater Stift und Palette, Zeichenfläche am Mast."),omitted=(omit,omitted))

s=artist.at(50)
field(s,[("pelvis","hull-deep",-.099,.153,-.151,.095,.044,.154),("torso","hull",-.185,.179,-.208,.083,.051,.172),("chest","hull",-.021,.314,-.195,.089,.057,.19),("neck","hull-deep",-.032,.121,-.068,.048,.022,.054),("head","hull",-.078,.131,-.139,.091,.047,.079),("arm","hull",-.027,.32,-.062,.062,.029,.054),("forearm","hull-lift",-.036,.223,-.051,.045,.02,.041),("hand","hull-deep",-.024,.107,-.037,.034,.016,.034),("thigh","hull",-.008,.424,-.105,.081,.039,.082),("shank","hull-deep",-.041,.398,-.075,.074,.032,.06),("foot","hull",-.044,.174,-.089,.04,.019,.049),("toe","hull-deep",-.012,.067,-.038,.019,.012,.042)])
s.plate("head","beret","hull-lift",[(.061,-.147),(.095,-.162),(.151,-.087),(.153,.03),(.108,.105),(.081,.095)],-.087,.087)
s.plate("head","ocular","cyan",[(-.019,-.132),(.068,-.142),(.091,-.113),(.05,-.082),(-.02,-.102)],-.082,.082)
s.plate("torso","apron-pocket","hull-lift",box(-.13,-.214,.015,-.154,.017),-.16,.16)
s.plate("chest","placket","cyan",box(.021,-.199,.204,-.184,.005),-.07,.07)
for side in "lr":
    s.bar("arm-"+side,"pauldron-"+side,"hull-lift",octa(0,0,.071,.06),.008,.089)
    s.bar("forearm-"+side,"inking-cuff-"+side,"magenta" if side=="r" else "hull-deep",octa(0,0,.054,.047),.177,.21)
    s.bar("shank-"+side,"ankle-"+side,"hull-lift",octa(0,0,.068,.058),.302,.355)
tripod(s,[("easel-leg-l",1.866,.024,.016),("easel-leg-r",1.865,.024,.016),("easel-leg-back",1.849,.026,.014)],(1.452,.022),(.829,.865,.015),(box(.004,-.249,.599,.249,.027),.024),(box(-.038,-.135,.357,.122,.052),.007),(.3,.008))
inscribe(s,box(.027,-.224,.575,.223,.026),-.034,-.025,"holo","artboard")
inscribe(s,[(.071,-.175),(.164,-.045),(.219,-.083),(.336,.093),(.537,.182),(.534,.166),(.345,.061),(.225,-.113),(.17,-.076),(.084,-.196)],-.038,-.034,"cyan","gesture")
inscribe(s,box(.423,-.138,.505,-.055,.019),-.041,-.035,"magenta","pigment")
s.slab("palette","tiles","cyan",box(.071,-.087,.188,-.037,.008),-.011,-.008)
s.plate("brush","nib","cyan",[(.236,-.011),(.267,-.013),(.303,0),(.265,.011)],-.009,.009)
for side in "lr":
    s.bar("easel-leg-"+side,"clamp-"+side,"hull-lift",octa(0,0,.033,.031),.395,.475)
s.bar("easel-tray","tray","hull-lift",octa(0,0,.023,.027),0,.578)
s.bar("easel-brace","brace","hull-deep",octa(0,0,.021,.022),0,.515)
copy(s,"An illustrator inks a cyan landscape on a floating display, with a colour sampler and luminous nib.","Eine zeichnende Person skizziert mit leuchtender Spitze eine cyanfarbene Landschaft auf einem schwebenden Bildschirm.","Bristles and textile grain.","Borsten und Gewebekörnung.")

s=artist.at(100)
field(s,[("pelvis","hull-deep",-.094,.155,-.139,.101,.042,.154),("torso","hull",-.179,.167,-.208,.079,.053,.17),("chest","hull",-.018,.315,-.198,.083,.062,.187),("neck","hull-deep",-.022,.12,-.061,.049,.025,.055),("head","hull",-.075,.147,-.147,.095,.057,.08),("arm","hull",-.026,.322,-.058,.061,.031,.053),("forearm","hull-lift",-.031,.223,-.05,.044,.024,.042),("hand","hull-deep",-.022,.11,-.037,.036,.023,.035),("thigh","hull",-.008,.425,-.103,.079,.047,.081),("shank","hull-deep",-.034,.394,-.073,.073,.035,.059),("foot","hull",-.046,.176,-.091,.039,.022,.049),("toe","hull-deep",-.009,.066,-.037,.02,.011,.043)])
s.plate("head","peak","hull-lift",[(.057,-.152),(.093,-.159),(.146,-.082),(.141,.071),(.084,.102)],-.085,.085)
s.plate("head","sensor","cyan",[(0,-.139),(.072,-.145),(.092,-.102),(.021,-.084)],-.084,.084)
tripod(s,[("easel-leg-l",1.86,.027,.02),("easel-leg-r",1.86,.027,.02),("easel-leg-back",1.851,.03,.021)],(1.45,.025),(.823,.87,.019),(box(0,-.25,.601,.25,.043),.028),(box(-.038,-.133,.355,.12,.059),.009),(.301,.012))
inscribe(s,box(.032,-.219,.569,.219,.035),-.038,-.029,"holo","screen")
inscribe(s,[(.078,-.151),(.211,-.016),(.27,-.054),(.451,.127),(.524,.144),(.509,.103),(.465,.09),(.276,-.092),(.209,-.054),(.092,-.18)],-.042,-.039,"cyan","stroke")
s.slab("palette","sample","magenta",box(.126,-.081,.241,.015,.022),-.016,-.009)
s.bar("easel-tray","sill","hull-lift",octa(0,0,.027,.028),.003,.577)
copy(s,"A capped illustrator with a light pen marks the framed landscape screen.","Eine zeichnende Person mit Kappe und Lichtstift markiert den gerahmten Landschaftsschirm.","Cuff lamps, cross-brace pins and pigment overlay.","Manschettenlichter, Querstrebenstifte und Pigmentauflage.")

s=artist.at(200)
field(s,[("pelvis","hull-deep",-.087,.149,-.139,.099,.048,.152),("torso","hull",-.182,.161,-.206,.079,.057,.173),("chest","hull",-.018,.309,-.197,.084,.067,.185),("neck","hull-deep",-.025,.115,-.06,.051,.024,.056),("head","hull",-.071,.145,-.154,.099,.062,.081),("arm","hull",-.025,.319,-.062,.06,.035,.055),("forearm","hull-deep",-.032,.226,-.053,.046,.026,.043),("hand","hull",-.023,.109,-.036,.035,.024,.036),("thigh","hull",-.009,.42,-.104,.081,.054,.081),("shank","hull-deep",-.039,.393,-.071,.074,.041,.06),("foot","hull",-.047,.22,-.088,.044,.033,.05)])
s.plate("head","visor","cyan",[(.004,-.149),(.084,-.142),(.093,-.1),(.029,-.081)],-.083,.083)
tripod(s,[("easel-leg-l",1.856,.03,.023),("easel-leg-r",1.856,.03,.023),("easel-leg-back",1.847,.031,.022)],(1.452,.03),(.82,.879,.025),(box(.002,-.248,.6,.248,.057),.033),(box(-.04,-.132,.36,.121,.064),.011),(.298,.016))
inscribe(s,[(.053,-.17),(.093,-.208),(.545,.14),(.545,.194),(.499,.199)],-.044,-.034,"cyan","diagonal")
copy(s,"The diagonal draft line and visor remain as two distinct light modules.","Diagonale Zeichenlinie und Visier bleiben als zwei getrennte Lichtmodule erhalten.","Colour sampler light, glass inset, tray and clothing cuffs.","Licht des Farbmischers, Glaseinsatz, Ablage und Bündchen.")

s=artist.at(500,False)
field(s,[("pelvis","hull-deep",-.092,.147,-.142,.092,.043,.152),("torso","hull",-.18,.166,-.208,.079,.063,.175),("chest","hull",-.021,.31,-.193,.084,.072,.184),("neck","hull-deep",-.025,.118,-.06,.051,.024,.054),("head","hull",-.078,.147,-.153,.095,.071,.082),("arm","hull",-.021,.316,-.062,.06,.036,.056),("forearm","hull-deep",-.033,.226,-.049,.045,.028,.044),("hand","hull",-.02,.105,-.037,.037,.025,.037),("thigh","hull",-.01,.422,-.103,.08,.062,.082),("shank","hull-deep",-.04,.394,-.073,.072,.048,.061),("foot","hull",-.047,.22,-.087,.045,.039,.05)])
tripod(s,[("easel-leg-l",1.85,.035,.027),("easel-leg-r",1.85,.035,.027),("easel-leg-back",1.845,.037,.028)],(1.447,.034),(.812,.882,.032),(box(.005,-.246,.6,.246,.086),.04),(box(-.036,-.13,.358,.122,.075),.017),(.298,.021))
inscribe(s,[(.035,-.146),(.105,-.202),(.567,.123),(.503,.196)],-.053,-.04,"cyan","light-stroke")
copy(s,"A broad luminous diagonal on the drafting plane identifies the easel at glyph scale.","Eine breite Lichtdiagonale auf der Zeichenfläche macht die Staffelei im Zeichenmaßstab kenntlich.","Separate cap panel, visor insert, colour keys, rail and brush tip.","Separate Kappenplatte, Visiereinsatz, Farbtasten, Schiene und Pinselspitze.")
artist.write(("A painter draws on a three-footed display easel with a separate stylus and palette.","Eine malende Person zeichnet mit separatem Stift und Palette an einer dreibeinigen Bildschirmstaffelei."))
