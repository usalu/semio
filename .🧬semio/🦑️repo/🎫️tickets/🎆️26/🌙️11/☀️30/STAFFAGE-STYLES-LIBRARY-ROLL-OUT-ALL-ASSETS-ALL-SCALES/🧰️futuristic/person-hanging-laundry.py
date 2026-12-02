"""👕 A gloved attendant clips a faceted garment onto a luminous drying cable."""
from repo_figure import figure
from bench_c import box,octa
f=figure("👤️humans/person-hanging-laundry")
f.mats={s:"softshell" for s in ["hull","hull-deep","hull-lift","cyan","glow","holo","visor","magenta"]}
f.bone_mat={b["id"]:("wet-cotton" if b["id"]=="shirt" else "pp-line" if b["id"]=="clothesline" else "pp-basket" if b["id"]=="basket" else "leather-shoe" if b["id"].startswith(("toe","foot")) else "cap-fabric" if b["id"]=="head" else "softshell") for b in f.asset["rig"]["bones"]}
def suit(d,coat,waist,head,collar,limbs,foot,toe):
    for bone,sw,shape,w in [("torso","hull",coat,.186),("pelvis","hull-deep",waist,.162),("head","hull",head,.088),("neck","hull-deep",collar,.056)]:
        d.plate(bone,bone,sw,shape,-w,w,role="body")
    for s in "lr":
        for name,(u,r1,v,r2,z,color) in zip(["upper-arm","forearm","thigh","shank"],limbs):
            bone=name+"-"+s
            profile=[(u,-r1*.62),(u+.032,-r1),(v-.025,-r2),(v,-r2*.57),(v,r2*.55),(v-.035,r2),(u+.027,r1),(u,r1*.65)]
            d.plate(bone,bone,color,profile,-r1*z,r1*z,role="body")
        bone="hand-"+s
        d.plate(bone,bone,"hull-deep",box(-.024,-.04,.15 if s=="r" else .111,.048,.025),-.039,.039,role="body")
        bone="foot-"+s
        d.plate(bone,bone,"hull-deep",foot,-.05,.05,role="body")
        if toe:
            bone="toe-"+s
            d.plate(bone,bone,"hull",toe,-.05,.05,role="body")
def hanging(d,silhouette,depth,tub,lip,heap,line):
    d.bar("shirt","drying-garment","hull",silhouette,-depth,depth)
    d.bar("basket","hamper","hull-deep",tub,0,lip)
    d.bar("basket","folded-laundry","hull-lift" if d.scale<200 else "hull",heap,lip-.012,.306)
    d.bar("clothesline","drying-line","hull-deep",octa(0,0,line,line),0,1.2)
def notes(d,en,de,omit,omitted):
    d.decide(essence=(en,de),proportions=("The drying cable spans the full width of the scene; a suspended shirt and a low hamper frame the raised hands.","Die Leine überspannt die Szene. Aufgehängtes Hemd und niedriger Korb rahmen die erhobenen Hände."),simplified=("Garment, cable and hamper carry their own bone assignments. Sleeves and cuffs follow the reaching arms.","Kleidungsstück, Leine und Korb haben eigene Knochenzuordnungen. Ärmel und Bündchen folgen den greifenden Armen."),omitted=(omit,omitted))

d=f.at(50)
suit(d,[(-.181,-.078),(-.116,-.127),(.357,-.132),(.465,-.064),(.47,.067),(.391,.128),(-.109,.133),(-.184,.079)],box(-.123,-.098,.023,.122,.035),[(-.057,-.039),(-.007,-.091),(.099,-.105),(.154,-.092),(.181,-.033),(.15,.077),(.082,.091),(-.019,.077)],box(-.034,-.051,.086,.063,.021),[(-.012,.061,.351,.048,1.04,"hull"),(-.029,.056,.223,.043,.94,"hull-lift"),(-.015,.104,.435,.076,.88,"hull"),(-.029,.075,.414,.055,.86,"hull-deep")],[(-.071,-.083),(.143,-.083),(.153,-.046),(.056,.013),(-.043,.017),(-.073,-.015)],box(-.011,0,.097,.06,.014))
hanging(d,[(-.013,-.009),(-.037,-.086),(-.188,-.161),(-.246,-.091),(-.22,-.031),(-.661,-.03),(-.699,.015),(-.699,.423),(-.655,.467),(-.223,.471),(-.247,.523),(-.194,.596),(-.039,.544),(-.006,.472),(-.006,.321),(-.06,.273),(-.062,.172),(-.012,.133)],.007,octa(0,0,.182,.272),.23,octa(0,0,.15,.247),.011)
d.bar("basket","lip","hull-lift",octa(0,0,.189,.279),.228,.259)
d.bar("shirt","breast-light","cyan",[(-.119,.056),(-.158,.085),(-.232,.218),(-.158,.357),(-.115,.38),(-.197,.218)],-.01,.01,role="body")
d.bar("shirt","rib","hull-lift",box(-.628,.024,-.34,.056,.012),-.011,.011)
for i,w in enumerate([.019,.417]):
 d.bar("shirt","snap-"+str(i),"magenta",box(-.043,w-.015,.028,w+.015,.008),-.011,.018,mat="beech-peg",role="body")
d.plate("head","cap-fin","hull-lift",[(.056,-.097),(.082,-.193),(.111,-.19),(.169,-.063),(.151,.073),(.1,.088)],-.091,.091)
d.plate("head","visor","cyan",[(.002,-.092),(.083,-.103),(.094,-.067),(.026,-.049)],-.092,.092)
for s in "lr":
 d.bar("forearm-"+s,"cuff-"+s,"hull",octa(0,0,.061,.05),.141,.196)
 d.bar("shank-"+s,"ankle-band-"+s,"hull-lift",octa(0,0,.066,.059),.313,.369)
notes(d,"An attendant in a finned cap fastens a panelled uniform with two magenta clips above a faceted hamper.","Eine Person mit Finnenkappe befestigt über einem facettierten Korb eine gegliederte Uniform mit zwei magentafarbenen Klammern.","Wet creases, thread grain and woven basket texture.","Nasse Knitterfalten, Fadenstruktur und Korbgeflecht.")

d=f.at(100)
suit(d,box(-.182,-.132,.465,.132,.075),box(-.124,-.097,.026,.121,.043),[(-.058,-.04),(.003,-.098),(.081,-.187),(.109,-.187),(.183,-.032),(.147,.079),(.081,.091),(-.024,.08)],box(-.033,-.051,.087,.063,.025),[(-.01,.061,.352,.048,1.04,"hull"),(-.031,.055,.225,.043,.96,"hull-lift"),(-.015,.103,.434,.075,.9,"hull"),(-.03,.076,.414,.053,.86,"hull-deep")],[(-.073,-.083),(.144,-.083),(.152,-.046),(.048,.014),(-.046,.016),(-.074,-.021)],box(-.011,0,.096,.06,.016))
hanging(d,[(-.005,-.014),(-.037,-.092),(-.194,-.157),(-.247,-.087),(-.221,-.026),(-.655,-.031),(-.698,.018),(-.698,.42),(-.649,.47),(-.224,.47),(-.248,.52),(-.192,.598),(-.038,.539),(-.006,.464),(-.006,.312),(-.064,.261),(-.064,.181),(-.009,.127)],.011,octa(0,0,.186,.274),.233,octa(0,0,.156,.246),.013)
d.bar("shirt","illuminated-yoke","cyan",[(-.106,.037),(-.162,.078),(-.244,.219),(-.158,.365),(-.101,.399),(-.194,.218)],-.015,.015,role="body")
for i,w in enumerate([.019,.418]):
 d.bar("shirt","clip-"+str(i),"magenta",box(-.046,w-.019,.031,w+.019,.011),-.016,.02,mat="beech-peg",role="body")
d.plate("head","visor","cyan",[(.001,-.095),(.086,-.108),(.098,-.065),(.029,-.049)],-.09,.09)
notes(d,"The clipped work shirt carries a bright yoke between two broad sleeve ends.","Das angeklammerte Arbeitshemd trägt eine helle Passe zwischen zwei breiten Ärmelenden.","Cuff lamps, garment ribs and hamper band.","Manschettenlichter, Kleidungslamellen und Korbband.")

d=f.at(200)
suit(d,box(-.181,-.133,.466,.131,.086),box(-.121,-.098,.027,.12,.048),[(-.056,-.038),(.018,-.111),(.091,-.19),(.14,-.113),(.183,-.025),(.138,.08),(.055,.094),(-.036,.058)],box(-.033,-.051,.087,.063,.029),[(-.011,.062,.354,.047,1.04,"hull"),(-.03,.055,.225,.045,.96,"hull-deep"),(-.014,.102,.434,.076,.9,"hull"),(-.028,.076,.415,.054,.89,"hull-deep")],[(-.073,-.083),(.145,-.083),(.15,-.043),(.043,.013),(-.045,.016),(-.074,-.021)],box(-.012,0,.096,.061,.019))
hanging(d,[(-.012,-.018),(-.039,-.093),(-.193,-.16),(-.248,-.087),(-.226,-.025),(-.643,-.035),(-.7,.023),(-.7,.42),(-.647,.472),(-.221,.471),(-.245,.534),(-.192,.597),(-.041,.54),(-.009,.455),(-.009,.318),(-.066,.25),(-.066,.176),(-.013,.126)],.016,octa(0,0,.186,.276),.23,octa(0,0,.153,.245),.016)
d.bar("shirt","signal-yoke","cyan",[(-.093,.035),(-.168,.078),(-.254,.223),(-.16,.376),(-.093,.411),(-.184,.221)],-.019,.019,role="body")
notes(d,"A single angular stripe runs across the shirt below its two sleeve points.","Ein einzelner kantiger Streifen verläuft zwischen den beiden Ärmelspitzen über das Hemd.","Individual clips, cap band and moulded hamper ribs.","Einzelne Klammern, Kappenband und geformte Korbrippen.")

d=f.at(500,False)
suit(d,box(-.181,-.132,.463,.131,.091),box(-.122,-.099,.025,.121,.049),[(-.059,-.035),(.021,-.11),(.094,-.192),(.181,-.027),(.13,.082),(.05,.092),(-.041,.052)],box(-.034,-.05,.086,.062,.03),[(-.012,.061,.353,.048,1.04,"hull"),(-.031,.056,.225,.044,.98,"hull-deep"),(-.014,.102,.434,.077,.91,"hull"),(-.029,.075,.415,.055,.9,"hull-deep")],[(-.074,-.083),(.229,-.083),(.239,-.045),(.158,.008),(.032,.016),(-.045,.017),(-.074,-.023)],None)
hanging(d,[(-.005,-.03),(-.055,-.112),(-.19,-.16),(-.248,-.075),(-.216,-.02),(-.64,-.036),(-.701,.034),(-.701,.405),(-.638,.477),(-.213,.469),(-.247,.534),(-.19,.601),(-.053,.545),(-.005,.452),(-.009,.314),(-.073,.235),(-.069,.18),(-.013,.121)],.024,octa(0,0,.186,.277),.229,octa(0,0,.153,.245),.021)
d.bar("shirt","glyph-light","cyan",[(-.087,.012),(-.178,.067),(-.27,.222),(-.175,.381),(-.083,.43),(-.169,.218)],-.027,.027,role="body")
notes(d,"The broad cyan V marks the hanging silhouette above a low basket.","Das breite cyanfarbene V markiert die Hängesilhouette über dem niedrigen Korb.","Fine clip geometry, separate toes, seam and visor lighting.","Feine Klammergeometrie, separate Zehen, Naht- und Visierlichter.")
f.write(("A coat-clad attendant clips a segmented work shirt above a low octagonal hamper.","Eine Person im Mantel klammert ein gegliedertes Arbeitshemd über einem niedrigen achteckigen Korb fest."))
