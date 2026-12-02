"""🎨 A plein-air painter at a beech tripod, mixing ultramarine and rose."""
import board
from c_kit import ALL, text
from wash_study import WashStudy

PAINT={
 "jacket":("tweed","neutral-tint-pale",.78), "charcoal":("tweed","neutral-tint",.48),
 "trouser":("wool-trouser","sap-green-pale",.78),"boot":("leather-shoe","sepia",.41),
 "face":("skin","burnt-sienna-pale",.82),"cap":("cap-tweed","yellow-ochre-pale",.84),
 "frame":("spectacle-frame","graphite",.38),"hair":("hair","paper",.92),
 "wood":("oiled-beech","burnt-sienna-pale",.8),"edge":("oiled-beech","burnt-sienna",.53),
 "canvas":("primed-canvas","paper",.95),"sky":("primed-canvas","ultramarine-pale",.78),
 "hill":("primed-canvas","sap-green",.54),"brush":("lacquered-brush","sepia",.38),
 "board":("palette-plywood","yellow-ochre-pale",.82),"rose":("palette-plywood","alizarin",.50),
 "blue":("palette-plywood","ultramarine",.48),
}
def studio(k):
    w=k.put
    w("front-beech-stile","easel-leg","wood",1,[(.014,0,.017,.019),(.53,.003,.018,.02),(1.32,-.002,.019,.019),(1.846,.002,.017,.018)],(.012,.017),pair=True)
    w("back-stay","easel-leg-back","wood",.8,[(.021,.014,.017,.021),(.53,.012,.02,.023),(1.24,.006,.02,.02),(1.835,.009,.017,.017)],(.01,.015))
    w("mast","easel-mast","wood",1.3,[(.011,0,.018,.025),(.52,.002,.02,.026),(1.17,-.001,.02,.025),(1.442,0,.018,.024)],(.009,.015))
    w("tie-bar","easel-brace","edge",1.5,[(.008,.001,.017,.019),(.235,.002,.017,.02),(.508,0,.016,.018)],(.008,.009))
    w("picture-tray","easel-tray","wood",2,[(.009,.006,.019,.036),(.203,.005,.021,.037),(.413,.004,.021,.035),(.574,.006,.019,.036)],(.01,.009))
    w("primed-panel","canvas","canvas",2.3,[(.005,0,.011,.245),(.024,.001,.012,.251),(.296,-.001,.012,.249),(.58,.002,.011,.25),(.595,.001,.011,.245)],(.005,.006))
    w("wet-sky","canvas","sky",2.6,[(.283,.014,.006,.156),(.346,.016,.007,.201),(.444,.014,.007,.19),(.498,.013,.005,.114)],(.024,.025),off=.006,glaze=True)
    w("hillside","canvas","hill",2.7,[(.144,.015,.006,.103),(.196,.017,.008,.163),(.249,.016,.007,.175),(.285,.016,.006,.106)],(.018,.02),off=-.022,glaze=True)
    w("mixing-board","palette","board",7,[(0,0,.009,.073),(.069,.001,.009,.126),(.148,0,.009,.141),(.233,-.001,.009,.126),(.317,0,.008,.082)],(.034,.039))
    w("rose-pigment","palette","rose",7.3,[(.215,.012,.009,.027),(.242,.013,.009,.031)],(.019,.019),off=-.064,glaze=True)
    w("blue-pigment","palette","blue",7.3,[(.179,.012,.008,.026),(.203,.014,.009,.028)],(.017,.018),off=.064,glaze=True)
    w("brush-handle","brush","brush",8,[(.004,0,.005,.005),(.107,.001,.006,.006),(.234,0,.005,.005)],(.004,.006))
    w("flat-bristles","brush","wood",8.2,[(.234,0,.007,.009),(.269,0,.008,.012),(.293,0,.005,.011)],(.004,.005))
    w("tweed-skirt","pelvis","jacket",4,[(-.126,.008,.113,.148),(-.052,.005,.123,.155),(.053,.002,.111,.144)],(.018,.025))
    w("tweed-waist","torso","jacket",4.4,[(-.025,.003,.108,.14),(.068,-.002,.114,.145),(.151,-.006,.115,.149)],(.016,.023))
    w("tweed-chest","chest","jacket",5,[(-.018,0,.115,.15),(.073,-.006,.117,.161),(.167,-.013,.11,.165),(.219,-.009,.085,.141)],(.018,.032))
    w("charcoal-pool","chest","charcoal",5.5,[(.002,.054,.034,.045),(.073,.066,.046,.054),(.159,.044,.038,.051)],(.021,.029),off=-.086,glaze=True)
    w("neck","neck","face",6,[(-.03,0,.053,.054),(.074,-.005,.051,.054)],(.014,.017))
    w("portrait","head","face",6.4,[(-.066,-.03,.049,.043),(-.012,-.023,.085,.067),(.062,-.01,.094,.077),(.102,.001,.082,.071)],(.016,.02))
    w("silver-at-temple","head","hair",6.7,[(.017,.043,.039,.028),(.082,.036,.051,.034)],(.019,.019),off=-.048)
    w("flat-cap","head","cap",7,[(.078,-.028,.116,.085),(.095,-.017,.114,.087),(.116,-.005,.092,.081),(.13,.002,.068,.064)],(.008,.013))
    w("trouser","thigh","trouser",2,[(.003,0,.091,.084),(.094,-.003,.094,.084),(.239,.003,.084,.073),(.383,.003,.065,.06)],(.027,.024),pair=True)
    w("folded-shin","shank","trouser",2,[(-.005,0,.065,.059),(.112,-.013,.071,.061),(.219,-.013,.06,.053),(.375,.002,.048,.048)],(.021,.021),pair=True)
    w("lace-up","toe","boot",2.3,[(-.19,.049,.042,.034),(-.14,.059,.054,.043),(-.062,.044,.044,.047),(.027,.031,.03,.046),(.054,.021,.019,.034)],(.015,.014),pair=True)
    w("jacket-sleeve","arm","jacket",3,[(.002,0,.065,.057),(.084,.002,.069,.061),(.163,.003,.057,.052),(.291,0,.047,.044)],(.031,.024),pair=True)
    w("tweed-cuff","forearm","jacket",3.3,[(0,0,.047,.044),(.068,.004,.053,.048),(.162,.002,.044,.041),(.223,0,.037,.036)],(.021,.014),pair=True)
    w("working-hand","hand","face",6.7,[(.002,0,.032,.03),(.052,.006,.04,.034),(.091,.008,.034,.03),(.125,.003,.022,.021)],(.014,.018),pair=True)
    k.pencil("spectacle-arm","head",[(.039,-.085,-.055),(.045,-.045,-.074),(.044,.018,-.077)],8,material="spectacle-frame",radius=.004)
    k.pencil("lapel","chest",[(.19,-.084,-.074),(.136,-.105,-.051),(.063,-.118,-.024)],8)
    k.pencil("brush-mark","canvas",[(.218,.026,-.075),(.243,.026,-.043),(.251,.025,-.012)],8)

def open_air(k):
    w=k.put
    w("beech-rails","easel-leg","wood",1,[(.018,0,.019,.02),(.85,.002,.02,.02),(1.839,.001,.02,.019)],(.017,.023),pair=True)
    w("rear-stay","easel-leg-back","wood",.8,[(.023,.013,.019,.022),(.95,.008,.022,.023),(1.827,.01,.019,.019)],(.016,.023))
    w("upright","easel-mast","wood",1.3,[(.017,0,.02,.025),(.72,.001,.021,.028),(1.435,0,.02,.025)],(.014,.022))
    w("brace","easel-brace","edge",1.5,[(.013,0,.019,.019),(.5,0,.02,.019)],(.011,.015))
    w("shelf","easel-tray","wood",2,[(.013,.005,.022,.039),(.283,.004,.024,.038),(.565,.005,.022,.036)],(.015,.015))
    w("canvas","canvas","canvas",2.3,[(.009,0,.013,.243),(.082,.001,.014,.25),(.503,-.001,.014,.251),(.589,.001,.013,.244)],(.009,.012))
    w("landscape-wash","canvas","sky",2.6,[(.209,.017,.008,.138),(.302,.019,.008,.199),(.441,.017,.007,.174)],(.036,.054),glaze=True)
    w("wooden-palette","palette","board",7,[(.013,0,.011,.081),(.121,.001,.012,.137),(.23,0,.011,.13),(.308,0,.01,.09)],(.043,.047))
    w("pool-on-palette","palette","blue",7.3,[(.188,.013,.011,.033),(.229,.014,.012,.036)],(.024,.025),off=.051,glaze=True)
    w("brush","brush","brush",8,[(.009,0,.009,.009),(.149,0,.008,.008),(.28,0,.011,.012)],(.007,.017))
    w("jacket-tail","pelvis","jacket",4,[(-.11,.006,.119,.152),(.041,.002,.118,.145)],(.037,.037))
    w("tweed","chest","jacket",5,[(-.193,.003,.11,.139),(-.066,-.002,.115,.147),(.094,-.009,.118,.165),(.211,-.008,.09,.143)],(.03,.04))
    w("tweed-pool","chest","charcoal",5.5,[(-.101,.051,.043,.052),(.019,.064,.048,.055),(.13,.051,.038,.052)],(.034,.041),off=-.083,glaze=True)
    w("face-neck","head","face",6.5,[(-.119,-.003,.05,.054),(-.029,-.021,.083,.068),(.078,-.005,.092,.076)],(.039,.035))
    w("peaked-cap","head","cap",7,[(.08,-.027,.118,.086),(.105,-.01,.105,.085),(.12,.002,.079,.068)],(.013,.023))
    w("wool-leg","thigh","trouser",2,[(.015,0,.094,.084),(.162,0,.09,.079),(.372,.004,.069,.061)],(.037,.035),pair=True)
    w("trouser-cuff","shank","trouser",2,[(.006,0,.066,.061),(.13,-.012,.07,.06),(.361,.001,.051,.05)],(.029,.033),pair=True)
    w("brown-shoe","toe","boot",2.3,[(-.174,.047,.047,.04),(-.063,.05,.049,.048),(.042,.027,.026,.043)],(.03,.026),pair=True)
    w("upper-sleeve","arm","jacket",3,[(.015,0,.067,.06),(.119,.001,.063,.057),(.28,0,.05,.046)],(.041,.038),pair=True)
    w("forearm","forearm","jacket",3.2,[(.011,0,.05,.046),(.094,.004,.052,.048),(.211,0,.04,.037)],(.028,.03),pair=True)
    w("painter-hand","hand","face",6.8,[(.012,0,.036,.032),(.077,.006,.039,.034),(.115,.004,.027,.025)],(.021,.026),pair=True)
    k.pencil("spectacles","head",[(.042,-.085,-.054),(.049,-.041,-.077),(.047,.017,-.077)],8)

def landscape(k):
    w=k.put
    w("a-frame","easel-leg","wood",1,[(.031,0,.025,.023),(.91,.001,.026,.025),(1.827,0,.024,.023)],(.03,.036),pair=True)
    w("kickstand","easel-leg-back","wood",.8,[(.039,.014,.024,.025),(1.81,.008,.024,.023)],(.027,.038))
    w("mast","easel-mast","wood",1,[(.029,0,.025,.03),(1.419,0,.024,.028)],(.027,.04))
    w("rest","easel-tray","edge",2,[(.024,.005,.028,.04),(.551,.005,.028,.039)],(.026,.029))
    w("paper","canvas","canvas",2.3,[(.019,0,.017,.245),(.302,.001,.018,.25),(.577,0,.016,.245)],(.019,.024))
    w("wet-sky","canvas","sky",2.6,[(.222,.02,.011,.15),(.413,.021,.01,.17)],(.053,.073),glaze=True)
    w("palette","palette","board",7,[(.033,0,.016,.093),(.164,.001,.017,.141),(.288,0,.016,.103)],(.062,.066))
    w("brushstroke","brush","brush",8,[(.025,0,.014,.014),(.263,0,.015,.016)],(.024,.035))
    w("tweed-coat","chest","jacket",5,[(-.301,.006,.12,.153),(-.14,.002,.112,.14),(.077,-.009,.12,.166),(.202,-.008,.095,.145)],(.053,.051))
    w("charcoal-corner","chest","charcoal",5.5,[(-.12,.052,.046,.058),(.091,.053,.049,.062)],(.059,.069),off=-.08,glaze=True)
    w("portrait","head","face",6.4,[(-.108,-.004,.055,.057),(-.014,-.02,.089,.073),(.067,-.007,.09,.077)],(.046,.044))
    w("cap","head","cap",7,[(.083,-.026,.117,.088),(.112,-.003,.091,.08)],(.016,.032))
    w("thigh","thigh","trouser",2,[(.023,0,.097,.085),(.354,.003,.072,.064)],(.052,.052),pair=True)
    w("shin","shank","trouser",2,[(.019,-.002,.069,.062),(.13,-.012,.071,.061),(.342,.001,.054,.052)],(.042,.053),pair=True)
    w("shoes","toe","boot",2.3,[(-.155,.046,.047,.045),(.028,.032,.031,.046)],(.05,.042),pair=True)
    w("sleeves","arm","jacket",3,[(.025,0,.069,.063),(.265,.001,.053,.049)],(.053,.052),pair=True)
    w("mixing-arm","forearm","jacket",6,[(.021,0,.053,.049),(.199,.001,.041,.039),(.319,.006,.036,.033)],(.04,.053),pair=True)

def horizon(k):
    w=k.put
    w("tripod-front","easel-leg","wood",1,[(.041,0,.03,.027),(1.809,0,.028,.026)],(.039,.052),pair=True)
    w("tripod-back","easel-leg-back","wood",.8,[(.048,.013,.029,.03),(1.79,.009,.029,.026)],(.035,.058))
    w("mast-tip","easel-mast","wood",1,[(.072,0,.031,.034),(1.398,0,.03,.033)],(.068,.065))
    w("panel","canvas","canvas",2.3,[(.031,0,.023,.24),(.3,.001,.022,.25),(.559,0,.022,.24)],(.031,.044))
    w("blue-landscape","canvas","sky",2.6,[(.244,.022,.015,.14),(.375,.022,.014,.159)],(.07,.09),glaze=True)
    w("palette-dab","palette","board",7,[(.05,0,.02,.101),(.162,0,.02,.137),(.269,0,.019,.108)],(.079,.087))
    w("brush-dash","brush","brush",8,[(.039,0,.019,.017),(.24,0,.019,.019)],(.036,.06))
    w("figure","chest","jacket",5,[(-.278,.005,.123,.153),(.068,-.006,.123,.166),(.186,-.004,.098,.145)],(.084,.076))
    w("pigment-drop","chest","charcoal",5.5,[(-.141,.044,.054,.062),(.057,.05,.053,.066)],(.079,.09),off=-.077,glaze=True)
    w("capped-head","head","cap",7,[(-.087,-.01,.065,.062),(.047,-.019,.107,.081),(.097,-.011,.10,.08)],(.069,.05))
    w("upper-leg","thigh","trouser",2,[(.039,0,.099,.088),(.329,.003,.075,.066)],(.079,.079),pair=True)
    w("lower-leg","shank","trouser",2,[(.039,-.005,.072,.063),(.317,.001,.058,.054)],(.065,.078),pair=True)
    w("shoe-mark","toe","boot",2.3,[(-.137,.044,.046,.046),(.014,.036,.036,.049)],(.066,.055),pair=True)
    w("upper-arm","arm","jacket",3,[(.041,0,.07,.064),(.242,0,.055,.051)],(.072,.075),pair=True)
    w("brush-arm","forearm","jacket",6,[(.037,0,.057,.051),(.298,.005,.041,.037)],(.061,.08),pair=True)

WORDS={
50:("A flat-capped painter holds a rose-and-blue palette before a green hill and wet sky.","Ein Maler mit Schiebermütze hält eine Palette mit Rosa und Blau vor einen grünen Hügel und nassen Himmel.","A charcoal wash turns the tweed. The brush has a dark shaft and pale bristles.","Eine graue Lasur rundet den Tweed. Der Pinsel hat einen dunklen Stiel und helle Borsten.","Individual hairs, wood grain and screws remain in the paper.","Einzelne Haare, Holzmaserung und Schrauben bleiben dem Papier überlassen."),
100:("The beech A-frame carries a pale canvas with one blue landscape wash.","Die Buchenstaffelei trägt eine helle Leinwand mit einer blauen Landschaftslasur.","One blue paint load marks the palette. The cap keeps its projecting peak.","Ein blauer Farbklecks zeichnet die Palette. Die Mütze behält ihren vorspringenden Schirm.","The separate brush ferrule, hillside and lapel disappear.","Eigene Pinselzwinge, Hügel und Revers entfallen."),
200:("An open tripod stands above the held palette and stooped painter.","Ein offenes Dreibein ragt über die gehaltene Palette und den gebeugten Maler.","The coat becomes one wash. The tray stays as a darker wooden stroke.","Der Mantel wird zu einer Lasur. Die Ablage bleibt als dunkler Holzstrich.","Spectacles, brace, bristles and pigment dots disappear.","Brille, Querstrebe, Borsten und Farbpunkte entfallen."),
500:("A pale rectangle and three sienna marks identify the painter's easel.","Ein helles Rechteck und drei Sienastriche kennzeichnen die Staffelei.","Canvas and tray read as one mass. The flat cap becomes the top of the head dab.","Leinwand und Ablage bilden eine Masse. Die Schiebermütze bildet die Spitze des Kopftupfers.","Facial strokes, panels, pockets and separate paint wells disappear.","Gesichtslinien, Füllungen, Taschen und einzelne Farbnäpfe entfallen.")}
board.CREATED="2026-12-01"
board.AUTHOR="Semio staffage aquarell modelling artist (Astra)"
for number,draw in ((50,studio),(100,open_air),(200,landscape),(500,horizon)):
    k=WashStudy("👤️humans/painter-at-easel",number,PAINT)
    draw(k)
    x={50:.023,100:.043,200:.08,500:.14}[number]
    for view,ring in zip(ALL,([(-.18,-.012),(.11,-.014),(.56,-.014),(1.46,-.012),(1.36,-.015-x),(.32,-.016-x*.53),(-.08,-.012-x*.83)],[(-.36,-.012),(-.08,-.013),(.4,-.014),(.24,-.014-x),(-.25,-.014-x*.75)],[(.08,-.16),(.57,-.32),(1.18,-.13),(1.51,-.04),(1.3,.045),(.62,-.13),(.23,-.078)])):
        k.s.ground(view,"ground-pool","easel",ring)
    words=WORDS[number]
    d={"essence":text(*words[:2]),"proportions":text("The 1.65 m painter faces a 1.86 m easel and a 50 × 60 cm canvas.","Der 1,65 m grosse Maler steht vor einer 1,86 m hohen Staffelei mit einer 50 × 60 cm grossen Leinwand."),"simplified":text(*words[2:4]),"omitted":text(*words[4:])}
    v=dict(d,essence=text("Palette and brush turn in the painter's hands. "+words[0],"Palette und Pinsel drehen sich in den Händen des Malers. "+words[1]))
    k.write(d,v,text("Hand-painted outdoor painting study with a beech tripod and a small two-colour landscape.","Handgemalte Freilichtstudie mit Buchendreibein und einer kleinen zweifarbigen Landschaft."))
