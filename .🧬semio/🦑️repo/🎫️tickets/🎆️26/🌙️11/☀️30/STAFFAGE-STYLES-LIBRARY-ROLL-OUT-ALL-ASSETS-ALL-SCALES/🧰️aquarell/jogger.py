"""🏃 Hand-painted jogger at heel strike, in bone-local metres."""
import sys
import board
from c_kit import Kit, text, E_, F_, P_

PAINT = {
    "skin": ("burnt-sienna-pale", "skin", .82),
    "warm": ("burnt-sienna", "skin", .54),
    "red": ("alizarin-pale", "nylon-clothing", .81),
    "pool": ("alizarin", "nylon-clothing", .47),
    "short": ("ultramarine-pale", "nylon-clothing", .77),
    "shoe": ("paper", "leather-shoe", .94),
    "sole": ("shadow-blue", "leather-shoe", .65),
    "hair": ("sepia", "hair", .34),
}

def paint(k, id, bone, pigment, z, rings, cap, side=None):
    """🖌️ Lay one pigmented stroke along the bone, mirroring paired limbs."""
    color, material, tone = PAINT[pigment]
    for suffix in (("l","r") if side else ("",)):
        label = "-" + suffix if suffix else ""
        order = (z + (4 if suffix == "r" else 0), z, z)
        sections = [(u,v,w * (-1 if suffix == "r" else 1),d,b) for u,v,w,d,b in rings]
        k.soft(id+label, bone+label, sections, color, material, tone, order, cap=cap,
               line=pigment not in ("warm","pool","sole"), flow={50:2,100:1,200:0,500:0}[k.s.scale])

def fine(k):
    p=lambda *a: paint(k,*a)
    p("singlet","chest","red",6,[(-.20,-.009,0,.082,.118),(-.135,-.012,0,.095,.135),(-.025,-.014,0,.11,.151),(.105,-.027,0,.119,.167),(.205,-.019,0,.105,.169),(.248,-.014,0,.086,.146)],(.025,.027))
    p("underarm-crimson","chest","pool",6.4,[(-.16,.048,-.072,.026,.043),(-.075,.061,-.085,.033,.052),(.056,.067,-.09,.043,.066),(.147,.045,-.112,.03,.044)],(.022,.023))
    p("neck","neck","skin",6.2,[(-.038,0,0,.057,.06),(.02,.004,0,.055,.057),(.09,-.004,0,.051,.056)],(.013,.012))
    p("face","head","skin",8,[(-.054,-.032,0,.045,.045),(-.015,-.018,0,.08,.066),(.032,-.02,0,.098,.079),(.099,.002,0,.085,.077),(.127,.003,0,.069,.059)],(.018,.014))
    p("cropped-hair","head","hair",8.6,[(.033,.061,0,.026,.055),(.084,.036,0,.064,.08),(.127,.016,0,.079,.077),(.147,.005,0,.05,.058)],(.012,.012))
    p("shorts-yoke","pelvis","short",5,[(-.077,.003,0,.094,.135),(-.013,.003,0,.111,.149),(.077,.002,0,.093,.132),(.114,.004,0,.083,.12)],(.015,.014))
    p("v-split-shorts","thigh","short",2,[(0,0,.002,.095,.084),(.084,-.006,.002,.098,.091),(.153,.003,.001,.091,.083),(.177,.004,.006,.087,.077)],(.019,.011),True)
    p("quadriceps","thigh","skin",1,[(.148,.003,0,.086,.076),(.219,.008,0,.085,.074),(.33,.009,0,.068,.059),(.419,.006,0,.058,.049)],(.018,.03),True)
    p("outside-knee","thigh","warm",2.3,[(.215,-.04,.042,.029,.028),(.286,-.042,.042,.03,.022),(.383,-.028,.03,.023,.021)],(.017,.02),True)
    p("calf","shank","skin",1.3,[(-.013,0,0,.055,.049),(.076,-.013,.003,.07,.057),(.144,-.027,.001,.071,.056),(.272,-.017,0,.045,.041),(.415,0,0,.034,.033)],(.016,.017),True)
    p("trainer","toe","shoe",2,[(-.187,.05,0,.04,.034),(-.148,.063,0,.057,.045),(-.067,.05,0,.045,.047),(.017,.035,0,.033,.049),(.075,.023,0,.018,.036)],(.014,.014),True)
    p("rubber-outsole","toe","sole",2.3,[(-.18,.014,0,.013,.033),(-.08,.012,0,.012,.048),(.024,.012,0,.012,.05),(.075,.014,0,.009,.035)],(.014,.012),True)
    p("deltoid","upper-arm","skin",3,[(0,0,0,.053,.054),(.059,.002,.001,.059,.055),(.136,.008,0,.051,.047),(.238,.003,0,.04,.036),(.308,-.004,0,.037,.035)],(.031,.019),True)
    p("forearm","forearm","skin",3.1,[(-.008,-.004,0,.038,.036),(.066,.008,0,.049,.043),(.163,.002,0,.039,.037),(.255,0,0,.031,.028)],(.014,.017),True)
    p("loose-fist","hand","skin",3.5,[(-.004,0,0,.031,.029),(.043,.01,0,.047,.035),(.087,.012,-.003,.039,.031)],(.011,.026),True)
    for side in ("l","r"):
        k.pencil("heel-seam-"+side,"toe-"+side,[(-.157,.049,.044),(-.14,.073,.043),(-.113,.079,.04)],9)
        k.pencil("short-split-"+side,"thigh-"+side,[(.128,.015,.082),(.159,.019,.082),(.181,.032,.072)],9)
    k.pencil("collar","chest",[(.221,-.084,-.081),(.193,-.114,0),(.226,-.08,.077)],9)

def middle(k):
    p=lambda *a: paint(k,*a)
    p("jersey","chest","red",5,[(-.218,-.008,0,.084,.122),(-.08,-.013,0,.10,.138),(.095,-.025,0,.119,.17),(.232,-.014,0,.093,.149)],(.016,.047))
    p("jersey-flush","chest","pool",5.5,[(-.14,.053,-.08,.036,.047),(.018,.063,-.085,.04,.052),(.162,.051,-.101,.031,.055)],(.03,.033))
    p("throat","neck","skin",6,[(-.049,0,0,.056,.059),(.079,-.004,0,.057,.056)],(.02,.025))
    p("brow-and-chin","head","skin",7,[(-.051,-.031,0,.054,.047),(.015,-.024,0,.095,.076),(.087,0,0,.094,.082),(.127,.004,0,.071,.062)],(.017,.02))
    p("hairline","head","hair",7.5,[(.077,.042,0,.053,.073),(.131,.012,0,.079,.074)],(.023,.028))
    p("waist","pelvis","short",4,[(-.064,.006,0,.108,.142),(.072,.002,0,.098,.132)],(.028,.039))
    p("split-shorts","thigh","short",2,[(.012,0,0,.091,.088),(.094,-.004,0,.096,.088),(.162,.003,0,.092,.078)],(.04,.023),True)
    p("bare-knee","thigh","skin",1,[(.155,.003,0,.087,.077),(.278,.009,0,.076,.068),(.418,.004,0,.057,.05)],(.019,.027),True)
    p("calf","shank","skin",1,[(-.003,0,0,.056,.05),(.122,-.024,0,.07,.057),(.268,-.015,0,.049,.042),(.412,.001,0,.035,.034)],(.024,.026),True)
    p("road-shoe","toe","shoe",2,[(-.177,.054,0,.049,.04),(-.092,.056,0,.053,.048),(.037,.03,0,.029,.049),(.071,.021,0,.019,.037)],(.022,.02),True)
    p("bare-upper-arm","upper-arm","skin",3,[(.012,0,0,.055,.055),(.111,.006,0,.055,.051),(.303,-.002,0,.04,.036)],(.036,.024),True)
    p("wrist-and-fist","forearm","skin",3,[(.001,0,0,.041,.039),(.092,.007,0,.048,.045),(.241,0,0,.032,.03),(.321,.01,0,.044,.036)],(.019,.047),True)
    k.pencil("neckline","chest",[(.227,-.086,-.077),(.197,-.112,0),(.225,-.084,.078)],9)

def small(k):
    p=lambda *a: paint(k,*a)
    p("vest","chest","red",5,[(-.215,0,0,.092,.122),(.112,-.022,0,.121,.17),(.233,-.016,0,.09,.148)],(.029,.05))
    p("wet-flank","chest","pool",5.4,[(-.123,.042,-.067,.049,.051),(.114,.05,-.088,.055,.07)],(.053,.06))
    p("head-and-throat","head","skin",7,[(-.112,0,0,.049,.052),(.014,-.023,0,.098,.078),(.113,0,0,.086,.077)],(.031,.048))
    p("running-shorts","pelvis","short",4,[(-.097,0,0,.101,.14),(.084,.002,0,.097,.135)],(.043,.031))
    p("thigh","thigh","skin",1,[(.068,.001,0,.092,.082),(.252,.008,0,.083,.07),(.412,.003,0,.059,.05)],(.042,.035),True)
    p("hem","thigh","short",2,[(.013,-.001,0,.093,.088),(.153,.003,0,.093,.083)],(.032,.036),True)
    p("lower-leg","shank","skin",1,[(-.002,0,0,.054,.051),(.13,-.02,0,.069,.056),(.402,0,0,.037,.036)],(.026,.037),True)
    p("trainer","toe","shoe",2,[(-.165,.047,0,.048,.045),(.016,.036,0,.037,.05),(.067,.024,0,.022,.041)],(.037,.026),True)
    p("upper-arm","upper-arm","skin",3,[(.021,0,0,.059,.053),(.291,.002,0,.043,.039)],(.046,.032),True)
    p("bent-forearm","forearm","skin",3,[(.021,.001,0,.047,.043),(.235,.001,0,.034,.031),(.317,.011,0,.044,.039)],(.033,.052),True)

def distant(k):
    p=lambda *a: paint(k,*a)
    p("red-jersey","chest","red",5,[(-.303,0,0,.098,.136),(.093,-.021,0,.122,.17),(.222,-.014,0,.096,.145)],(.076,.064))
    p("pigment-drop","chest","pool",5.4,[(-.18,.041,-.077,.049,.052),(.072,.048,-.09,.055,.074)],(.058,.071))
    p("head","head","skin",7,[(-.085,-.005,0,.058,.057),(.068,-.014,0,.1,.082)],(.073,.092))
    p("striding-thigh","thigh","short",1,[(.03,.001,0,.092,.087),(.398,.006,0,.062,.054)],(.082,.053),True)
    p("striding-shin","shank","skin",1,[ (.024,-.009,0,.06,.053),(.12,-.023,0,.066,.056),(.391,0,0,.041,.039)],(.048,.051),True)
    p("shoe-dab","toe","shoe",2,[(-.146,.045,0,.046,.048),(.043,.031,0,.031,.05)],(.053,.049),True)
    p("arm","upper-arm","skin",3,[(.029,0,0,.06,.054),(.284,.002,0,.044,.039)],(.06,.046),True)
    p("fist-stroke","forearm","skin",3,[(.03,.004,0,.046,.044),(.313,.008,0,.04,.037)],(.05,.06),True)

WORDS = {
50: ("A rose singlet flutters above split indigo shorts. Paper-white road shoes catch the light.","Ein rosafarbenes Laufhemd flattert über geschlitzten indigoblauen Shorts. Papierweisse Laufschuhe fangen das Licht.","Graphite picks out the collar, heel counter and split hem.","Graphit zeichnet Ausschnitt, Fersenkappe und Seitenschlitz.","Individual laces and fingers dissolve in the wash.","Schnürsenkel und einzelne Finger lösen sich in der Lasur auf."),
100: ("A crimson side wash turns the singlet. Bare knees follow the split shorts.","Eine karminrote Seitenlasur rundet das Laufhemd. Blanke Knie folgen den geschlitzten Shorts.","Wrist and loose fist share a stroke. A single pencil line describes the neckline.","Handgelenk und lockere Faust teilen sich einen Strich. Ein Bleistiftstrich zeichnet den Ausschnitt.","Shoe seams, outsole wash and knee glaze disappear.","Schuhnähte, Sohlenlasur und Knielasur entfallen."),
200: ("The indigo hem interrupts a single sienna thigh wash.","Der indigoblaue Saum unterbricht einen einzigen sienafarbenen Oberschenkelstrich.","Head and throat become one taper. A single wet touch darkens the vest.","Kopf und Hals bilden einen auslaufenden Strich. Ein nasser Tupfer dunkelt das Hemd ab.","Hair, collar and graphite disappear.","Haar, Ausschnitt und Graphit entfallen."),
500: ("A rose dab leads the flying stride, weighted by a crimson drop at the hip.","Ein rosafarbener Tupfer führt den Laufschritt an. Ein karminroter Tropfen betont die Hüfte.","Shorts and thighs merge. Bent elbows and flexing knees retain their pivots.","Shorts und Oberschenkel verschmelzen. Gebeugte Ellbogen und Knie behalten ihre Drehpunkte.","The hairline, waistband, hems and seams disappear.","Haaransatz, Bund, Säume und Nähte entfallen.")
}

def sheet(scale, draw):
    """🎨 Paint one independently placed sheet and its matching body."""
    k=Kit("👤️humans/jogger",scale)
    k.s.lift = .962
    draw(k)
    w=WORDS[scale]
    d={ "essence":text(*w[:2]),"proportions":text("The runner spans 1.83 m from sole to crown in rest position.","In Ruhestellung misst die Figur von der Sohle bis zum Scheitel 1,83 m."),"simplified":text(*w[2:4]),"omitted":text(*w[4:])}
    for view,points in zip((E_,F_,P_),GROUND[scale]):
        k.s.ground(view,"contact-wash","toe-l",points)
    v=dict(d,essence=text("The articulated body carries the washes through the running stride. "+w[0],"Der gegliederte Körper trägt die Lasuren durch den Laufschritt. "+w[1]))
    k.write(d,v,text("Hand-painted running study with a rose singlet, split shorts and paper-white trainers.","Handgemalte Laufstudie mit rosafarbenem Hemd, geschlitzten Shorts und papierweissen Laufschuhen."))

GROUND={
50:([(-.27,-.004),(-.09,.001),(.13,-.003),(.16,-.011),(.03,-.023),(-.21,-.022)],[(-.21,-.005),(.02,.001),(.17,-.014),(.06,-.026),(-.16,-.022)],[(.05,-.15),(.22,-.21),(.31,-.17),(.23,-.098),(.1,-.101)]),
100:([(-.25,-.006),(-.045,.001),(.16,-.012),(.087,-.044),(-.19,-.038)],[(-.22,-.009),(.01,.001),(.18,-.019),(.09,-.043),(-.17,-.038)],[(.044,-.15),(.22,-.23),(.33,-.18),(.22,-.09),(.09,-.10)]),
200:([(-.29,-.014),(-.04,.002),(.18,-.022),(.09,-.071),(-.22,-.068)],[(-.23,-.018),(.004,.001),(.19,-.027),(.07,-.074),(-.18,-.065)],[(.02,-.16),(.23,-.25),(.35,-.18),(.21,-.079),(.081,-.10)]),
500:([(-.31,-.018),(.013,.002),(.21,-.042),(.06,-.126),(-.23,-.108)],[(-.26,-.028),(.034,.001),(.22,-.061),(.03,-.129),(-.17,-.11)],[(-.01,-.17),(.24,-.29),(.38,-.19),(.20,-.053),(.06,-.09)])}

board.CREATED="2026-12-01"
board.AUTHOR="Semio staffage aquarell modelling artist (Astra)"
for number,draw in ((50,fine),(100,middle),(200,small),(500,distant)):
    sheet(number,draw)
