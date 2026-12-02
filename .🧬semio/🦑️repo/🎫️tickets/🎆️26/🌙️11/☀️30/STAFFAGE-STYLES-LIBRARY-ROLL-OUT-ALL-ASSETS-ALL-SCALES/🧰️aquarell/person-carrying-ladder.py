"""🪜 An electrician balances a wet-blue aluminium ladder on one shoulder."""
import board
from c_kit import ALL,text
from wash_study import WashStudy

PAINT={"vest":("hi-vis-polyester","yellow-ochre-pale",.85),"yellow":("hi-vis-polyester","yellow-ochre",.6),"stripe":("retroreflective","paper",.96),"shirt":("cotton-clothing","ultramarine-pale",.79),"trousers":("cotton-clothing","neutral-tint-pale",.77),"knee":("cotton-clothing","neutral-tint",.49),"skin":("skin","burnt-sienna-pale",.82),"gloves":("glove","burnt-sienna",.53),"boots":("leather-shoe","sepia",.41),"hardhat":("hdpe-shell","paper",.94),"rail":("aluminium-rail","shadow-blue",.77),"silver":("aluminium-rail","neutral-tint-pale",.79),"foot":("pvc-foot","sepia",.42)}
SCALES=(50,100,200,500)
def figure(k,i):
    def part(label,bone,pigment,z,profiles,*,pair=False,off=0,glaze=False):
        section=profiles[i]
        if section:
            tips,*rings=section
            k.put(label,bone,pigment,z,rings,tips,pair=pair,off=off,glaze=glaze)
    part("work-vest","torso","vest",5,[
        ((.023,.028),(-.038,.001,.1,.132),(.051,-.002,.11,.14),(.179,-.01,.12,.151),(.30,-.013,.124,.17),(.386,-.009,.105,.157),(.414,-.004,.087,.134)),
        ((.033,.036),(-.037,.001,.104,.137),(.09,-.004,.113,.146),(.25,-.011,.124,.169),(.402,-.006,.095,.145)),
        ((.044,.053),(-.06,.002,.107,.14),(.216,-.008,.124,.168),(.389,-.006,.1,.149)),
        ((.075,.074),(-.142,.004,.115,.151),(.19,-.006,.126,.168),(.37,-.005,.104,.149))])
    part("ochre-side","torso","yellow",5.5,[
        ((.02,.029),(.009,.051,.035,.045),(.103,.061,.043,.053),(.21,.068,.045,.058),(.337,.046,.032,.048)),
        ((.035,.04),(.022,.048,.045,.051),(.159,.066,.048,.061),(.318,.053,.04,.055)),
        ((.05,.066),(.033,.049,.048,.058),(.283,.055,.05,.063)),
        ((.079,.089),(.002,.043,.055,.061),(.25,.05,.056,.066))],off=-.087,glaze=True)
    part("vest-band","torso","stripe",5.7,[
        ((.008,.009),(.079,-.004,.116,.147),(.106,-.006,.118,.15)),
        ((.014,.016),(.079,-.005,.118,.15),(.105,-.005,.12,.152)),None,None],glaze=True)
    part("belt-and-seat","pelvis","trousers",4,[
        ((.024,.027),(-.093,.006,.111,.145),(-.016,.002,.12,.152),(.076,.001,.105,.141)),
        ((.033,.039),(-.08,.005,.117,.148),(.062,.001,.11,.143)),
        ((.056,.057),(-.059,.004,.117,.148),(.045,.002,.111,.143)),None])
    part("cargo-thigh","thigh","trousers",2,[
        ((.026,.025),(.002,0,.096,.085),(.099,-.003,.10,.087),(.236,.003,.086,.073),(.391,.004,.067,.059)),
        ((.038,.038),(.012,0,.098,.086),(.17,.001,.094,.08),(.377,.004,.07,.061)),
        ((.055,.052),(.027,0,.1,.088),(.357,.004,.074,.064)),
        ((.083,.078),(.045,0,.103,.089),(.334,.004,.076,.067))],pair=True)
    part("work-shin","shank","trousers",2.1,[
        ((.021,.024),(-.005,.002,.064,.057),(.111,-.013,.072,.062),(.242,-.013,.059,.053),(.398,0,.047,.048)),
        ((.03,.036),(.009,.001,.067,.06),(.141,-.013,.073,.061),(.379,0,.05,.05)),
        ((.043,.053),(.021,-.003,.07,.063),(.14,-.012,.072,.062),(.355,0,.053,.051)),
        ((.065,.079),(.041,-.005,.073,.064),(.33,0,.058,.055))],pair=True)
    part("knee-pad","shank","knee",2.4,[
        ((.014,.017),(-.014,.042,.024,.044),(.018,.054,.029,.048),(.077,.042,.024,.04)),
        ((.023,.025),(.001,.043,.028,.046),(.06,.046,.026,.043)),None,None],pair=True,glaze=True)
    part("safety-boots","toe","boots",2.5,[
        ((.015,.015),(-.181,.05,.044,.036),(-.132,.06,.055,.046),(-.048,.043,.043,.05),(.027,.033,.032,.051),(.073,.021,.02,.039)),
        ((.029,.026),(-.167,.048,.048,.041),(-.065,.052,.052,.05),(.057,.027,.027,.046)),
        ((.052,.041),(-.146,.047,.048,.045),(.041,.032,.032,.051)),
        ((.07,.057),(-.126,.045,.046,.047),(.027,.035,.036,.053))],pair=True)
    part("shirt-sleeve","upper-arm","shirt",3,[
        ((.029,.026),(.002,0,.062,.059),(.067,.001,.068,.062),(.17,.003,.057,.053),(.29,0,.049,.046)),
        ((.041,.039),(.015,0,.066,.061),(.12,.002,.063,.057),(.274,0,.052,.048)),
        ((.056,.056),(.028,0,.069,.063),(.26,0,.054,.05)),
        ((.075,.078),(.044,0,.07,.064),(.237,0,.057,.052))],pair=True)
    part("working-cuff","forearm","shirt",3.3,[
        ((.019,.019),(.001,0,.047,.044),(.069,.004,.055,.05),(.159,.003,.045,.042),(.251,0,.036,.036)),
        ((.03,.031),(.013,0,.05,.047),(.095,.003,.054,.049),(.235,0,.04,.038)),
        ((.043,.054),(.024,0,.054,.05),(.213,.001,.042,.04),(.38,.004,.04,.036)),
        ((.064,.079),(.041,0,.056,.051),(.351,.004,.044,.04))],pair=True)
    part("gauntlet","hand","gloves",6.4,[
        ((.014,.02),(.004,0,.034,.032),(.061,.003,.044,.037),(.11,.008,.043,.035),(.154,.005,.029,.027)),
        ((.024,.033),(.015,0,.038,.034),(.085,.006,.045,.039),(.14,.004,.032,.03)),None,None],pair=True)
    part("jaw-and-neck","head","skin",6.5,[
        ((.029,.024),(-.129,.003,.049,.052),(-.074,-.021,.058,.053),(-.011,-.023,.087,.072),(.067,-.007,.095,.078),(.102,.002,.082,.069)),
        ((.034,.036),(-.117,0,.053,.055),(-.028,-.02,.086,.073),(.083,-.003,.091,.077)),
        ((.049,.045),(-.099,-.004,.057,.057),(.014,-.017,.09,.077),(.066,-.006,.09,.078)),
        ((.067,.06),(-.08,-.007,.062,.06),(.04,-.011,.094,.079))])
    part("white-shell","head","hardhat",7.4,[
        ((.007,.014),(.074,-.014,.11,.093),(.095,-.008,.109,.094),(.124,.003,.099,.085),(.154,.005,.071,.061),(.17,.005,.042,.041)),
        ((.013,.023),(.078,-.013,.113,.094),(.119,.001,.103,.089),(.154,.005,.075,.064)),
        ((.021,.036),(.082,-.012,.114,.095),(.142,.004,.087,.076)),
        ((.034,.052),(.089,-.012,.115,.096),(.125,.001,.097,.083))])
    if i==0:
        k.pencil("vest-opening","torso",[(.39,-.092,-.041),(.281,-.133,-.021),(.15,-.12,-.013)],8)
        k.pencil("helmet-ridge","head",[(.102,-.062,-.073),(.143,-.035,-.069),(.159,.003,-.057)],8)
        for side in ("l","r"):
            k.pencil("cargo-flap-"+side,"thigh-"+side,[(.13,.02,.083),(.159,.03,.083),(.166,-.026,.086)],8)

def ladder(k,i):
    rails=[
        ((-1.433,.013,.013,.033),(-.77,.014,.014,.034),(-.08,.012,.014,.035),(.64,.013,.013,.033),(1.428,.014,.013,.034)),
        ((-1.427,.016,.017,.036),(-.4,.016,.018,.037),(.4,.015,.017,.037),(1.424,.016,.017,.036)),
        ((-1.415,.022,.023,.039),(.07,.022,.023,.04),(1.412,.022,.023,.039)),
        ((-1.399,.034,.035,.044),(1.398,.034,.035,.044))]
    upper=[
        ((-1.431,.388,.013,.033),(-.84,.386,.014,.034),(-.13,.389,.013,.033),(.63,.386,.014,.034),(1.429,.388,.013,.033)),
        ((-1.426,.385,.017,.037),(-.37,.384,.017,.036),(.46,.386,.018,.037),(1.424,.385,.017,.036)),
        ((-1.412,.378,.023,.04),(-.05,.379,.023,.04),(1.411,.378,.023,.039)),
        ((-1.397,.367,.035,.044),(1.397,.367,.035,.044))]
    ends=[(.009,.012),(.014,.019),(.027,.034),(.046,.05)][i]
    k.put("lower-stile","ladder","rail",6.1,rails[i],ends)
    k.put("upper-stile","ladder","silver",6.2,upper[i],ends)
    bars=[(-1.259,-.976,-.701,-.418,-.139,.143,.419,.698,.983,1.259),(-1.253,-.966,-.699,-.414,-.141,.14,.417,.703,.975,1.254),(-1.247,-.826,-.411,.007,.425,.841,1.247),(-1.226,-.615,.006,.619,1.224)][i]
    depth=[.015,.018,.025,.038][i]
    for j,u in enumerate(bars):
        k.tube("cross-rung-"+str(j+1),"ladder",[(u,.026,0,depth,.024),(u+.002,.189,-.001,depth,.026),(u-.001,.376,0,depth,.024)],"neutral-tint-pale","aluminium-rail",.75,6)
    if i<2:
        for j,y in enumerate((.014,.386)):
            k.put("rubber-heel-"+str(j+1),"ladder","foot",6.6,[(-1.446,y,.019,.039),(-1.406,y,.019,.039)],(.006,.006))
    if i==0:
        k.pencil("rail-reflection","ladder",[(-1.1,.396,-.031),(-.88,.397,-.032),(-.71,.395,-.031)],7)
WORDS=[
 ("A straw-yellow safety vest and white helmet steady a long blue-grey ladder.","Eine strohgelbe Warnweste und ein weisser Helm tragen die lange blaugraue Leiter.","The middle of the lower rail rests at the shoulder; ten loose rungs keep the gaps open.","Die Mitte des unteren Holms liegt an der Schulter. Zehn lockere Sprossen lassen die Zwischenräume offen.","Bolt heads, laces and glove stitching dissolve in the washes.","Bolzenköpfe, Schnürsenkel und Handschuhnähte gehen in den Lasuren auf."),
 ("The silver ladder crosses a single reserved stripe on the yellow vest.","Die silberne Leiter kreuzt einen ausgesparten Streifen der gelben Weste.","Two rails and ten strokes describe the ladder. A grey kneepad turns each trouser leg.","Zwei Holme und zehn Striche zeichnen die Leiter. Graue Knieschoner runden die Hosenbeine.","Pencil seams and the helmet ridge disappear.","Bleistiftnähte und Helmgrat entfallen."),
 ("Seven rungs keep a fine ladder pattern across the carrying figure.","Sieben Sprossen halten ein feines Leitermuster über der tragenden Figur.","The hands end the sleeve strokes. One ochre wash turns the vest.","Die Hände bilden die Enden der Ärmelstriche. Eine Ockerlasur rundet die Weste.","The reflective band, cargo flaps and separate knee pads disappear.","Reflexband, Taschenklappen und einzelne Knieschoner entfallen."),
 ("Five cross-rungs divide the long span above the worker's stride.","Fünf Sprossen gliedern die lange Spannweite über dem Schritt des Arbeiters.","The ochre torso and white helmet read as two dabs. The ladder moves on its own bone.","Ockerfarbener Rumpf und weisser Helm bilden zwei Tupfer. Die Leiter bewegt sich auf ihrem eigenen Knochen.","Separate gloves, belt and shoe seams disappear.","Einzelne Handschuhe, Gürtel und Schuhnähte entfallen.")]
board.CREATED="2026-12-01"
board.AUTHOR="Semio staffage aquarell modelling artist (Astra)"
for i,n in enumerate(SCALES):
    k=WashStudy("👤️humans/person-carrying-ladder",n,PAINT)
    figure(k,i)
    ladder(k,i)
    x=(.025,.046,.08,.14)[i]
    for view,ring in zip(ALL,([(-.20,-.944),(.04,-.94),(.31,-.945),(.18,-.941-x),(-.12,-.941-x*.72)],[(-.24,-.944),(.015,-.94),(.22,-.945),(.12,-.941-x),(-.16,-.941-x*.77)],[(.014,-.12),(.23,-.20),(.35,-.13),(.20,-.057),(.08,-.084)])):
        k.s.ground(view,"heel-shadow","toe-r",ring)
    words=WORDS[i]
    d={"essence":text(*words[:2]),"proportions":text("A 1.82 m electrician carries a 2.88 m ladder with a 0.40 m rail spacing overall.","Ein 1,82 m grosser Elektriker trägt eine 2,88 m lange und insgesamt 0,40 m breite Leiter."),"simplified":text(*words[2:4]),"omitted":text(*words[4:])}
    v=dict(d,essence=text("The shoulder-borne ladder pivots as one rigid frame. "+words[0],"Die geschulterte Leiter schwenkt als starrer Rahmen. "+words[1]))
    k.write(d,v,text("Hand-painted study of a shoulder-borne aluminium ladder and its carrier.","Handgemalte Studie einer geschulterten Aluminiumleiter und ihres Trägers."))
