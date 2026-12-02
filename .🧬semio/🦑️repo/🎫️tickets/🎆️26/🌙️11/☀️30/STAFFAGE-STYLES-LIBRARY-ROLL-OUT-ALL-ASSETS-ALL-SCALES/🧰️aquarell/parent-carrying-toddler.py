"""🧤 A winter-clad parent cradling a small child in a saffron snowsuit."""
import board
from c_kit import ALL, text
from wash_study import WashStudy

PAINT={
 "coat":("wool","sap-green-pale",.79),"shadow":("wool","sap-green",.49),
 "jeans":("denim","ultramarine-pale",.77),"boot":("leather","sepia",.41),
 "face":("skin","burnt-sienna-pale",.82),"cheek":("skin","burnt-sienna",.53),
 "cap":("knit-hat","alizarin-pale",.80),"rib":("knit-hat","alizarin",.48),
 "glove":("leather-glove","neutral-tint",.49),"suit":("padded-suit","yellow-ochre-pale",.86),
 "quilt":("padded-suit","yellow-ochre",.65),"gum":("rubber","ultramarine",.52),
}
def portrait(k):
    w=k.put
    w("coat-tail","pelvis","coat",4,[(-.19,.018,.116,.163),(-.132,.003,.13,.169),(-.03,.003,.126,.159),(.084,.002,.112,.147)],(.018,.021))
    w("fitted-waist","lumbar","coat",4.2,[(-.024,.004,.113,.145),(.042,-.004,.11,.14),(.132,-.003,.115,.149),(.178,-.002,.117,.154)],(.017,.016))
    w("greatcoat","thorax","coat",5,[(-.014,.003,.116,.151),(.082,-.006,.121,.159),(.179,-.014,.114,.169),(.238,-.011,.092,.146)],(.022,.035))
    w("bottle-green-wash","thorax","shadow",5.5,[(.006,.061,.034,.052),(.087,.071,.043,.058),(.174,.048,.041,.063)],(.02,.037),off=-.086,glaze=True)
    w("scarf","thorax","cap",5.8,[(.208,-.008,.097,.104),(.235,-.011,.103,.101),(.274,-.006,.083,.086)],(.018,.018))
    w("throat","neck","face",6,[(-.02,0,.052,.054),(.077,-.002,.05,.053)],(.016,.017))
    w("parent-face","head","face",7,[(-.061,-.027,.049,.047),(-.011,-.023,.085,.071),(.064,-.006,.093,.076),(.105,.002,.082,.07)],(.018,.022))
    w("parent-beanie","head","cap",7.5,[(.075,-.002,.099,.081),(.104,.004,.099,.082),(.137,.008,.084,.071),(.153,.012,.06,.053)],(.007,.014))
    w("hat-turnup","head","rib",7.8,[(.066,-.004,.099,.081),(.086,-.002,.102,.084)],(.006,.006),glaze=True)
    w("upper-jeans","thigh","jeans",2,[(.024,-.002,.091,.083),(.143,.002,.092,.079),(.29,.006,.072,.062),(.385,.004,.062,.054)],(.034,.024),pair=True)
    w("shin-denim","shank","jeans",2,[(-.008,0,.058,.053),(.103,-.015,.071,.061),(.233,-.016,.057,.05),(.39,0,.045,.045)],(.017,.023),pair=True)
    w("boot-shaft","shank","boot",2.4,[(.299,.002,.053,.052),(.365,.003,.05,.049),(.406,.005,.046,.048)],(.009,.013),pair=True)
    w("ankle-boot","toe","boot",2.4,[(-.18,.047,.044,.038),(-.12,.061,.059,.046),(-.045,.043,.044,.05),(.035,.032,.031,.048),(.069,.022,.021,.036)],(.014,.014),pair=True)
    w("wool-sleeve","upper-arm","coat",3,[(.004,0,.065,.063),(.077,.002,.07,.063),(.182,.004,.058,.054),(.30,0,.049,.047)],(.031,.024),pair=True)
    w("coat-cuff","forearm","coat",3.3,[(.002,0,.049,.047),(.078,.005,.055,.05),(.161,.002,.047,.043),(.235,.001,.04,.039)],(.021,.017),pair=True)
    w("supporting-glove","hand","glove",6.2,[(.002,0,.035,.034),(.064,.002,.043,.036),(.111,.008,.04,.033),(.151,.003,.027,.025)],(.014,.019),pair=True)
    w("snow-bunting","toddler-torso","suit",7,[(-.068,.003,.075,.09),(.005,.007,.1,.107),(.098,-.001,.09,.101),(.197,-.01,.087,.097),(.242,-.008,.075,.087)],(.021,.027))
    w("quilt-pool","toddler-torso","quilt",7.4,[(-.027,.047,.031,.042),(.062,.059,.039,.043),(.159,.044,.033,.039)],(.02,.026),off=-.055,glaze=True)
    w("child-neck","toddler-neck","face",7.4,[(-.029,0,.044,.046),(.044,-.001,.044,.045)],(.012,.012))
    w("child-face","toddler-head","face",8,[(-.018,-.012,.051,.056),(.024,-.021,.078,.073),(.076,-.013,.087,.081),(.138,-.001,.076,.073)],(.016,.016))
    w("child-cheek","toddler-head","cheek",8.2,[(.022,-.041,.023,.02),(.051,-.045,.028,.023)],(.01,.012),off=-.054,glaze=True)
    w("child-bonnet","toddler-head","cap",8.5,[(.104,.001,.09,.082),(.141,.003,.087,.078),(.171,.003,.069,.061)],(.011,.013))
    w("bobble","toddler-head","rib",8.7,[(.184,.011,.029,.03),(.198,.013,.024,.024)],(.014,.014))
    w("child-upper-sleeve","toddler-arm","suit",7,[(.004,0,.049,.045),(.049,.002,.05,.047),(.12,0,.041,.041)],(.021,.019),pair=True)
    w("child-lower-sleeve","toddler-forearm","suit",7.2,[(0,0,.039,.038),(.044,.002,.041,.039),(.098,0,.033,.031)],(.015,.014),pair=True)
    w("child-mitts","toddler-hand","cap",7.4,[(.004,0,.03,.027),(.035,.002,.035,.03),(.058,.002,.025,.023)],(.012,.016),pair=True)
    w("child-thigh","toddler-thigh","suit",6.8,[(.001,0,.057,.054),(.061,-.003,.064,.06),(.15,0,.049,.047)],(.022,.023),pair=True)
    w("child-shin","toddler-shank","suit",6.8,[(.006,0,.05,.047),(.066,-.005,.051,.047),(.148,0,.04,.038)],(.018,.018),pair=True)
    w("wellingtons","toddler-foot","gum",7.1,[(-.029,.008,.032,.031),(.009,.008,.04,.034),(.072,.002,.039,.038),(.111,.001,.023,.03)],(.014,.012),pair=True)
    k.pencil("lapel","thorax",[(.204,-.081,-.076),(.147,-.103,-.05),(.084,-.127,-.026)],8.9)
    k.pencil("quilt-stitch","toddler-torso",[(.079,-.069,-.064),(.071,-.091,.002),(.082,-.071,.061)],9)
    k.pencil("child-cap-seam","toddler-head",[(.119,-.064,-.05),(.14,-.078,-.027),(.16,-.062,-.018)],9)

def family(k):
    w=k.put
    w("skirt","pelvis","coat",4,[(-.179,.011,.121,.164),(-.07,.004,.129,.165),(.072,.001,.113,.148)],(.029,.033))
    w("coat","thorax","coat",5,[(-.20,.003,.11,.143),(-.04,-.003,.119,.15),(.13,-.011,.121,.17),(.221,-.007,.095,.147)],(.034,.047))
    w("pine-wash","thorax","shadow",5.4,[(-.142,.052,.044,.05),(.012,.066,.049,.057),(.146,.051,.039,.055)],(.03,.039),off=-.083,glaze=True)
    w("scarf","thorax","cap",5.7,[(.214,-.008,.103,.105),(.262,-.008,.087,.091)],(.024,.024))
    w("head-neck","head","face",7,[(-.124,0,.048,.052),(-.036,-.02,.083,.069),(.068,-.006,.094,.079)],(.029,.038))
    w("rose-hat","head","cap",7.4,[(.077,-.003,.101,.082),(.129,.005,.091,.077)],(.014,.037))
    w("jean-thigh","thigh","jeans",2,[(.016,0,.095,.084),(.196,.004,.087,.073),(.379,.004,.065,.057)],(.038,.03),pair=True)
    w("jean-shin","shank","jeans",2,[(.004,0,.062,.056),(.134,-.014,.07,.059),(.384,.001,.049,.046)],(.024,.029),pair=True)
    w("leather-boot","toe","boot",2.3,[(-.166,.047,.047,.043),(-.069,.055,.053,.049),(.057,.027,.027,.045)],(.029,.026),pair=True)
    w("wide-sleeve","upper-arm","coat",3,[(.015,0,.069,.064),(.116,.002,.065,.059),(.294,0,.051,.047)],(.041,.032),pair=True)
    w("bent-cuff","forearm","coat",3,[(.009,0,.051,.048),(.081,.005,.055,.05),(.225,0,.041,.038)],(.029,.028),pair=True)
    w("gloves","hand","glove",6.2,[(.013,0,.037,.034),(.084,.005,.044,.038),(.141,.005,.031,.026)],(.023,.026),pair=True)
    w("child-quilting","toddler-torso","suit",7,[(-.055,.006,.088,.097),(.027,.003,.10,.107),(.169,-.008,.09,.10),(.234,-.007,.075,.084)],(.034,.036))
    w("ochre-glaze","toddler-torso","quilt",7.5,[(-.016,.046,.034,.043),(.138,.049,.039,.047)],(.031,.042),off=-.054,glaze=True)
    w("child-head","toddler-head","face",8,[(-.048,-.002,.048,.053),(.038,-.019,.083,.077),(.13,-.004,.082,.076)],(.024,.026))
    w("child-cap","toddler-head","cap",8.5,[(.107,.002,.09,.084),(.164,.004,.073,.064)],(.014,.023))
    w("pompom","toddler-head","rib",8.7,[(.184,.012,.031,.031),(.197,.013,.025,.026)],(.012,.015))
    w("padded-arm","toddler-arm","suit",7,[(.013,0,.05,.047),(.111,0,.044,.041)],(.03,.025),pair=True)
    w("mitten-sleeve","toddler-forearm","cap",7.3,[(.009,0,.041,.039),(.084,0,.034,.032),(.15,.002,.031,.029)],(.022,.024),pair=True)
    w("padded-thigh","toddler-thigh","suit",6.8,[(.012,0,.061,.056),(.075,-.002,.062,.058),(.149,0,.05,.047)],(.028,.03),pair=True)
    w("padded-shin","toddler-shank","suit",6.8,[(.013,0,.052,.048),(.138,0,.043,.041)],(.025,.034),pair=True)
    w("child-boots","toddler-foot","gum",7.2,[(-.017,.008,.038,.033),(.6e-1,.003,.04,.039),(.099,.002,.027,.031)],(.023,.022),pair=True)
    k.pencil("coat-opening","thorax",[(.19,-.092,-.041),(.12,-.119,-.024),(.031,-.121,-.014)],9)

def crossing(k):
    w=k.put
    w("long-coat","thorax","coat",5,[(-.407,.009,.124,.165),(-.226,.002,.112,.145),(.096,-.009,.12,.166),(.216,-.008,.098,.15)],(.048,.053))
    w("deep-coat","thorax","shadow",5.4,[(-.245,.052,.047,.058),(.097,.058,.049,.064)],(.053,.065),off=-.085,glaze=True)
    w("parent-face","head","face",7,[(-.109,-.006,.052,.057),(.017,-.02,.091,.076),(.071,-.006,.092,.078)],(.048,.034))
    w("knit-hat","head","cap",7.4,[(.082,-.002,.103,.083),(.12,.004,.095,.079)],(.021,.045))
    w("thigh","thigh","jeans",2,[(.024,0,.097,.086),(.362,.005,.069,.061)],(.05,.049),pair=True)
    w("calf","shank","jeans",2,[(.019,-.003,.066,.059),(.13,-.013,.071,.061),(.363,0,.051,.048)],(.038,.047),pair=True)
    w("boot","toe","boot",2.4,[(-.143,.047,.048,.044),(.045,.033,.033,.049)],(.051,.039),pair=True)
    w("upper-arm","upper-arm","coat",3,[(.025,0,.071,.063),(.279,0,.053,.049)],(.054,.045),pair=True)
    w("carrying-arm","forearm","coat",6,[(.024,.001,.054,.049),(.218,0,.042,.04),(.364,.005,.039,.034)],(.043,.047),pair=True)
    w("snowsuit","toddler-torso","suit",7,[(-.041,.004,.092,.1),(.083,-.002,.099,.103),(.225,-.006,.079,.089)],(.05,.048))
    w("child-cheeks","toddler-head","face",8,[(-.039,-.005,.056,.059),(.049,-.017,.087,.079),(.11,-.006,.083,.078)],(.04,.04))
    w("child-bobble-hat","toddler-head","cap",8.4,[(.112,0,.091,.084),(.15,.004,.078,.069),(.191,.01,.031,.032)],(.02,.019))
    w("child-upper-arm","toddler-arm","suit",7,[(.019,0,.053,.047),(.104,0,.046,.043)],(.039,.032),pair=True)
    w("child-mitts","toddler-forearm","cap",7.2,[(.021,0,.043,.04),(.134,.002,.034,.032)],(.036,.039),pair=True)
    w("child-thigh","toddler-thigh","suit",6.8,[(.023,0,.063,.059),(.138,0,.054,.05)],(.041,.041),pair=True)
    w("child-shin","toddler-shank","suit",6.8,[(.022,-.002,.055,.051),(.126,0,.045,.043)],(.037,.045),pair=True)
    w("gumboots","toddler-foot","gum",7.1,[(-.006,.007,.04,.035),(.086,.003,.034,.036)],(.037,.036),pair=True)

def distant(k):
    w=k.put
    w("parent","thorax","coat",5,[(-.385,.006,.127,.164),(.067,-.007,.122,.167),(.199,-.005,.101,.149)],(.081,.075))
    w("one-drop","thorax","shadow",5.6,[(-.216,.043,.054,.061),(.059,.053,.055,.067)],(.081,.086),off=-.08,glaze=True)
    w("parent-head","head","cap",7,[(-.091,-.008,.061,.062),(.013,-.012,.095,.079),(.092,-.002,.098,.082)],(.064,.075))
    w("stride","thigh","jeans",2,[(.042,0,.099,.088),(.337,.004,.073,.064)],(.08,.074),pair=True)
    w("shin","shank","jeans",2,[(.041,-.006,.07,.063),(.339,0,.055,.052)],(.063,.075),pair=True)
    w("boots","toe","boot",2.4,[(-.128,.045,.046,.046),(.031,.036,.037,.051)],(.069,.055),pair=True)
    w("shoulder","upper-arm","coat",3,[(.04,0,.071,.064),(.25,0,.056,.05)],(.073,.073),pair=True)
    w("cradle","forearm","coat",6,[(.043,.001,.056,.05),(.338,.004,.043,.038)],(.062,.077),pair=True)
    w("small-suit","toddler-torso","suit",7,[(-.02,.003,.096,.105),(.19,-.006,.089,.096)],(.071,.077))
    w("small-head","toddler-head","cap",8,[(.001,-.012,.075,.071),(.09,-.006,.089,.08),(.153,.005,.07,.065)],(.069,.06))
    w("child-arms","toddler-arm","suit",7,[(.034,0,.054,.048),(.107,0,.046,.044)],(.05,.039),pair=True)
    w("child-cuffs","toddler-forearm","cap",7.3,[(.031,0,.046,.041),(.119,.002,.037,.034)],(.047,.054),pair=True)
    w("child-legs","toddler-thigh","suit",6.8,[(.036,0,.063,.06),(.12,0,.057,.052)],(.055,.058),pair=True)
    w("child-shins","toddler-shank","suit",6.8,[(.035,-.001,.056,.051),(.10,0,.049,.046)],(.049,.071),pair=True)
    w("blue-boots","toddler-foot","gum",7.2,[(.006,.006,.042,.037),(.069,.004,.038,.039)],(.05,.055),pair=True)

WORDS={
50:("A green wool coat cradles a saffron snowsuit. The child's blue boots hang below the supporting glove.","Ein grüner Wollmantel umfasst einen safranfarbenen Schneeanzug. Die blauen Stiefel des Kindes hängen unter dem stützenden Handschuh.","The scarf wraps the collar. A rose bobble and a cheek glaze distinguish the child's face.","Der Schal umschliesst den Kragen. Rosa Bommel und Wangenlasur kennzeichnen das Kindergesicht.","Individual fingers, knit stitches and fasteners dissolve in the washes.","Einzelne Finger, Maschen und Verschlüsse gehen in den Lasuren auf."),
100:("The two rose hats sit at different heights over the shared green silhouette.","Zwei rosafarbene Mützen sitzen auf unterschiedlichen Höhen über der gemeinsamen grünen Silhouette.","The child's sleeves end in mitten strokes. The dark pool defines the adult's far side.","Die Kinderärmel enden als Fäustlinge. Ein dunkler Farbpool zeichnet die abgewandte Mantelseite.","The hat rib, cheek blush and boot shafts disappear.","Mützenrippen, Wangenrot und Stiefelschäfte entfallen."),
200:("An ochre padded form sits across the adult's supporting arm.","Eine gepolsterte Ockerform sitzt quer auf dem tragenden Arm.","The parent wears one long coat wash. The child's hat and bobble form a taper.","Der Elternteil trägt einen langen Mantelstrich. Kindermütze und Bommel laufen in einem Tupfer aus.","Scarf, cuffs, pocket and stitched quilt lines disappear.","Schal, Bündchen, Tasche und Steppnähte entfallen."),
500:("A small warm bundle hangs against a much taller green stroke.","Ein kleines warmes Bündel ruht an einem wesentlich höheren grünen Strich.","Each head and hat becomes a single dab. Knees remain jointed on both figures.","Kopf und Mütze verschmelzen jeweils zu einem Tupfer. Beide Figuren behalten bewegliche Knie.","Separate mittens, bobble, scarf and cheek lights disappear.","Einzelne Fäustlinge, Bommel, Schal und Wangenlichter entfallen.")}
board.CREATED="2026-12-01"
board.AUTHOR="Semio staffage aquarell modelling artist (Astra)"
for number,draw in ((50,portrait),(100,family),(200,crossing),(500,distant)):
    k=WashStudy("👤️humans/parent-carrying-toddler",number,PAINT)
    draw(k)
    x={50:.026,100:.047,200:.8e-1,500:.13}[number]
    for view,ring in zip(ALL,([(-.18,-.909),(.035,-.905),(.32,-.911),(.19,-.906-x),(-.11,-.906-x*.72)],[(-.24,-.91),(.04,-.905),(.21,-.911),(.11,-.906-x),(-.17,-.906-x*.76)],[(.016,-.146),(.23,-.224),(.36,-.143),(.24,-.077),(.08,-.09)])):
        k.s.ground(view,"blue-contact","toe-r",ring)
    words=WORDS[number]
    d={"essence":text(*words[:2]),"proportions":text("A 1.70 m adult carries a two-year-old with a standing height of 0.865 m.","Ein 1,70 m grosser Elternteil trägt ein zweijähriges Kind mit einer Stehhöhe von 0,865 m."),"simplified":text(*words[2:4]),"omitted":text(*words[4:])}
    v=dict(d,essence=text("Each figure keeps its own joints during the carry. "+words[0],"Beide Figuren behalten ihre eigenen Gelenke beim Tragen. "+words[1]))
    k.write(d,v,text("Hand-painted study of two moving winter figures, with blue gumboots on the child.","Handgemalte Studie zweier bewegter Winterfiguren mit blauen Gummistiefeln am Kind."))
