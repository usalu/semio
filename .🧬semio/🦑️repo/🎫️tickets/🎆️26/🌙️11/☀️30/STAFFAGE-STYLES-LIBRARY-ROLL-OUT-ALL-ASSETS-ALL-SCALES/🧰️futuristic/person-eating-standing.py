"""🥪 A standing diner lifts a filled ration wedge while carrying a faceted water bottle."""
from repo_figure import figure
from bench_c import box,octa
f=figure("👤️humans/person-eating-standing")
f.mats={s:"cotton-sweatshirt" for s in ["hull","hull-deep","hull-lift","cyan","glow","holo","visor","magenta"]}
f.bone_mat={b["id"]:("bread-roll" if b["id"]=="sandwich" else "pet-bottle" if b["id"]=="bottle" else "hair" if b["id"] in ("head","ponytail") else "leather-sneaker" if b["id"].startswith(("toe","foot")) else "cotton-twill" if b["id"].startswith(("thigh","shank","pelvis")) else "cotton-sweatshirt") for b in f.asset["rig"]["bones"]}
def plates(d,common,paired,shoe,toe):
    for name,color,outline,w in common:
        d.plate(name,name,color,outline,-w,w,role="body")
    for s in "lr":
        for name,color,outline,w in paired:
            bone=name+"-"+s
            d.plate(bone,bone,color,outline,-w,w,role="body")
        bone="foot-"+s
        d.plate(bone,bone,"hull-deep",f.sag(bone,shoe),-.049,.049,role="body")
        bone="toe-"+s
        d.plate(bone,bone,"hull",toe,-.048,.048,role="body")
def snack(d,lower,cap,filling,tiers):
    d.plate("sandwich","bread","hull-lift" if d.scale<200 else "hull",lower,-.039,.039,role="body")
    if cap:
        d.plate("sandwich","upper-crust","hull",cap,-.04,.04,role="body")
    d.plate("sandwich","filling","cyan",filling,-.042,.042,mat="sandwich-filling",role="body")
    for name,color,rings in tiers:
        d.tube("bottle","bottle-"+name,color,rings,role="body")
def notes(d,en,de,omit,omitted):
    d.decide(essence=(en,de),proportions=("The ration wedge extends past the fingertips; the narrow-necked bottle hangs in the other hand.","Die keilförmige Mahlzeit ragt über die Fingerspitzen, die Flasche mit schmalem Hals hängt in der anderen Hand."),simplified=("The bottle, sandwich and each hand follow separate bones through the bite and chew clip.","Flasche, belegtes Brot und beide Hände folgen beim Abbeißen und Kauen jeweils eigenen Knochen."),omitted=(omit,omitted))

d=f.at(50)
plates(d,[("torso","hull",[(-.131,-.096),(-.082,-.15),(.371,-.15),(.487,-.087),(.495,.058),(.426,.125),(-.087,.135),(-.133,.08)],.183),("pelvis","hull-deep",box(-.101,-.101,.107,.119,.037),.164),("neck","hull-deep",box(-.058,-.084,.123,.043,.023),.06),("head","hull",box(-.072,-.106,.163,.104,.051),.084),("ponytail","hull-lift",[(0,-.02),(.11,-.055),(.129,-.023),(.083,.012),(.011,.026)],.031)],
[("arm","hull",box(-.036,-.065,.345,.056,.031),.055),("forearm","hull-lift",box(-.023,-.046,.256,.052,.025),.044),("hand","hull-deep",box(-.011,-.042,.169,.054,.023),.027),("thigh","hull",box(-.062,-.103,.464,.087,.042),.085),("shank","hull-deep",box(-.033,-.071,.404,.068,.035),.056)],
[(-.075,0),(.153,0),(.166,.031),(.084,.082),(-.035,.093),(-.076,.059)],box(-.006,0,.057,.049,.008))
snack(d,[(-.072,-.022),(-.046,-.036),(.098,-.034),(.133,-.015),(.121,-.003),(-.063,-.002)],[(-.067,.006),(.123,.002),(.128,.018),(.097,.036),(-.043,.038),(-.072,.022)],[(-.071,-.011),(.104,-.015),(.139,-.004),(.119,.01),(-.07,.009)],[("flask","hull",[(-.087,.025),(-.071,.038),(.04,.038),(.068,.023)]),("neck","hull-deep",[(.068,.022),(.096,.02)]),("closure","magenta",[(.094,.023),(.114,.023)])])
d.plate("head","mouth-shield","cyan",[(.002,-.107),(.091,-.107),(.102,-.072),(.041,-.052),(-.004,-.074)],-.087,.087)
d.plate("torso","breastplate","hull-lift",[(.132,-.148),(.341,-.152),(.408,-.098),(.347,-.063),(.143,-.081)],-.163,.163)
for s in "lr":
 d.bar("forearm-"+s,"cuff-"+s,"hull-deep",octa(0,0,.052,.046),.18,.237)
 d.bar("shank-"+s,"boot-collar-"+s,"hull",octa(0,0,.07,.058),.292,.362)
d.bar("bottle","label","cyan",octa(0,0,.04,.04),-.042,-.01)
notes(d,"An angular bright filling marks the diner's lifted sandwich, alongside a ribbed closure on the bottle.","Eine kantige helle Füllung markiert das angehobene Brot. Ein gegliederter Verschluss sitzt auf der Flasche.","Bread pores and fabric folds.","Brotporen und Stofffalten.")

d=f.at(100)
plates(d,[("torso","hull",box(-.131,-.15,.494,.132,.075),.185),("pelvis","hull-deep",box(-.102,-.101,.109,.12,.044),.163),("neck","hull-deep",box(-.058,-.084,.123,.042,.027),.061),("head","hull",box(-.073,-.106,.166,.105,.058),.085),("ponytail","hull-deep",[(0,-.022),(.104,-.056),(.129,-.022),(.075,.015),(.008,.025)],.032)],
[("arm","hull",box(-.036,-.066,.345,.057,.037),.056),("forearm","hull-lift",box(-.023,-.047,.256,.051,.028),.044),("hand","hull-deep",box(-.012,-.041,.168,.055,.028),.027),("thigh","hull",box(-.062,-.102,.464,.087,.051),.084),("shank","hull-deep",box(-.034,-.071,.405,.067,.039),.055)],
[(-.074,0),(.151,0),(.166,.031),(.077,.084),(-.04,.093),(-.076,.058)],box(-.006,0,.057,.05,.012))
snack(d,[(-.073,-.023),(-.045,-.036),(.103,-.033),(.134,-.012),(.117,.001),(-.059,.001)],[(-.067,.006),(.123,.005),(.128,.019),(.086,.037),(-.041,.037),(-.071,.021)],[(-.07,-.013),(.11,-.017),(.137,-.002),(.114,.013),(-.068,.012)],[("bottle","hull",[(-.088,.03),(-.066,.038),(.039,.038),(.073,.021)]),("cap","magenta",[(.073,.022),(.115,.023)])])
d.plate("head","visor-band","cyan",[(.003,-.108),(.098,-.104),(.103,-.066),(.021,-.051)],-.089,.089)
notes(d,"The faceted flask and illuminated sandwich read as separate handheld objects.","Die facettierte Flasche und das leuchtende Brot bleiben als getrennte Gegenstände in den Händen erkennbar.","Cuffs, bottle sleeve and seam lights.","Manschetten, Flaschenmanschette und Fugenlichter.")

d=f.at(200)
plates(d,[("torso","hull",box(-.131,-.151,.493,.13,.084),.185),("pelvis","hull-deep",box(-.102,-.1,.108,.12,.049),.163),("neck","hull-deep",box(-.059,-.085,.123,.043,.032),.061),("head","hull",box(-.072,-.105,.168,.104,.065),.085),("ponytail","hull-deep",[(0,-.022),(.116,-.053),(.129,-.012),(.013,.029)],.033)],
[("arm","hull",box(-.037,-.065,.346,.057,.04),.056),("forearm","hull-deep",box(-.022,-.047,.256,.052,.029),.045),("hand","hull",box(-.012,-.041,.17,.055,.032),.028),("thigh","hull",box(-.061,-.102,.465,.087,.057),.085),("shank","hull-deep",box(-.033,-.07,.405,.067,.042),.056)],
[(-.075,0),(.156,0),(.168,.026),(.084,.081),(-.038,.092),(-.074,.058)],box(-.007,0,.057,.05,.015))
snack(d,[(-.074,-.021),(-.045,-.037),(.102,-.033),(.135,-.004),(.106,.034),(-.045,.037),(-.073,.019)],None,[(-.07,-.015),(.101,-.02),(.136,-.003),(.107,.015),(-.066,.015)],[("flask","hull-deep",[(-.089,.03),(-.063,.039),(.04,.039),(.08,.023),(.115,.023)])])
notes(d,"A single bright layer in the ration wedge marks the eating gesture.","Eine einzige helle Lage im keilförmigen Brot kennzeichnet die Essgeste.","Cap light, collar inserts and separate crusts.","Verschlusslicht, Krageneinsätze und separate Krusten.")

d=f.at(500,False)
plates(d,[("torso","hull",box(-.131,-.149,.493,.13,.092),.186),("pelvis","hull-deep",box(-.102,-.099,.108,.12,.055),.164),("neck","hull-deep",box(-.059,-.085,.122,.043,.035),.061),("head","hull",box(-.072,-.106,.169,.103,.071),.085)],
[("arm","hull",box(-.035,-.065,.347,.056,.043),.057),("forearm","hull-deep",box(-.024,-.047,.256,.052,.031),.045),("hand","hull",box(-.012,-.042,.171,.055,.033),.028),("thigh","hull",box(-.061,-.103,.464,.086,.061),.085),("shank","hull-deep",box(-.034,-.07,.405,.067,.046),.056)],
[(-.075,0),(.155,0),(.166,.03),(.083,.082),(-.039,.092),(-.074,.057)],box(-.006,0,.057,.05,.016))
snack(d,[(-.073,-.02),(-.043,-.038),(.104,-.034),(.135,-.002),(.099,.035),(-.039,.039),(-.072,.02)],None,[(-.07,-.023),(.09,-.027),(.138,-.001),(.099,.023),(-.057,.022)],[("flask","hull-deep",[(-.09,.033),(.038,.039),(.082,.023),(.115,.024)])])
notes(d,"A single cyan wedge meets the diner's face above the dark bottle.","Ein einzelner cyanfarbener Keil trifft über der dunklen Flasche auf das Gesicht der essenden Person.","Hair tie, heel trims, bottle closure and separate finger plates.","Haargummi, Fersenbesatz, Flaschenverschluss und einzelne Fingerplatten.")
f.write(("A standing diner holds a layered luminous sandwich in one hand and an octagonal drink bottle in the other.","Eine stehende Person hält in einer Hand ein geschichtetes leuchtendes Brot und in der anderen eine achteckige Getränkeflasche."))
