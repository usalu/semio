"""🌱 Kneeling gardener with a trug, an ochre hat and a pointed steel trowel."""
import board
from c_kit import Kit, ALL, FLAT, text, soft

PALETTE = {
    "linen": ("linen", "paper", .93), "fold": ("linen","shadow-blue",.72),
    "pants": ("canvas","sap-green-pale",.79), "crease": ("canvas","sap-green",.48),
    "hat": ("straw","yellow-ochre-pale",.86), "band": ("straw","burnt-sienna",.48),
    "skin": ("skin","burnt-sienna-pale",.81), "mitt": ("glove","yellow-ochre",.67),
    "clog": ("rubber-clog","sepia",.41), "pad": ("eva-foam","ultramarine-pale",.77),
    "bowl": ("polyethylene","burnt-sienna-pale",.78), "rim": ("polyethylene","burnt-sienna",.55),
    "leaf": ("polyethylene","sap-green",.54), "handle": ("polyethylene","sepia",.43),
    "blade": ("steel","neutral-tint-pale",.75),
}

class Gardener(Kit):
    """🧑‍🌾 Draw the gardener's longitudinal strokes and the upright trug."""
    def wash(self,id,bone,color,z,rings,tips,*,pair=False,upright=False,glaze=False):
        material,swatch,tone=PALETTE[color]
        for side in (("l","r") if pair else ("",)):
            suffix="-"+side if side else ""
            shapes=[(u,v,w*(-1 if side=="r" else 1),d,b) for u,v,w,d,b in rings]
            views=ALL if self.s.drawn else ()
            order=(z+(3 if side=="r" else 0),z,z)
            if upright:
                role="texture" if glaze else "body"
                self._loft(id+suffix,bone+suffix,shapes,FLAT,swatch,tone,order,role,views)
                self.add(soft(id+suffix,bone+suffix,material,swatch,shapes,role=role,tone=tone,rot=FLAT))
            else:
                self.soft(id+suffix,bone+suffix,shapes,swatch,material,tone,order,line=not glaze,
                     views=views,cap=tips,flow={50:2,100:1,200:0,500:0}[self.s.scale])

def close(k):
    w=k.wash
    w("foam-pad","pad","pad",0,[(-.54,.02,0,.018,.166),(-.49,.02,0,.021,.195),(.123,.02,0,.02,.194),(.182,.021,0,.018,.165)],(.02,.018))
    w("trug-wall","trug","bowl",1,[(0,.006,0,.176,.17),(-.003,.038,0,.192,.187),(.002,.128,0,.218,.213),(0,.205,0,.248,.246)],(0,0),upright=True)
    w("weathered-rim","trug","rim",2,[(0,.193,0,.244,.24),(.001,.205,0,.248,.249),(.002,.211,0,.241,.242)],(0,0),upright=True,glaze=True)
    w("nettles","trug","leaf",2.4,[(-.172,.208,.023,.021,.068),(-.096,.222,.027,.039,.127),(-.03,.236,.004,.046,.16),(.052,.227,-.02,.054,.137),(.16,.211,-.025,.023,.067)],(.025,.025))
    for side in (-1,1):
        k.tube("basket-ear-"+("far" if side==1 else "near"),"trug",[
            (-.079,.196,.222*side,.012,.014),(-.06,.275,.232*side,.013,.013),(.016,.289,.236*side,.013,.014),(.073,.26,.23*side,.012,.013),(.089,.197,.222*side,.013,.014)],"burnt-sienna","polyethylene",.52,2.7)
    w("seat","pelvis","pants",4,[(-.094,.008,0,.109,.137),(-.021,.001,0,.122,.153),(.068,-.002,0,.104,.143)],(.021,.026))
    w("trouser-leg","thigh","pants",2,[(.002,0,0,.089,.079),(.099,-.005,0,.099,.085),(.261,.004,0,.083,.073),(.391,.004,0,.067,.059)],(.029,.03),pair=True)
    w("gathered-knee","shank","pants",2.2,[(-.022,.003,0,.065,.06),(.069,-.009,0,.073,.065),(.186,-.017,0,.068,.058),(.337,-.003,0,.05,.05),(.379,.003,0,.049,.048)],(.02,.012),pair=True)
    w("knee-fold","shank","crease",2.5,[(.004,-.043,.028,.022,.028),(.062,-.058,.032,.031,.034),(.142,-.048,.033,.024,.021)],(.015,.021),pair=True,glaze=True)
    w("garden-clog","toe","clog",2.3,[(-.175,.043,0,.044,.042),(-.129,.048,0,.052,.045),(-.037,.04,0,.042,.054),(.039,.032,0,.031,.054),(.075,.023,0,.022,.04)],(.018,.014),pair=True)
    w("linen-smock","torso","linen",5,[(-.17,.003,0,.10,.138),(-.079,-.002,0,.112,.148),(.077,-.003,0,.114,.152),(.193,-.014,0,.103,.155),(.245,-.009,0,.078,.131)],(.021,.026))
    w("blue-side-wash","torso","fold",5.5,[(-.126,.053,-.08,.036,.048),(-.018,.066,-.083,.042,.058),(.122,.047,-.098,.041,.048)],(.026,.032),glaze=True)
    w("rolled-sleeve","upper-arm","linen",3,[(.009,0,0,.065,.061),(.09,.002,0,.067,.064),(.163,.001,0,.056,.055),(.194,.003,0,.059,.059)],(.029,.013),pair=True)
    w("bare-elbow","upper-arm","skin",2.9,[(.177,0,0,.05,.051),(.228,-.001,0,.05,.047),(.282,-.004,0,.041,.038)],(.013,.015),pair=True)
    w("forearm","forearm","skin",3,[(0,0,0,.042,.039),(.062,.006,0,.05,.046),(.151,.003,0,.038,.036),(.242,.001,0,.031,.029)],(.018,.014),pair=True)
    w("gardening-glove","hand","mitt",3.3,[(-.025,0,0,.04,.038),(.018,0,0,.042,.041),(.089,.009,0,.049,.042),(.143,.008,0,.031,.028)],(.014,.019),pair=True)
    w("throat","neck","skin",5.6,[(-.047,0,0,.053,.055),(.04,.003,0,.053,.054)],(.018,.02))
    w("cheek","head","skin",6,[(-.148,-.032,0,.041,.044),(-.102,-.019,0,.082,.069),(-.031,-.018,0,.088,.074),(.015,.004,0,.078,.07)],(.018,.024))
    w("straw-brim","head","hat",6.4,[(-.006,-.007,0,.169,.146),(.005,-.014,0,.196,.165),(.017,-.011,0,.179,.153)],(.005,.007))
    w("hat-crown","head","hat",6.6,[(.013,-.009,0,.099,.083),(.053,-.007,0,.10,.081),(.086,-.013,0,.083,.072),(.102,-.018,0,.062,.051)],(.006,.01))
    w("hat-ribbon","head","band",6.8,[(.024,-.009,0,.1,.086),(.044,-.009,0,.102,.084)],(.003,.004),glaze=True)
    w("trowel-grip","trowel","handle",8,[(-.069,0,0,.019,.02),(.003,.002,0,.022,.022),(.056,0,0,.016,.017)],(.01,.009))
    w("trowel-spoon","trowel","blade",8.2,[(.048,0,0,.009,.01),(.102,.005,0,.014,.032),(.151,.008,0,.017,.041),(.213,.004,0,.011,.025),(.248,0,0,.004,.006)],(.007,.009))
    k.pencil("brim-fibre","head",[(.01,-.077,-.126),(.011,-.114,-.106),(.01,-.151,-.078)],9)
    k.pencil("smock-placket","torso",[(.21,-.076,.007),(.143,-.102,.004),(.089,-.119,.002)],9)
    for s in ("l","r"):
        k.pencil("cuff-seam-"+s,"upper-arm-"+s,[(.178,-.042,-.03),(.182,-.056,0),(.18,-.045,.032)],9)

def garden(k):
    w=k.wash
    w("pad","pad","pad",0,[(-.528,.018,0,.019,.18),(-.43,.02,0,.021,.197),(.163,.021,0,.02,.185)],(.032,.035))
    w("trug","trug","bowl",1,[(0,.005,0,.177,.172),(0,.115,0,.215,.21),(.001,.207,0,.247,.245)],(0,0),upright=True)
    w("cuttings","trug","leaf",2,[(-.168,.207,.018,.027,.09),(-.035,.231,.01,.055,.16),(.139,.216,-.017,.032,.101)],(.028,.039))
    w("clay-rim","trug","rim",1.5,[(0,.185,0,.242,.24),(0,.21,0,.248,.248)],(0,0),upright=True,glaze=True)
    k.tube("trug-ear","trug",[(-.091,.2,-.223,.016,.016),(-.041,.277,-.229,.016,.016),(.05,.269,-.23,.016,.016),(.095,.199,-.219,.016,.016)],"burnt-sienna","polyethylene",.54,2.6)
    w("canvas-seat","pelvis","pants",4,[(-.081,.002,0,.115,.145),(.054,.003,0,.111,.145)],(.037,.037))
    w("folded-thigh","thigh","pants",2,[(.009,0,0,.094,.084),(.169,.001,0,.094,.082),(.381,.003,0,.069,.061)],(.038,.042),pair=True)
    w("canvas-shin","shank","pants",2.2,[(0,0,0,.068,.061),(.13,-.014,0,.074,.064),(.36,.001,0,.053,.05)],(.029,.036),pair=True)
    w("clog","toe","clog",2.3,[(-.16,.045,0,.046,.043),(-.046,.044,0,.045,.054),(.059,.028,0,.027,.048)],(.032,.028),pair=True)
    w("smock","torso","linen",5,[(-.158,.002,0,.104,.14),(.012,-.003,0,.114,.151),(.173,-.012,0,.11,.155),(.232,-.008,0,.079,.13)],(.034,.04))
    w("blue-shadow","torso","fold",5.5,[(-.11,.052,-.08,.044,.052),(.092,.055,-.09,.046,.058)],(.04,.05),glaze=True)
    w("rolled-linen","upper-arm","linen",3,[(.015,0,0,.067,.063),(.16,.002,0,.06,.059)],(.036,.042),pair=True)
    w("elbow","upper-arm","skin",2.8,[(.17,0,0,.05,.049),(.269,0,0,.044,.039)],(.019,.028),pair=True)
    w("working-arm","forearm","skin",3,[(.008,.001,0,.045,.041),(.081,.005,0,.046,.044),(.228,0,0,.033,.031)],(.023,.026),pair=True)
    w("mitt","hand","mitt",3.4,[(-.014,0,0,.042,.039),(.091,.009,0,.049,.043),(.13,.007,0,.035,.034)],(.021,.036),pair=True)
    w("head-neck","head","skin",6,[(-.188,-.001,0,.051,.056),(-.108,-.023,0,.079,.068),(-.018,-.015,0,.091,.077)],(.035,.039))
    w("sun-brim","head","hat",6.3,[(-.005,-.012,0,.184,.153),(.009,-.011,0,.194,.164)],(.01,.012))
    w("straw-crown","head","hat",6.6,[(.015,-.009,0,.1,.084),(.076,-.012,0,.09,.078)],(.009,.034))
    w("blade","trowel","blade",8,[(.026,0,0,.014,.013),(.127,.006,0,.019,.04),(.221,.001,0,.012,.023)],(.02,.038))
    k.pencil("collar","torso",[(.229,-.067,-.051),(.19,-.102,0),(.226,-.068,.05)],9)

def patch(k):
    w=k.wash
    w("blue-cushion","pad","pad",0,[(-.516,.02,0,.02,.181),(.157,.02,0,.02,.184)],(.044,.045))
    w("earth-trug","trug","bowl",1,[(0,.005,0,.179,.173),(0,.20,0,.246,.246)],(0,0),upright=True)
    w("leaf-mass","trug","leaf",2,[(-.143,.211,.012,.032,.108),(.006,.23,0,.052,.155),(.13,.21,-.008,.037,.106)],(.043,.047))
    w("breeches","pelvis","pants",4,[(-.077,.003,0,.115,.148),(.06,.001,0,.108,.142)],(.04,.04))
    w("thigh","thigh","pants",2,[(.022,0,0,.094,.086),(.367,.005,0,.074,.066)],(.05,.054),pair=True)
    w("calf","shank","pants",2,[(.027,-.004,0,.07,.065),(.14,-.013,0,.073,.061),(.351,0,0,.055,.051)],(.048,.045),pair=True)
    w("clogs","toe","clog",2,[(-.145,.044,0,.045,.045),(.049,.031,0,.032,.054)],(.05,.039),pair=True)
    w("linen","torso","linen",5,[(-.151,0,0,.11,.143),(.117,-.01,0,.115,.153),(.225,-.007,0,.084,.136)],(.047,.051))
    w("wet-fold","torso","fold",5.4,[(-.088,.053,-.074,.042,.06),(.073,.05,-.09,.05,.06)],(.065,.067),glaze=True)
    w("sleeve-elbow","upper-arm","linen",3,[(.025,0,0,.068,.063),(.263,0,0,.047,.043)],(.053,.038),pair=True)
    w("arm-and-mitt","forearm","mitt",3,[(.024,0,0,.047,.043),(.215,0,0,.036,.035),(.347,.007,0,.047,.043)],(.041,.062),pair=True)
    w("chin","head","skin",6,[(-.161,-.011,0,.058,.056),(-.034,-.019,0,.091,.076)],(.049,.048))
    w("brim","head","hat",6,[(0,-.013,0,.191,.161),(.012,-.011,0,.175,.149)],(.016,.018))
    w("crown","head","hat",6.4,[(.027,-.01,0,.098,.084),(.068,-.014,0,.09,.076)],(.017,.041))
    w("trowel","trowel","blade",8,[(.041,0,0,.017,.015),(.139,.006,0,.022,.043),(.215,0,0,.015,.025)],(.038,.041))

def allotment(k):
    w=k.wash
    w("pad-dash","pad","pad",0,[(-.498,.021,0,.022,.186),(.137,.021,0,.022,.188)],(.062,.063))
    w("earthen-blot","trug","bowl",1,[(0,.011,0,.18,.176),(0,.213,0,.246,.246)],(0,0),upright=True)
    w("cuttings","trug","leaf",2,[(-.113,.216,.005,.041,.128),(.094,.219,-.007,.048,.132)],(.074,.073))
    w("pale-smock","torso","linen",5,[(-.247,.002,0,.111,.145),(.11,-.009,0,.116,.153),(.205,-.008,0,.088,.132)],(.086,.076))
    w("pooled-blue","torso","fold",5.5,[(-.108,.045,-.07,.05,.065),(.049,.053,-.086,.053,.07)],(.066,.081),glaze=True)
    w("thigh-wash","thigh","pants",2,[(.031,.001,0,.103,.094),(.359,.004,0,.077,.068)],(.095,.066),pair=True)
    w("folded-leg","shank","pants",2,[(.046,-.006,0,.075,.067),(.33,0,0,.059,.056)],(.071,.064),pair=True)
    w("clog-mark","toe","clog",2,[(-.129,.043,0,.044,.047),(.035,.035,0,.036,.052)],(.066,.054),pair=True)
    w("arm","upper-arm","linen",3,[(.036,0,0,.068,.062),(.25,0,0,.05,.045)],(.068,.056),pair=True)
    w("reaching-mitt","forearm","mitt",3,[(.039,0,0,.05,.044),(.327,.006,0,.049,.044)],(.062,.081),pair=True)
    w("face","head","skin",6,[(-.139,-.014,0,.07,.061),(-.041,-.015,0,.09,.074)],(.07,.061))
    w("sunhat","head","hat",6.5,[(-.003,-.012,0,.19,.16),(.028,-.013,0,.132,.11),(.066,-.011,0,.084,.073)],(.019,.044))
    w("trowel-tip","trowel","blade",8,[(.093,.003,0,.023,.031),(.19,.001,0,.019,.032)],(.079,.071))

WORDS={
50:("Kneeling on blue foam, the gardener sorts weeds into a terracotta trug.","Auf blauem Schaum kniend sortiert die Gärtnerin Unkraut in einen terrakottafarbenen Trog.","A blue glaze turns the white smock. The hat ribbon crosses the straw crown.","Eine blaue Lasur rundet den weissen Kittel. Ein Band umfasst den Strohhut.","Cut leaves form one loose green pile.","Schnittlaub bildet einen lockeren grünen Haufen."),
100:("The brim, glove and trowel point lead the eye down to the trug.","Krempe, Handschuh und Schaufelspitze leiten den Blick zum Trog.","One raised ear describes the basket handle; the mitt has one thumb-like swell.","Eine Schlaufe zeichnet den Korbgriff. Der Fäustling hat eine daumenförmige Wölbung.","The hatband, cuffs and near-side knee wash disappear.","Hutband, Manschetten und Knielasur entfallen."),
200:("An ochre hat and green knees flank a low ceramic-coloured trug.","Ein ockerfarbener Hut und grüne Knie flankieren einen niedrigen tönern gefärbten Trog.","Bent arms carry the reaching gloves. Cuttings form one raised mass.","Gebeugte Arme tragen die greifenden Handschuhe. Schnittlaub bildet eine erhöhte Masse.","The basket ears, grip and small folds disappear.","Korbösen, Schaufelgriff und feine Falten entfallen."),
500:("A broad straw dab bows towards the low heap of weeds.","Ein breiter strohfarbener Tupfer neigt sich zum flachen Unkrauthaufen.","The shirt and seat share a stroke. Hat brim and crown form one stepped dab.","Hemd und Sitz teilen sich einen Strich. Krempe und Krone bilden einen abgestuften Tupfer.","Ribbon, shafts, basket handles and individual leaves disappear.","Bänder, Schäfte, Korbgriffe und einzelne Blätter entfallen.")
}

board.CREATED="2026-12-01"
board.AUTHOR="Semio staffage aquarell modelling artist (Astra)"
for scale,figure in ((50,close),(100,garden),(200,patch),(500,allotment)):
    k=Gardener("👤️humans/kneeling-gardener",scale)
    figure(k)
    if k.s.drawn:
        ring={50:[(-.53,-.006),(-.21,-.002),(.26,-.004),(.41,-.016),(.12,-.029),(-.39,-.023)],100:[(-.54,-.011),(-.14,-.003),(.41,-.018),(.16,-.042),(-.37,-.039)]}[scale]
        for view in ALL:
            points=ring if view=="elevation" else [(x*.52,y) for x,y in ring] if view=="front" else [(x+.12,y-.19-.04*(1-x)) for x,y in ring]
            k.s.ground(view,"earth-shadow","pad",points)
    words=WORDS[scale]
    d={"essence":text(*words[:2]),"proportions":text("The pad reaches 0.56 m behind the origin. The trug spans half a metre.","Das Kissen reicht 0,56 m hinter den Ursprung. Der Trog misst einen halben Meter in der Breite."),"simplified":text(*words[2:4]),"omitted":text(*words[4:])}
    v=dict(d,essence=text("Each wash follows the kneeling rig. "+words[0],"Jede Lasur folgt dem knienden Skelett. "+words[1]))
    k.write(d,v,text("Hand-painted kneeling and weeding study, with a foam pad and a separate trug.","Handgemalte Kniestudie beim Jäten mit Schaumkissen und eigenem Trog."))
