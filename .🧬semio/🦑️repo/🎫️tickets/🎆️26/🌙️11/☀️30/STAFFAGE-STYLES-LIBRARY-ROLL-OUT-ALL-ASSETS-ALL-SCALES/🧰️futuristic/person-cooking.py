"""🍳 A cook works a recessed induction bench with a faceted saucepan and stirring wand."""
from repo_figure import figure
from bench_c import box,octa
f=figure("👤️humans/person-cooking")
f.mats={s:"fleece-sweatshirt" for s in ["hull","hull-deep","hull-lift","cyan","glow","magenta","holo","visor"]}
f.bone_mat={b["id"]:("denim" if b["id"].startswith(("pelvis","thigh","shank")) else "canvas-sneaker" if b["id"].startswith(("foot","toe")) else "laminate-chipboard" if b["id"]=="counter" else "stainless-steel-pot" if b["id"]=="pot" else "beech-wood" if b["id"]=="spoon" else "fleece-sweatshirt") for b in f.asset["rig"]["bones"]}
def suit(d,coat,waist,helm,collar,limbs,soles,hand):
    for name,color,outline,w in [("torso","hull",coat,.182),("pelvis","hull-deep",waist,.155),("head","hull",helm,.074),("neck","hull-deep",collar,.05)]:
        d.plate(name,name,color,outline,-w,w,role="body")
    for s in "lr":
        for bone,(u,r,v,q,flat,shade) in zip(("arm","forearm","thigh","shank"),limbs):
            n=bone+"-"+s
            d.tube(n,n,shade,[(u,r),(v,q)],ls=flat,role="body")
        for n,outline,w,shade in [("foot-"+s,soles[0],.045,"hull"),("toe-"+s,soles[1],.044,"hull-deep"),("hand-"+s,hand,.041,"hull-deep")]:
            d.plate(n,n,shade,outline,-w,w,role="body")
def bench(d,side,top,pot,wallw,wand):
    d.plate("counter","plinth","hull-deep",side,-.289,.289,role="body")
    d.plate("counter","induction-top","hull",top,-.299,.299,mat="glass-ceramic",role="body")
    d.plate("pot","saucepan","hull-lift" if d.scale<=100 else "hull",pot,-wallw,wallw,role="body")
    if d.scale!=500:
        d.plate("spoon","wand","hull",wand,-.012,.012,role="body")
def text(d,en,de,omit,omitted):
    d.decide(essence=(en,de),proportions=("A waist-high bench anchors the narrow saucepan. The spoon stays in the raised hand.","Die hüfthohe Kochstation trägt den schmalen Topf. Der Löffel folgt der angehobenen Hand."),simplified=("Faceted clothes clear the wrists and the pelvis bends independently of the console.","Gefaste Kleidung lässt die Handgelenke frei und das Becken beugt sich unabhängig vom Pult."),omitted=(omit,omitted))
d=f.at(50)
suit(d,[(-.168,-.091),(-.109,-.155),(.349,-.161),(.447,-.088),(.454,.047),(.393,.122),(-.087,.13),(-.169,.087)],box(-.12,-.084,.071,.121,.03),box(-.06,-.096,.154,.09,.044),box(-.017,-.062,.105,.044,.018),[(-.009,.052,.333,.04,.97,"hull"),(-.055,.052,.251,.04,.89,"hull-lift"),(-.051,.095,.43,.075,.9,"hull"),(-.013,.064,.39,.049,.85,"hull-deep")],([(-.063,-.086),(.12,-.086),(.129,-.042),(.053,.01),(-.051,.013)],box(-.006,0,.079,.065,.016)),box(-.012,-.038,.155,.037,.021))
bench(d,[(.017,.005),(.568,.005),(.585,.036),(.585,.816),(.559,.842),(.031,.842),(.016,.825)],box(0,.82,.6,.906,.019),[(-.109,.117),(-.083,.024),(-.064,.006),(.058,.006),(.085,.028),(.111,.117),(.093,.134),(-.094,.134)],.093,[(-.081,-.009),(.142,-.008),(.189,-.019),(.215,-.004),(.203,.012),(.144,.009),(-.065,.014)])
d.plate("counter","door-inset","hull",box(.075,.104,.527,.714,.043),-.295,.295)
d.plate("counter","heat-readout","cyan",box(.127,.766,.403,.797,.01),-.296,.296)
d.slab("counter","hob-zone","visor",box(.121,-.178,.463,.182,.049),.906,.911,mat="glass-ceramic",role="body")
d.slab("pot","broth","holo",box(-.089,-.079,.089,.079,.027),.132,.135,mat="water",role="body")
d.plate("pot","handle-l","hull-deep",box(-.156,.077,-.078,.102,.008),-.026,.026)
d.plate("pot","handle-r","hull-deep",box(.078,.077,.156,.102,.008),-.026,.026)
d.plate("spoon","wand-tip","cyan",box(.162,-.015,.204,.014,.009),-.014,.014)
d.plate("torso","apron","hull-lift",[(.336,-.164),(.39,-.147),(.275,-.081),(-.126,-.08),(-.151,-.111),(-.125,-.158)],-.145,.145)
d.plate("head","cook-visor","cyan",box(.006,-.099,.089,-.056,.012),-.078,.078)
for s in "lr":
    d.bar("forearm-"+s,"heat-cuff-"+s,"hull-deep",octa(0,0,.051,.041),.13,.205)
    d.bar("forearm-"+s,"cuff-indicator-"+s,"magenta",octa(0,0,.053,.043),.19,.204)
text(d,"The cook stirs a shallow sensor pot on a glowing induction console.","Die kochende Person rührt im flachen Sensortopf auf einem leuchtenden Induktionspult.","Fabric grain, cupboard hinges and hob engraving.","Gewebekörnung, Scharniere und Gravur des Kochfelds.")
d=f.at(100)
suit(d,box(-.163,-.156,.452,.128,.077),box(-.121,-.084,.074,.12,.038),box(-.062,-.095,.157,.09,.052),box(-.018,-.062,.103,.045,.02),[(-.01,.052,.338,.041,.96,"hull"),(-.052,.051,.249,.041,.91,"hull-lift"),(-.049,.095,.433,.076,.89,"hull"),(-.014,.065,.391,.049,.85,"hull-deep")],(box(-.063,-.087,.126,.013,.021),box(-.005,0,.08,.066,.017)),box(-.01,-.037,.155,.039,.025))
bench(d,box(.015,.001,.585,.845,.035),box(0,.821,.6,.908,.025),[(-.113,.119),(-.082,.025),(-.06,.004),(.06,.004),(.086,.029),(.112,.119),(.09,.137),(-.092,.137)],.094,[(-.08,-.013),(.148,-.01),(.189,-.02),(.215,-.003),(.199,.016),(-.068,.014)])
d.plate("counter","status-strip","cyan",box(.126,.758,.467,.798,.015),-.295,.295)
d.slab("pot","broth","visor",box(-.086,-.078,.086,.078,.031),.136,.14,mat="water",role="body")
d.plate("head","sensor","cyan",box(.003,-.097,.094,-.046,.016),-.08,.08)
d.plate("pot","handle","hull-deep",box(-.155,.072,-.075,.106,.009),-.029,.029)
text(d,"A single illuminated gauge and an inset liquid surface distinguish the induction workstation.","Eine leuchtende Anzeige und eine eingelassene Flüssigkeitsfläche kennzeichnen die Induktionsstation.","Door relief, cuff sensors and spoon-tip light.","Türrelief, Manschettensensoren und Löffellicht.")
d=f.at(200)
suit(d,box(-.162,-.155,.452,.128,.085),box(-.121,-.082,.072,.12,.043),box(-.059,-.097,.155,.09,.058),box(-.018,-.062,.103,.045,.024),[(-.009,.052,.338,.043,.96,"hull"),(-.052,.051,.248,.041,.94,"hull-deep"),(-.048,.096,.432,.076,.9,"hull"),(-.014,.066,.39,.05,.87,"hull-deep")],(box(-.064,-.087,.125,.013,.025),box(-.007,0,.08,.064,.021)),box(-.011,-.038,.155,.037,.031))
bench(d,box(.012,.002,.587,.846,.053),box(0,.818,.601,.906,.036),[(-.114,.124),(-.08,.014),(-.056,.003),(.067,.003),(.113,.121),(.087,.139),(-.087,.139)],.095,[(-.082,-.016),(.145,-.013),(.187,-.023),(.216,-.002),(.191,.02),(-.065,.017)])
d.plate("counter","induction-line","cyan",box(.116,.753,.473,.809,.022),-.295,.295)
text(d,"The bright gauge sits under a raised hob and a faceted pan.","Die helle Anzeige sitzt unter dem erhöhten Kochfeld und dem facettierten Topf.","Visor slit, lid inset and handles.","Visierschlitz, Deckeleinsatz und Griffe.")
d=f.at(500,False)
suit(d,box(-.164,-.154,.451,.129,.091),box(-.12,-.082,.071,.119,.047),box(-.061,-.096,.156,.09,.063),box(-.018,-.061,.103,.045,.026),[(-.01,.054,.337,.043,.96,"hull"),(-.05,.052,.25,.043,.96,"hull-deep"),(-.049,.095,.431,.078,.92,"hull"),(-.015,.065,.39,.05,.9,"hull-deep")],(box(-.064,-.087,.126,.012,.03),box(-.006,0,.079,.063,.023)),box(-.01,-.037,.156,.037,.032))
bench(d,box(.009,.001,.59,.848,.071),box(0,.813,.6,.907,.041),[(-.114,.125),(-.077,.006),(.066,.006),(.114,.122),(.084,.145),(-.084,.145)],.096,[(-.083,-.018),(.148,-.016),(.185,-.025),(.217,.001),(.185,.023),(-.065,.019)])
d.plate("counter","status-light","cyan",box(.12,.718,.479,.804,.035),-.297,.297,role="body")
text(d,"A broad cyan indicator, squat pan and lifted stirring hand form the workstation glyph.","Breite Cyananzeige, gedrungener Topf und angehobene Rührhand bilden das Arbeitsplatzzeichen.","Minor fittings and garment seams.","Kleine Beschläge und Kleidungsfugen.")
f.write(("A cook in plated workwear stirs a pot on a chamfered induction console.","Eine Person in gegliederter Arbeitskleidung rührt einen Topf auf einem gefasten Induktionspult."))
