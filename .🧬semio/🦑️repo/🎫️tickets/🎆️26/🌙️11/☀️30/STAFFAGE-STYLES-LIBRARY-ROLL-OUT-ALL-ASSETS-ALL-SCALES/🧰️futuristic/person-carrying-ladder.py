"""🪜 Plate-armoured linesperson shouldering a long maintenance ladder with luminous tread markers."""
from bench_c import box,octa
from repo_figure import figure
f=figure("👤️humans/person-carrying-ladder")
f.mats={s:"hi-vis-polyester" for s in ["hull","hull-deep","hull-lift","cyan","glow","magenta","holo","visor"]}
f.bone_mat={b["id"]:("aluminium-rail" if b["id"]=="ladder" else "hdpe-shell" if b["id"]=="head" else "glove" if "hand" in b["id"] else "leather-shoe" if b["id"].startswith(("toe","foot")) else "cotton-clothing") for b in f.asset["rig"]["bones"]}

def panels(d, rows):
    for bone,sw,shape,w in rows:
        names=[bone+"-"+s for s in "lr"] if bone in ("upper-arm","forearm","thigh","shank","hand","foot","toe") else [bone]
        for id in names:
            d.plate(id,id,sw,shape,-w,w,role="body")

def beam(d,name,sw,outline,w):
    d.plate("ladder",name,sw,outline,-w,w,role="body")

def steps(d,places,hw,base,top,bevel,depth):
    for i,x in enumerate(places):
        beam(d,"step-"+str(i),"hull-lift" if d.scale<=100 else "hull",[(x-hw,base+bevel),(x-hw+bevel,base),(x+hw,base),(x+hw,top-bevel),(x+hw-bevel,top),(x-hw,top)],depth)

def boots(d,length,toe,half):
    for side in "lr":
        d.plate("foot-"+side,"ground-boot-"+side,"hull-deep",[(-.078,-.093),(length,-.093),(length,-.041),(.052,.031),(-.035,.051),(-.079,.012)],-half,half,role="body")
        d.plate("toe-"+side,"toecap-"+side,"hull",[(0,0),(toe,0),(toe,.025),(toe-.038,.067),(0,.074)],-half,half,role="body")
def notes(d,description,german,omit,omitted):
    d.decide(essence=(description,german),proportions=("The two long rails extend well beyond the carrier on either side of the loaded shoulder.","Beide langen Holme überragen die tragende Person weit vor und hinter der belasteten Schulter."),simplified=("Alternating solid rungs leave open passages between the chamfered rails.","Massive Sprossen lassen die Öffnungen zwischen den gefasten Holmen frei."),omitted=(omit,omitted))

d=f.at(50)
panels(d,[("pelvis","hull-deep",box(-.099,-.13,.128,.145,.041),.181),("torso","hull",[(-.009,-.119),(.055,-.176),(.348,-.172),(.477,-.098),(.501,-.018),(.436,.092),(.042,.108)],.185),("neck","hull-deep",box(-.068,-.065,.079,.055,.022),.059),("head","hull",box(-.115,-.135,.153,.116,.048),.092),("upper-arm","hull",box(-.046,-.06,.319,.058,.032),.063),("forearm","hull-lift",box(-.023,-.046,.274,.047,.021),.043),("hand","hull-deep",box(-.003,-.04,.123,.048,.024),.036),("thigh","hull",box(-.038,-.105,.419,.096,.043),.084),("shank","hull-deep",box(-.04,-.065,.418,.078,.035),.062)])
boots(d,.135,.089,.052)
d.plate("head","hardhat-ridge","hull-lift",[(.063,-.134),(.101,-.189),(.128,-.179),(.175,-.051),(.159,.102),(.11,.127),(.083,.088)],-.114,.114)
d.plate("head","eye-slit","cyan",[(-.019,-.135),(.068,-.14),(.083,-.106),(.003,-.081)],-.096,.096)
d.plate("torso","safety-chevron","magenta",[(.229,-.171),(.286,-.178),(.329,-.116),(.306,-.09),(.276,-.131),(.24,-.125)],-.19,.19)
for side in "lr":
    d.bar("upper-arm-"+side,"sleeve-collar-"+side,"hull-lift",octa(0,0,.07,.07),-.003,.083)
    d.bar("forearm-"+side,"work-cuff-"+side,"hull-deep",octa(0,0,.052,.045),.218,.268)
    d.bar("shank-"+side,"ankle-lock-"+side,"hull",octa(0,0,.077,.064),.312,.372)
beam(d,"threshold","hull-deep",[(-1.449,.005),(-1.425,-.003),(1.39,-.003),(1.438,.02),(1.419,.046),(-1.407,.044)],.033)
beam(d,"overhead","hull",[(-1.444,.376),(-1.399,.354),(1.403,.355),(1.443,.383),(1.415,.405),(-1.414,.405)],.032)
steps(d,[-1.193,-.944,-.682,-.412,-.138,.141,.415,.68,.949,1.21],.028,.041,.356,.013,.031)
for i,x in enumerate([-1.194,-.944,-.683,-.412,-.137,.14,.414,.681,.949,1.208]):
    beam(d,"index-"+str(i),"cyan",box(x-.022,.294,x+.022,.322,.007),.033)
for i,x in enumerate([-1.417,1.411]):
    beam(d,"buffer-"+str(i),"hull-deep",box(x-.034,-.004,x+.031,.058,.011),.038)
d.plate("torso","shoulder-pad","hull-lift",box(.317,-.137,.444,.059,.03),-.201,-.16)
notes(d,"A maintenance worker balances a ladder lit with ten cyan tread indices.","Eine Wartungskraft balanciert eine Leiter mit zehn cyanfarbenen Sprossenmarken.","Rail welds, tread knurling and jacket stitching.","Schweißnähte der Holme, Riffelung der Sprossen und Jackennähte.")

d=f.at(100)
panels(d,[("pelvis","hull-deep",box(-.097,-.133,.13,.145,.046),.18),("torso","hull",box(-.011,-.176,.497,.104,.074),.188),("neck","hull-deep",box(-.069,-.064,.079,.056,.025),.059),("head","hull",box(-.115,-.144,.164,.119,.059),.096),("upper-arm","hull",box(-.044,-.061,.316,.06,.035),.065),("forearm","hull-lift",box(-.024,-.047,.273,.046,.026),.043),("hand","hull-deep",box(-.004,-.041,.121,.046,.026),.037),("thigh","hull",box(-.039,-.104,.418,.095,.049),.084),("shank","hull-deep",box(-.042,-.067,.415,.077,.039),.063)])
boots(d,.134,.089,.052)
d.plate("head","peak","hull-lift",[(.066,-.139),(.108,-.188),(.169,-.046),(.151,.111),(.097,.125),(.075,.067)],-.111,.111)
d.plate("head","scan-visor","cyan",[(.008,-.146),(.077,-.145),(.087,-.104),(.004,-.077)],-.1,.1)
beam(d,"lower-rail","hull-deep",box(-1.447,-.004,1.44,.053,.024),.036)
beam(d,"upper-rail","hull",box(-1.441,.348,1.44,.405,.023),.036)
steps(d,[-1.177,-.851,-.517,-.178,.167,.502,.843,1.178],.034,.049,.356,.019,.034)
for i,x in enumerate([-.851,-.178,.502,1.178]):
    beam(d,"lit-step-"+str(i),"cyan",box(x-.033,.276,x+.033,.317,.011),.037)
d.plate("torso","shoulder-socket","hull-lift",box(.297,-.129,.444,.067,.041),-.202,-.158)
notes(d,"Segmented work helmet, padded shoulder and an eight-step light ladder.","Gegliederter Arbeitshelm, gepolsterte Schulter und Lichtleiter mit acht Sprossen.","Lower rail buffers, alternating markers and ankle locks.","Untere Holmpuffer, einzelne Marken und Knöchelverschlüsse.")

d=f.at(200)
panels(d,[("pelvis","hull-deep",box(-.094,-.134,.129,.144,.051),.18),("torso","hull",box(-.009,-.177,.496,.102,.083),.189),("neck","hull-deep",box(-.067,-.063,.079,.054,.03),.06),("head","hull",[(-.111,-.051),(-.058,-.126),(.065,-.145),(.102,-.183),(.171,-.052),(.146,.101),(.085,.12),(-.066,.099)],.108),("upper-arm","hull",box(-.044,-.062,.319,.059,.039),.064),("forearm","hull-deep",box(-.024,-.047,.274,.048,.027),.045),("hand","hull",box(-.003,-.04,.121,.047,.03),.037),("thigh","hull",box(-.036,-.104,.417,.093,.055),.084),("shank","hull-deep",box(-.041,-.068,.417,.076,.044),.064)])
boots(d,.136,.089,.052)
beam(d,"low-beam","hull-deep",box(-1.448,-.004,1.44,.066,.029),.038)
beam(d,"high-beam","hull",box(-1.441,.337,1.44,.407,.031),.038)
steps(d,[-1.164,-.707,-.246,.239,.707,1.163],.045,.063,.34,.026,.037)
beam(d,"locator","cyan",box(-.276,.091,-.216,.314,.021),.04)
notes(d,"Six widely separated ladder steps frame the worker's shoulder socket.","Sechs weit auseinanderliegende Leitersprossen rahmen das Schulterpolster.","Back-of-helmet seams, visor slit and secondary rung lights.","Helmnähte am Hinterkopf, Visierschlitz und zusätzliche Sprossenlichter.")

d=f.at(500,False)
panels(d,[("pelvis","hull-deep",box(-.096,-.131,.128,.144,.053),.18),("torso","hull",box(-.012,-.176,.495,.103,.089),.19),("neck","hull-deep",box(-.067,-.062,.079,.053,.032),.061),("head","hull",[(-.117,-.038),(-.051,-.133),(.104,-.185),(.17,-.053),(.137,.099),(.058,.118),(-.068,.094)],.108),("upper-arm","hull",box(-.043,-.063,.318,.059,.04),.064),("forearm","hull-deep",box(-.025,-.047,.273,.047,.03),.045),("hand","hull",box(-.005,-.041,.122,.046,.033),.037),("thigh","hull",box(-.037,-.102,.418,.094,.061),.085),("shank","hull-deep",box(-.04,-.067,.416,.075,.047),.063)])
boots(d,.136,.089,.052)
beam(d,"bottom-chord","hull-deep",box(-1.448,-.001,1.439,.083,.039),.039)
beam(d,"top-chord","hull",box(-1.443,.32,1.44,.404,.04),.039)
steps(d,[-1.14,-.558,.569,1.141],.056,.079,.324,.032,.039)
beam(d,"lit-rung","cyan",box(-.057,.064,.057,.337,.044),.041)
notes(d,"The shoulder line is crossed by a long five-step ladder; the middle rung glows.","Eine lange Leiter mit fünf Sprossen kreuzt die Schulterlinie. Die mittlere Sprosse leuchtet.","All garment panels, auxiliary lights and small steps.","Alle Kleidungsauflagen, Zusatzlichter und kleinen Sprossen.")
f.write(("Shoulder-carried maintenance ladder with a heavy capped rail and luminous indexing, balanced by a gloved carrier.","Wartungsleiter mit schweren Holmenden und leuchtender Markierung, auf der Schulter einer behandschuhten Person ausbalanciert."))
