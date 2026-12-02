"""🧱 A leaning phone user in a plum hoodie, with a loose wash for masonry."""
import board
from c_kit import ALL, text, slab
from wash_study import WashStudy

PAINT = {
 "hood": ("cotton-clothing","alizarin-pale",.80), "plum": ("cotton-clothing","alizarin",.47),
 "jeans": ("cotton-clothing","ultramarine-pale",.76), "indigo": ("cotton-clothing","ultramarine",.48),
 "face": ("skin","burnt-sienna-pale",.81), "beanie": ("wool-hat","yellow-ochre-pale",.85),
 "rib": ("wool-hat","yellow-ochre",.62), "hair": ("hair","sepia",.32),
 "shoe": ("leather-shoe","paper",.93), "rubber": ("leather-shoe","shadow-blue",.68),
 "phone": ("phone-glass","neutral-tint",.38), "glint": ("phone-glass","paper",.93),
}

def detail(k):
    w=k.put
    w("hoodie","torso","hood",5,[(-.18,.003,.095,.138),(-.11,-.006,.115,.149),(-.018,-.003,.121,.156),(.096,-.015,.12,.174),(.193,-.014,.109,.172),(.239,.003,.09,.135)],(.026,.033))
    w("side-bloom","torso","plum",5.5,[(-.13,.053,.041,.045),(-.046,.072,.052,.054),(.039,.065,.044,.061),(.13,.055,.036,.048)],(.028,.03),off=-.087,glaze=True)
    w("kangaroo-pocket","torso","hood",5.6,[(-.149,-.089,.024,.083),(-.118,-.098,.03,.099),(-.074,-.105,.025,.089)],(.014,.019))
    w("folded-hood","torso","hood",5.4,[(.106,.054,.058,.094),(.177,.055,.075,.117),(.237,.039,.068,.107),(.263,.016,.06,.088)],(.023,.026))
    w("neck","neck","face",6,[(-.045,0,.053,.056),(.056,-.004,.058,.059),(.097,.002,.052,.055)],(.014,.012))
    w("jaw","head","face",6.8,[(-.084,-.034,.047,.044),(-.044,-.029,.074,.065),(.009,-.024,.094,.077),(.073,.001,.087,.078)],(.021,.026))
    w("sideburn","head","hair",7.1,[(-.003,.045,.045,.036),(.051,.031,.048,.045)],(.012,.012),off=-.043)
    w("watch-cap","head","beanie",7.3,[(.052,-.007,.102,.084),(.084,-.004,.106,.086),(.116,.004,.098,.08),(.14,.006,.072,.063)],(.009,.016))
    w("ribbed-turnup","head","rib",7.6,[(.049,-.007,.105,.087),(.071,-.006,.107,.087)],(.006,.007),glaze=True)
    w("seat","pelvis","jeans",4,[(-.078,.01,.111,.145),(-.012,.003,.116,.153),(.071,.001,.102,.14)],(.019,.032))
    w("jean-thigh","thigh","jeans",2,[(.002,-.001,.093,.083),(.092,-.008,.101,.085),(.223,.004,.088,.071),(.352,.008,.069,.061),(.405,.002,.061,.055)],(.029,.023),pair=True)
    w("jean-shank","shank","jeans",2,[(0,.001,.062,.055),(.107,-.015,.073,.06),(.203,-.018,.063,.056),(.336,-.003,.048,.049),(.394,0,.046,.048)],(.023,.017),pair=True)
    w("denim-fold","shank","indigo",2.4,[(.058,-.044,.022,.024),(.124,-.056,.032,.029),(.211,-.043,.021,.022)],(.02,.023),off=-.03,glaze=True,pair=True)
    w("sneaker","toe","shoe",2.5,[(-.18,.044,.04,.034),(-.127,.059,.055,.046),(-.042,.045,.043,.049),(.029,.034,.033,.052),(.07,.022,.02,.039)],(.016,.016),pair=True)
    w("rubber-rand","toe","rubber",2.8,[(-.177,.012,.012,.035),(-.093,.012,.012,.05),(.026,.011,.011,.052),(.067,.016,.012,.039)],(.016,.015),pair=True,glaze=True)
    w("dropped-sleeve","upper-arm","hood",3,[(.001,0,.062,.058),(.067,-.003,.069,.061),(.161,.003,.057,.055),(.299,.001,.048,.045)],(.034,.024),pair=True)
    w("hoodie-forearm","forearm","hood",3.1,[(.001,0,.047,.044),(.068,.005,.056,.049),(.172,.004,.043,.04),(.24,0,.034,.033)],(.019,.016),pair=True)
    w("palms","hand","face",3.5,[(0,0,.033,.031),(.047,.006,.042,.034),(.091,.009,.038,.033),(.13,.004,.025,.024)],(.014,.022),pair=True)
    w("phone-case","hand-r","phone",8,[(.059,.028,.064,.006),(.069,.031,.073,.007),(.125,.03,.073,.007),(.133,.029,.064,.006)],(.003,.003),off=.021)
    w("screen-reserve","hand-r","glint",8.4,[(.072,.053,.023,.003),(.1,.045,.027,.003)],(.004,.006),off=.028,glaze=True)
    for n,pts in (("pocket-opening",[(-.076,-.099,-.064),(-.111,-.114,-.088),(-.145,-.101,-.096)]),("hood-string",[(.204,-.096,-.044),(.153,-.11,-.043),(.102,-.122,-.048)])):
        k.pencil(n,"torso",pts,8)
    for s in ("l","r"):
        k.pencil("shoe-tongue-"+s,"toe-"+s,[(-.11,.092,-.025),(-.086,.096,0),(-.067,.083,.026)],8)

def street(k):
    w=k.put
    w("sweatshirt","torso","hood",5,[(-.174,.002,.104,.14),(-.063,-.004,.119,.153),(.105,-.014,.12,.17),(.227,-.004,.094,.144)],(.033,.041))
    w("mulberry-pool","torso","plum",5.6,[(-.11,.054,.045,.052),(.003,.068,.052,.063),(.126,.052,.036,.053)],(.033,.036),off=-.082,glaze=True)
    w("hood","torso","hood",5.4,[(.134,.05,.068,.107),(.213,.049,.074,.111),(.248,.025,.061,.092)],(.038,.039))
    w("throat","neck","face",6,[(-.037,0,.058,.059),(.084,-.003,.056,.057)],(.02,.024))
    w("face","head","face",7,[(-.079,-.031,.057,.05),(-.018,-.024,.094,.076),(.067,-.003,.091,.08)],(.023,.032))
    w("mustard-cap","head","beanie",7.4,[(.055,-.007,.104,.086),(.095,0,.106,.086),(.129,.005,.083,.073)],(.013,.029))
    w("waist","pelvis","jeans",4,[(-.066,.006,.114,.146),(.064,0,.107,.141)],(.034,.036))
    w("blue-thigh","thigh","jeans",2,[(.013,-.002,.097,.083),(.175,-.001,.094,.081),(.393,.006,.064,.058)],(.039,.034),pair=True)
    w("blue-shin","shank","jeans",2,[(.003,0,.063,.057),(.132,-.016,.072,.061),(.379,-.001,.05,.05)],(.027,.032),pair=True)
    w("trainer","toe","shoe",2.4,[(-.163,.044,.045,.04),(-.052,.049,.048,.05),(.057,.027,.026,.046)],(.032,.029),pair=True)
    w("sleeve","upper-arm","hood",3,[(.012,0,.066,.059),(.13,.001,.061,.056),(.291,0,.049,.045)],(.041,.032),pair=True)
    w("cuff","forearm","hood",3,[(.008,0,.05,.047),(.095,.005,.053,.049),(.229,0,.037,.036)],(.026,.027),pair=True)
    w("hand","hand","face",3.5,[(.01,0,.035,.032),(.089,.006,.042,.035),(.12,.005,.028,.026)],(.019,.027),pair=True)
    w("phone","hand-r","phone",8,[(.065,.03,.067,.009),(.124,.03,.071,.009)],(.009,.009),off=.022)
    k.pencil("pocket","torso",[(-.079,-.098,-.067),(-.111,-.115,-.086),(-.15,-.103,-.096)],8)

def pavement(k):
    w=k.put
    w("hood-and-jersey","torso","hood",5,[(-.171,.002,.108,.142),(.087,-.009,.12,.17),(.217,.012,.109,.146)],(.043,.059))
    w("dark-flank","torso","plum",5.4,[(-.102,.045,.05,.057),(.097,.052,.052,.063)],(.057,.063),off=-.084,glaze=True)
    w("chin-neck","head","face",7,[(-.143,-.002,.053,.057),(-.046,-.024,.085,.07),(.056,-.008,.096,.08)],(.049,.039))
    w("cap","head","beanie",7.3,[(.059,-.005,.106,.086),(.11,.002,.095,.081)],(.016,.046))
    w("seat","pelvis","jeans",4,[(-.056,.003,.115,.148),(.061,0,.106,.141)],(.049,.04))
    w("upper-jeans","thigh","jeans",2,[(.021,0,.1,.086),(.2,.002,.09,.078),(.382,.006,.066,.059)],(.047,.045),pair=True)
    w("lower-jeans","shank","jeans",2,[(.018,-.003,.066,.06),(.13,-.014,.071,.062),(.365,0,.052,.05)],(.039,.044),pair=True)
    w("white-shoe","toe","shoe",2.3,[(-.145,.044,.046,.044),(.043,.034,.033,.051)],(.051,.043),pair=True)
    w("shoulder","upper-arm","hood",3,[(.024,0,.067,.06),(.278,0,.052,.048)],(.054,.046),pair=True)
    w("forearm-hand","forearm","hood",3,[(.026,0,.052,.048),(.21,.001,.039,.036),(.336,.006,.039,.035)],(.043,.047),pair=True)
    w("glass-touch","hand-r","phone",8,[(.065,.03,.063,.014),(.12,.03,.068,.013)],(.013,.013),off=.023)

def block(k):
    w=k.put
    w("leaning-coat","torso","hood",5,[(-.273,.004,.115,.146),(.076,-.007,.122,.17),(.202,.013,.105,.143)],(.083,.078))
    w("plum-drop","torso","plum",5.5,[(-.133,.043,.053,.06),(.054,.05,.055,.068)],(.074,.085),off=-.078,glaze=True)
    w("head-in-hat","head","beanie",7,[(-.11,-.016,.068,.063),(.018,-.014,.10,.079),(.083,-.005,.102,.086)],(.073,.075))
    w("upper-leg","thigh","jeans",2,[(.031,.001,.103,.089),(.36,.004,.07,.063)],(.079,.067),pair=True)
    w("lower-leg","shank","jeans",2,[(.038,-.007,.071,.064),(.339,0,.056,.055)],(.061,.07),pair=True)
    w("paper-shoe","toe","shoe",2.3,[(-.13,.043,.045,.046),(.032,.035,.036,.053)],(.063,.054),pair=True)
    w("upper-sleeve","upper-arm","hood",3,[(.032,0,.068,.061),(.252,0,.054,.05)],(.068,.073),pair=True)
    w("bent-cuff","forearm","hood",3,[(.043,.002,.053,.049),(.308,.004,.042,.038)],(.062,.076),pair=True)
    w("phone-mark","hand-r","phone",8,[(.074,.029,.056,.02),(.114,.032,.063,.019)],(.019,.019),off=.021)

WALL={
50:([(-.377,.004),(-.381,.911),(-.375,1.897),(-.109,1.905),(-.003,1.89),(-.001,.992),(-.006,.011)], [(-.597,.007),(-.601,.93),(-.594,1.895),(-.103,1.90),(.595,1.895),(.603,.833),(.598,.008)], [(-.38,-.595),(-.376,.012),(-.382,.596),(-.18,.6),(-.004,.595),(.001,-.043),(-.004,-.598)]),
100:([(-.379,.004),(-.376,1.893),(-.196,1.90),(-.003,1.893),(-.005,.009)],[(-.598,.005),(-.595,1.896),(.02,1.901),(.596,1.891),(.599,.009)],[(-.38,-.595),(-.377,.593),(-.16,.60),(-.003,.591),(-.003,-.596)]),
200:([(-.378,.003),(-.374,1.895),(-.004,1.89),(-.006,.008)],[(-.597,.004),(-.593,1.891),(.597,1.898),(.6,.006)],[(-.378,-.594),(-.375,.597),(-.003,.592),(-.001,-.596)]),
500:([(-.377,.005),(-.376,1.891),(-.004,1.896),(-.005,.011)],[(-.595,.006),(-.598,1.892),(.595,1.898),(.597,.009)],[(-.376,-.596),(-.379,.593),(-.005,.594),(-.002,-.596)])}
WORDS={
50:("A mustard watch cap tilts over the phone, and a plum wash pools against the masonry.","Eine senfgelbe Mütze neigt sich zum Handy. Eine pflaumenfarbene Lasur sammelt sich an der Mauer.","A hood fold and pocket lip stand proud of the sweatshirt.","Kapuzenfalte und Taschenkante heben sich aus dem Pullover.","Fine knit, brick joints and individual fingers stay in the paper.","Maschen, Mauerfugen und einzelne Finger bleiben dem Papier überlassen."),
100:("The phone is a slate stroke above the bent cuff.","Das Handy ist ein schiefergrauer Strich über dem gebeugten Bündchen.","The cap is one ochre wash. A pencil stroke marks the pocket.","Eine Ockerlasur bildet die Mütze. Ein Bleistiftstrich markiert die Tasche.","Cap ribs, glass reflection and sneaker seams are omitted.","Mützenrippen, Glasreflex und Schuhnähte entfallen."),
200:("An ochre cap crowns a leaning rose silhouette.","Eine ockerfarbene Mütze krönt die geneigte rosa Silhouette.","The hood merges into the shoulders. One grey dab locates the phone.","Die Kapuze verschmilzt mit den Schultern. Ein grauer Tupfer verortet das Handy.","Pocket, cuffs, collar and shoe shading disappear.","Tasche, Bündchen, Kragen und Schuhschatten entfallen."),
500:("A plum drop weights the wall side of the tilted torso.","Ein pflaumenfarbener Tropfen beschwert die Mauerseite des geneigten Rumpfs.","Head and cap share an ochre dab. Bent limbs retain their pivots.","Kopf und Mütze teilen sich einen Ockertupfer. Gebeugte Glieder behalten ihre Drehpunkte.","Hair, pocket, hood opening and hems disappear.","Haar, Tasche, Kapuzenöffnung und Säume entfallen.")}
board.CREATED="2026-12-01"
board.AUTHOR="Semio staffage aquarell modelling artist (Astra)"
for number,draw in ((50,detail),(100,street),(200,pavement),(500,block)):
    k=WashStudy("👤️humans/leaning-person",number,PAINT)
    draw(k)
    for view,ring in zip(ALL,WALL[number]):
        k.s._stroke(view,"masonry-edge","wall",ring,"neutral-tint-pale",.78,0,"ground",False,False,True,None)
    k.add(slab("masonry","wall","masonry","neutral-tint-pale",[.377,1.896,1.193],[-.19,.948,0],role="ground",tone=.83,round=.01))
    x={50:.023,100:.042,200:.071,500:.12}[number]
    for view,ring in zip(ALL,([(-.19,-.919),(.037,-.918),(.30,-.922),(.19,-.92-x),(-.13,-.92-x*.7)],[(-.22,-.92),(.007,-.918),(.21,-.924),(.11,-.92-x),(-.15,-.92-x*.8)],[(.036,-.1),(.26,-.17),(.32,-.09),(.22,-.039),(.06,-.061)])):
        k.s.ground(view,"blue-contact","toe-l",ring)
    words=WORDS[number]
    d={"essence":text(*words[:2]),"proportions":text("A 1.72 m leaning adult beside a 1.9 m masonry panel.","Ein 1,72 m grosser Erwachsener lehnt an einer 1,9 m hohen Mauerfläche."),"simplified":text(*words[2:4]),"omitted":text(*words[4:])}
    v=dict(d,essence=text("The washes pivot with the wall lean and phone call. "+words[0],"Die Lasuren folgen den Gelenken beim Anlehnen und Telefonieren. "+words[1]))
    k.write(d,v,text("Hand-painted study of a phone user leaning against masonry.","Handgemalte Studie eines Handynutzers an einer Mauer."))
