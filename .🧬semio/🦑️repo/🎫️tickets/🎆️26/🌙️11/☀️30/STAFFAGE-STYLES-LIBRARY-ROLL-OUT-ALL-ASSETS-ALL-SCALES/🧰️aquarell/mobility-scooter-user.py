"""🛵 A knitted-cap driver on a four-wheel blue mobility scooter."""
import board
from c_kit import ALL, text
from wash_study import WashStudy

PAINT={
 "shell":("abs-shell","ultramarine-pale",.79),"blue":("abs-shell","ultramarine",.48),
 "battery":("battery-case","neutral-tint",.48),"vinyl":("vinyl","neutral-tint-pale",.75),
 "metal":("steel-tube","shadow-blue",.72),"basket":("steel-wire","neutral-tint-pale",.76),
 "glint":("lamp-lens","yellow-ochre-pale",.88),"jacket":("fleece","yellow-ochre-pale",.85),
 "quilt":("fleece","yellow-ochre",.60),"cap":("knit-wool","sap-green-pale",.79),
 "green":("knit-wool","sap-green",.49),"skin":("skin","burnt-sienna-pale",.81),
 "pants":("denim","ultramarine-pale",.77),"shoe":("canvas-sneaker","paper",.92),
 "glove":("leather-glove","sepia",.41),
}
def wheels(k,outer,inner,radius,hub):
    """🛞 Place the four free-rolling side disks and the visible hub washes."""
    for axle in ("rear-wheel","front-wheel"):
        for side,sgn in (("l",1),("r",-1)):
            a,b=sorted((inner*sgn,outer*sgn))
            z=4 if sgn<0 else 0.4
            k.disc(axle+"-tyre-"+side,axle,(0,0),a,b,(radius,radius),"neutral-tint","pu-tyre",.46,z)
            if hub:
                a,b=sorted(((outer-.003)*sgn,(outer+.004)*sgn))
                k.disc(axle+"-hub-"+side,axle,(0,.001),a,b,(hub,hub*.985),"shadow-blue","aluminium-rim",.72,z+.2,line=False)

def close(k):
    w=k.put
    wheels(k,.277,.201,.125,.076)
    w("tail-shroud","chassis","shell",2,[(-.195,.19,.04,.235),(-.137,.19,.05,.29),(.076,.19,.052,.30),(.242,.181,.04,.27)],(.018,.036))
    w("shroud-pool","chassis","blue",2.5,[(-.14,.176,.025,.048),(-.04,.166,.033,.066),(.15,.17,.028,.057)],(.025,.037),off=-.23,glaze=True)
    w("battery-case","chassis","battery",1.3,[(-.096,.059,.073,.15),(-.024,.061,.084,.173),(.229,.06,.074,.155)],(.022,.032))
    w("footboard","chassis","shell",2,[(.207,.008,.024,.145),(.354,.006,.026,.16),(.619,.005,.024,.158),(.823,.009,.025,.145)],(.016,.03))
    w("front-nose","chassis","shell",2.2,[(.816,.10,.10,.15),(.873,.125,.13,.166),(.979,.12,.137,.171),(1.058,.113,.087,.134)],(.025,.027))
    w("front-mudguard","chassis","blue",2.4,[(.78,.197,.025,.235),(.879,.208,.032,.279),(.981,.207,.032,.282),(1.051,.193,.026,.229)],(.018,.017))
    w("headlamp","chassis","glint",3,[(1.055,.188,.027,.039),(1.079,.189,.026,.04)],(.009,.013))
    w("seat-plinth","chassis","metal",2,[(.042,.28,.071,.061),(.135,.28,.069,.061)],(.015,.021))
    w("cushion","chassis","vinyl",3,[(-.132,.391,.034,.202),(-.061,.40,.041,.234),(.19,.397,.043,.241),(.347,.39,.032,.207)],(.017,.027))
    k.tube("upholstered-back","chassis",[(-.10,.401,0,.039,.192),(-.129,.508,0,.047,.22),(-.176,.73,0,.046,.23),(-.211,.908,0,.036,.201)],"neutral-tint-pale","vinyl",.75,2.4)
    for sgn in (-1,1):
        k.tube("arm-pad-"+("left" if sgn==1 else "right"),"chassis",[(-.067,.541,.265*sgn,.027,.026),(.048,.55,.27*sgn,.026,.029),(.257,.544,.267*sgn,.024,.025)],"neutral-tint","vinyl",.5,4)
    k.tube("angled-tiller","chassis",[(.9,.17,0,.026,.03),(.814,.343,0,.031,.034),(.705,.589,0,.029,.035),(.621,.744,0,.028,.034)],"shadow-blue","steel-tube",.72,3)
    k.tube("steering-bar","chassis",[(.621,.752,-.2,.02,.02),(.617,.754,-.08,.023,.02),(.622,.755,.08,.022,.021),(.624,.752,.2,.022,.02)],"neutral-tint","rubber-grip",.47,4)
    w("basket-shell","chassis","basket",3,[(.731,.488,.104,.13),(.772,.496,.12,.165),(.9,.498,.13,.179),(.948,.49,.108,.14)],(.012,.019))
    k.tube("front-basket-rim","chassis",[(.728,.596,-.16,.012,.014),(.84,.619,-.178,.012,.014),(.948,.604,-.164,.013,.013)],"neutral-tint","steel-wire",.49,4)
    w("quilted-coat","torso","jacket",5,[(-.16,.008,.112,.145),(-.065,.002,.122,.153),(.066,-.009,.12,.16),(.18,-.013,.111,.169),(.248,-.003,.087,.143)],(.03,.033))
    w("coat-shade","torso","quilt",5.5,[(-.112,.055,.041,.047),(.003,.071,.048,.057),(.153,.052,.037,.053)],(.025,.03),off=-.085,glaze=True)
    w("trouser-seat","pelvis","pants",4,[(-.08,.006,.122,.145),(.013,.001,.12,.151),(.082,.002,.098,.14)],(.022,.026))
    w("seated-thigh","thigh","pants",3,[(.006,0,.096,.084),(.109,-.004,.1,.085),(.262,.001,.086,.073),(.402,.006,.068,.059)],(.029,.025),pair=True)
    w("shin","shank","pants",3,[(0,0,.064,.057),(.11,-.012,.071,.061),(.252,-.015,.057,.053),(.397,.001,.049,.049)],(.023,.026),pair=True)
    w("deck-shoe","toe","shoe",3.3,[(-.181,.041,.039,.035),(-.125,.053,.05,.045),(-.044,.039,.038,.049),(.036,.028,.027,.047),(.062,.021,.019,.036)],(.015,.012),pair=True)
    w("sleeve","arm","jacket",4,[(.006,0,.066,.059),(.086,.003,.071,.063),(.192,.004,.058,.054),(.303,0,.051,.047)],(.031,.024),pair=True)
    w("steering-cuff","forearm","jacket",4.1,[(0,0,.048,.045),(.073,.004,.055,.049),(.16,.003,.045,.042),(.237,.001,.039,.038)],(.02,.016),pair=True)
    w("leather-glove","hand","glove",6.4,[(.003,0,.034,.031),(.064,.002,.045,.036),(.121,.007,.041,.034),(.159,.004,.028,.024)],(.014,.019),pair=True)
    w("neck","neck","skin",6,[(-.043,0,.052,.055),(.084,-.002,.054,.054)],(.017,.016))
    w("driver-face","head","skin",7,[(-.069,-.026,.047,.043),(-.019,-.022,.084,.069),(.047,-.009,.091,.077),(.09,.002,.079,.068)],(.017,.018))
    w("wool-cap","head","cap",7.4,[(.063,-.006,.095,.082),(.09,.003,.099,.085),(.113,.009,.082,.07),(.13,.012,.059,.054)],(.009,.013))
    w("ribbed-brim","head","green",7.7,[(.056,-.006,.099,.083),(.079,-.004,.1,.084)],(.006,.006),glaze=True)
    k.pencil("yoke-seam","torso",[(.156,-.091,-.08),(.14,-.119,-.01),(.155,-.10,.079)],8)
    for i,offset in enumerate((-.072,-.018,.046)):
        k.pencil("wire-"+str(i),"chassis",[(.84+offset,.39,-.14),(.845+offset,.495,-.168),(.85+offset,.59,-.163)],8)
    k.pencil("quilt-stitch","torso",[(.04,-.093,-.072),(.031,-.12,-.013),(.045,-.099,.071)],8)

def park(k):
    w=k.put
    wheels(k,.277,.20,.125,.071)
    w("motor-and-battery","chassis","battery",1, [(-.12,.071,.083,.16),(.05,.074,.086,.177),(.229,.069,.075,.16)],(.025,.033))
    w("blue-tail","chassis","shell",2,[(-.18,.19,.047,.26),(.058,.19,.053,.30),(.225,.18,.044,.275)],(.035,.05))
    w("side-glaze","chassis","blue",2.5,[(-.12,.17,.03,.055),(.13,.17,.031,.064)],(.036,.044),off=-.22,glaze=True)
    w("platform","chassis","shell",2,[(.214,.008,.028,.148),(.5,.005,.029,.16),(.809,.009,.03,.149)],(.027,.043))
    w("cowling","chassis","shell",2.3,[(.81,.107,.099,.154),(.92,.128,.135,.17),(1.046,.11,.096,.14)],(.037,.045))
    w("splashguard","chassis","blue",2.5,[(.791,.198,.033,.25),(.919,.209,.035,.28),(1.038,.197,.032,.248)],(.029,.03))
    w("seat","chassis","vinyl",3,[(-.119,.392,.038,.207),(.09,.399,.045,.242),(.32,.39,.035,.216)],(.032,.049))
    k.tube("backrest","chassis",[(-.103,.409,0,.044,.204),(-.15,.62,0,.05,.227),(-.208,.90,0,.043,.211)],"neutral-tint-pale","vinyl",.76,2.5)
    k.tube("tiller","chassis",[(.897,.182,0,.032,.038),(.782,.43,0,.034,.038),(.626,.738,0,.033,.038)],"shadow-blue","steel-tube",.73,3)
    k.tube("bar","chassis",[(.623,.751,-.19,.026,.024),(.619,.753,0,.026,.024),(.624,.752,.19,.026,.024)],"neutral-tint","rubber-grip",.5,4)
    w("basket","chassis","basket",3,[(.738,.49,.111,.146),(.835,.5,.13,.18),(.94,.49,.113,.148)],(.026,.028))
    w("padded-jacket","torso","jacket",5,[(-.165,.006,.115,.145),(-.029,-.001,.123,.155),(.13,-.011,.119,.168),(.234,-.005,.091,.145)],(.035,.044))
    w("saffron-wash","torso","quilt",5.6,[(-.10,.053,.046,.05),(.026,.067,.05,.057),(.13,.055,.04,.055)],(.033,.039),off=-.082,glaze=True)
    w("seat-of-jeans","pelvis","pants",4,[(-.071,.004,.12,.147),(.068,.002,.108,.142)],(.037,.039))
    w("jean-thigh","thigh","pants",3,[(.015,0,.099,.086),(.17,0,.096,.082),(.39,.004,.071,.061)],(.038,.037),pair=True)
    w("jean-shank","shank","pants",3,[(.009,0,.066,.06),(.13,-.013,.072,.062),(.377,0,.052,.05)],(.03,.04),pair=True)
    w("white-shoe","toe","shoe",3.3,[(-.164,.041,.044,.04),(-.058,.044,.044,.05),(.049,.026,.026,.043)],(.03,.027),pair=True)
    w("jacket-arm","arm","jacket",4,[(.016,0,.069,.061),(.12,.002,.064,.057),(.29,0,.052,.049)],(.041,.036),pair=True)
    w("cuff","forearm","jacket",4.1,[(.009,0,.051,.047),(.095,.003,.054,.049),(.224,.001,.041,.038)],(.028,.03),pair=True)
    w("gripping-glove","hand","glove",6.4,[(.011,0,.036,.032),(.081,.005,.044,.037),(.145,.004,.031,.028)],(.022,.032),pair=True)
    w("head-and-throat","head","skin",7,[(-.13,-.001,.05,.054),(-.031,-.019,.083,.069),(.065,-.005,.09,.076)],(.041,.036))
    w("green-hat","head","cap",7.4,[(.062,-.004,.099,.083),(.091,.003,.099,.085),(.119,.009,.079,.07)],(.014,.023))
    k.pencil("quilt-line","torso",[(.143,-.09,-.08),(.131,-.12,-.01),(.14,-.099,.078)],8)

def street(k):
    w=k.put
    wheels(k,.275,.195,.125,.062)
    w("battery-tail","chassis","shell",2,[(-.16,.14,.091,.25),(.042,.14,.096,.29),(.212,.13,.085,.261)],(.054,.061))
    w("foot-deck","chassis","shell",2,[(.213,.013,.034,.154),(.791,.013,.035,.152)],(.049,.065))
    w("blue-nose","chassis","blue",2.5,[(.804,.129,.097,.215),(.927,.143,.12,.272),(1.039,.129,.091,.197)],(.043,.056))
    w("seat-cushion","chassis","vinyl",3,[(-.096,.39,.042,.212),(.10,.397,.046,.24),(.30,.39,.041,.22)],(.056,.067))
    k.tube("seat-back","chassis",[(-.108,.424,0,.049,.214),(-.151,.66,0,.051,.23),(-.20,.884,0,.05,.217)],"neutral-tint-pale","vinyl",.75,2.5)
    k.tube("steering-column","chassis",[(.889,.198,0,.037,.044),(.772,.464,0,.038,.044),(.635,.716,0,.039,.044)],"shadow-blue","steel-tube",.73,3)
    w("basket-blot","chassis","basket",3,[(.752,.49,.11,.15),(.843,.50,.13,.18),(.929,.49,.115,.154)],(.038,.041))
    w("driver-jacket","torso","jacket",5,[(-.221,.006,.119,.148),(.065,-.006,.123,.164),(.222,-.006,.096,.149)],(.054,.055))
    w("yellow-ochre-turn","torso","quilt",5.5,[(-.104,.05,.047,.059),(.102,.054,.05,.063)],(.054,.068),off=-.083,glaze=True)
    w("thigh","thigh","pants",3,[(.027,0,.10,.088),(.22,.001,.091,.078),(.376,.005,.073,.064)],(.055,.051),pair=True)
    w("shank","shank","pants",3,[(.021,-.003,.068,.061),(.13,-.012,.073,.062),(.356,0,.054,.052)],(.044,.061),pair=True)
    w("trainer","toe","shoe",3.3,[(-.145,.041,.044,.043),(.032,.031,.031,.048)],(.051,.042),pair=True)
    w("upper-arm","arm","jacket",4,[(.029,0,.071,.064),(.274,0,.054,.05)],(.057,.053),pair=True)
    w("lower-arm-and-glove","forearm","jacket",4.1,[(.022,0,.054,.05),(.208,0,.043,.041),(.366,.005,.041,.035)],(.043,.054),pair=True)
    w("face","head","skin",7,[(-.112,-.004,.055,.056),(.015,-.017,.089,.075),(.057,-.007,.09,.076)],(.052,.042))
    w("cap","head","cap",7.4,[(.065,-.004,.1,.085),(.10,.005,.092,.08)],(.022,.043))

def square(k):
    w=k.put
    wheels(k,.276,.19,.125,None)
    w("rear-body","chassis","shell",2,[(-.14,.13,.097,.261),(.062,.14,.10,.29),(.19,.12,.09,.267)],(.075,.082))
    w("deck-and-nose","chassis","shell",2,[(.20,.03,.052,.163),(.64,.026,.045,.16),(.87,.12,.12,.24),(1.007,.13,.11,.22)],(.064,.088))
    w("seat","chassis","vinyl",3,[(-.082,.39,.047,.216),(.27,.39,.047,.228)],(.07,.101))
    k.tube("back","chassis",[(-.113,.442,0,.054,.22),(-.194,.866,0,.057,.221)],"neutral-tint-pale","vinyl",.75,2.5)
    k.tube("tiller-stroke","chassis",[(.883,.20,0,.043,.047),(.64,.71,0,.044,.047)],"shadow-blue","steel-tube",.73,3)
    w("basket-mark","chassis","basket",3,[(.77,.495,.116,.16),(.905,.495,.12,.17)],(.056,.062))
    w("gold-driver","torso","jacket",5,[(-.25,.005,.12,.15),(.043,-.004,.124,.165),(.20,-.004,.101,.15)],(.079,.079))
    w("pooled-gold","torso","quilt",5.5,[(-.12,.045,.054,.063),(.067,.051,.055,.066)],(.075,.086),off=-.081,glaze=True)
    w("legs","thigh","pants",3,[(.046,0,.101,.089),(.35,.004,.076,.067)],(.083,.08),pair=True)
    w("calves","shank","pants",3,[(.046,-.006,.072,.064),(.33,0,.059,.055)],(.071,.088),pair=True)
    w("shoes","toe","shoe",3.3,[(-.129,.042,.044,.046),(.019,.032,.034,.048)],(.068,.057),pair=True)
    w("sleeves","arm","jacket",4,[(.042,0,.071,.064),(.25,0,.057,.052)],(.074,.079),pair=True)
    w("gripping-arms","forearm","jacket",4.1,[(.041,0,.057,.051),(.338,.004,.044,.039)],(.064,.082),pair=True)
    w("head-in-beanie","head","cap",7, [(-.09,-.009,.064,.063),(.013,-.012,.094,.078),(.077,-.002,.097,.083)],(.07,.068))

WORDS={
50:("A yellow quilted rider sits above pale blue bodywork on four rolling grey wheels.","Ein Fahrer in gelber Steppjacke sitzt über einer hellblauen Karosserie auf vier rollenden grauen Rädern.","Three wire marks show the front basket. An ochre lamp and blue hub washes catch the light.","Drei Drahtstriche zeigen den Frontkorb. Ockerfarbene Leuchte und blaue Nabenlasuren fangen das Licht.","Counting individual spokes and basket intersections gives way to brush strokes.","Einzelne Speichen und Drahtkreuzungen gehen in Pinselstrichen auf."),
100:("The blue nose and yellow jacket carry the vehicle and its rider through the park.","Blaue Front und gelbe Jacke tragen Fahrzeug und Fahrer durch den Park.","A grey basket wash replaces the wire mesh. The paired hubs still roll with the tyres.","Eine graue Korblasur ersetzt das Drahtgeflecht. Die Naben rollen mit den Reifen.","Arm pads, cap ribs and the separate lamp disappear.","Armauflagen, Mützenrippen und die einzelne Leuchte entfallen."),
200:("An angled blue tiller links the driver's hands to the basket and nose.","Eine schräge blaue Lenksäule verbindet die Hände mit Korb und Bug.","Battery and rear fairing form one mass. The mudguard is part of the blue nose.","Akku und Heckschale bilden eine Masse. Der Kotflügel geht in den blauen Bug über.","Wire marks, quilt lines and the narrow steering bar disappear.","Drahtstriche, Steppnähte und schmaler Lenker entfallen."),
500:("A golden dab sits over the blue platform between four dark wheels.","Ein goldener Tupfer sitzt über der blauen Plattform zwischen vier dunklen Rädern.","Deck and nose sweep into one stroke. Head and cap become one shape.","Trittbrett und Bug fliessen in einen Strich. Kopf und Mütze bilden eine Form.","Hubs, arm pads, controls and seam lights disappear.","Naben, Armauflagen, Bedienelemente und Nahtlichter entfallen.")}
board.CREATED="2026-12-01"
board.AUTHOR="Semio staffage aquarell modelling artist (Astra)"
for number,draw in ((50,close),(100,park),(200,street),(500,square)):
    k=WashStudy("👤️humans/mobility-scooter-user",number,PAINT)
    draw(k)
    x={50:.026,100:.05,200:.085,500:.14}[number]
    for view,ring in zip(ALL,([(-.14,-.003),(.19,.001),(.75,-.004),(1.08,-.003),(.94,-x),(.2,-x*.75),(-.10,-x*.6)],[(-.31,-.004),(-.1,0),(.3,-.005),(.19,-x),(-.20,-x*.75)],[(.016,-.24),(.48,-.33),(1.03,-.31),(1.13,-.20),(.88,-.20),(.19,-.22)])):
        k.s.ground(view,"tyre-shadow","chassis",ring)
    words=WORDS[number]
    d={"essence":text(*words[:2]),"proportions":text("The tyres are 0.25 m high and the fairing spans 0.60 m.","Die Reifen sind 0,25 m hoch und die Verkleidung misst 0,60 m in der Breite."),"simplified":text(*words[2:4]),"omitted":text(*words[4:])}
    v=dict(d,essence=text("Each wheel pair rolls around its own axle. "+words[0],"Jedes Radpaar rollt um seine eigene Achse. "+words[1]))
    k.write(d,v,text("Hand-painted study of a four-wheel mobility scooter and its driver.","Handgemalte Studie eines vierrädrigen Elektromobils und seines Fahrers."))
