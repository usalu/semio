"""🧣 Parent beneath a bundled toddler, with a folded wool collar and contrasting knit caps."""
import os
import sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "b-kit.py")).read())
SCALES=["50","100","200","500"]
AUTHOR="semio manga atelier (Astra)"
CREATED="2026-12-01"
NOTES=text("Both figures were constructed on their own joints. The child's straight bind frame rotates into a seated pose on the shoulders.","Beide Figuren wurden auf ihren eigenen Gelenken aufgebaut. Der gerade Binderaum des Kindes dreht sich in den Sitz auf den Schultern.")
WORDS={
 "50":("Dark double-breasted wool, striped cream scarf, ribbed cap and bright padded overall with a pompom.","Dunkler Zweireiher, gestreifter heller Schal, Rippenmütze und heller Steppanzug mit Bommel."),
 "100":("Pocket flaps and two scarf folds frame the parent's supporting gloves; the child's mittens are black.","Taschenklappen und zwei Schalfalten rahmen die stützenden Handschuhe. Die Fäustlinge des Kindes sind schwarz."),
 "200":("The long coat splits over the walking knees. The pompom and two boots distinguish the second figure.","Der lange Mantel teilt sich über den gehenden Knien. Bommel und Stiefel unterscheiden die zweite Figur."),
 "500":("Two distinct hats, bright child, dark coat, gloves under the small boots.","Zwei verschiedene Mützen, helles Kind, dunkler Mantel und Handschuhe unter den kleinen Stiefeln."),
}
DECISIONS={s:{"essence":text(*w),"proportions":text("The child sits across the adult neck with separate hands and feet.","Das Kind sitzt mit getrennten Händen und Füßen quer auf dem Nacken."),"simplified":text(*w),"omitted":text("Knitted yarn texture and individual stitches.","Garnstruktur und einzelne Stiche.")} for s,w in WORDS.items()}
VOLUME_DECISIONS=DECISIONS
CHEST={
 "50":[(-.006,1.176,0,.142,.173),(.002,1.244,0,.147,.187),(.005,1.394,0,.151,.194),(-.003,1.49,0,.135,.194),(-.015,1.548,0,.105,.148)],
 "100":[(-.007,1.176,0,.143,.174),(.004,1.319,0,.149,.19),(-.001,1.477,0,.14,.196),(-.015,1.549,0,.104,.146)],
 "200":[(-.008,1.179,0,.144,.176),(.004,1.421,0,.15,.197),(-.016,1.55,0,.106,.148)],
 "500":[(-.006,1.179,0,.147,.177),(.002,1.45,0,.145,.198),(-.015,1.548,0,.109,.148)]}
SKIRT={
 "50":[(-.017,.639,.099,.156,.121),(-.015,.668,.098,.155,.122),(-.009,.798,.095,.145,.109),(-.007,.929,.086,.14,.106),(-.004,.992,.083,.132,.102)],
 "100":[(-.016,.641,.099,.156,.123),(-.011,.777,.096,.148,.113),(-.008,.922,.086,.14,.105),(-.004,.99,.084,.132,.103)],
 "200":[(-.016,.639,.1,.156,.123),(-.01,.805,.095,.145,.112),(-.005,.993,.082,.135,.105)],
 "500":[(-.018,.637,.1,.157,.124),(-.007,.994,.082,.137,.107)]}
CHILD={
 "50":[(-.173,1.561,0,.074,.073),(-.121,1.56,0,.112,.105),(-.04,1.561,0,.104,.1),(.027,1.555,0,.099,.097),(.104,1.56,0,.103,.106),(.155,1.567,0,.07,.08)],
 "100":[(-.174,1.561,0,.077,.075),(-.113,1.562,0,.111,.105),(.041,1.558,0,.101,.099),(.107,1.56,0,.104,.106),(.157,1.567,0,.069,.081)],
 "200":[(-.174,1.56,0,.076,.075),(-.102,1.562,0,.112,.105),(.098,1.559,0,.105,.106),(.157,1.566,0,.071,.081)],
 "500":[(-.175,1.561,0,.079,.077),(-.101,1.561,0,.11,.105),(.149,1.566,0,.084,.088)]}
CHILDHAT={
 "50":[(.299,1.567,0,.09,.078),(.313,1.566,0,.098,.081),(.352,1.563,0,.094,.079),(.378,1.561,0,.077,.068),(.392,1.56,0,.039,.037)],
 "100":[(.298,1.567,0,.092,.079),(.329,1.566,0,.098,.081),(.377,1.561,0,.079,.069),(.392,1.56,0,.04,.039)],
 "200":[(.297,1.567,0,.093,.079),(.344,1.565,0,.095,.081),(.392,1.56,0,.041,.039)],
 "500":[(.297,1.566,0,.095,.08),(.352,1.563,0,.091,.077),(.396,1.559,0,.045,.041)]}
def figure(k,s):
    fine=s in ("50","100")
    rich=s=="50"
    coat="tone-dark" if s!="500" else "black"
    def slab(id,bone,ink,axis,rows,mat,role="body"):
        z=(max(r[2]+r[4] for r in rows),max(r[0]+r[3] for r in rows),max(r[1] for r in rows))
        k.loft(id,bone,ink,axis,rows,e=3,z=z,role=role,material=mat)
    def mark(id,bone,ink,a,b,w,r,mat):
        k.cone(id,bone,ink,a,b,w,r,z=(max(a[2],b[2])+w,max(a[0],b[0])+w,max(a[1],b[1])+w),material=mat)
    slab("coat-breast","thorax",coat,"y",CHEST[s],"wool")
    slab("coat-waist","lumbar",coat,"y",[(-.011,.928,0,.14,.176),(-.013,1.097,0,.137,.178),(-.008,1.263,0,.144,.179)],"wool")
    slab("neck","neck","white","y",[(-.044,1.523,0,.061,.055),(-.023,1.67,0,.055,.049)],"skin")
    slab("wound-scarf","neck","white","y",[(-.02,1.49,0,.113,.108),(-.023,1.542,0,.119,.113),(-.025,1.618,0,.104,.098)],"wool")
    slab("adult-face","head","white","y",[(.012,1.578,0,.045,.04),(.003,1.626,0,.082,.069),(-.01,1.723,0,.097,.083),(-.017,1.77,0,.074,.07)],"skin")
    slab("adult-beanie","head","black","y",[(-.013,1.705,0,.104,.088),(-.016,1.746,0,.108,.094),(-.027,1.796,0,.091,.081),(-.028,1.845,0,.043,.039)] if fine else [(-.013,1.705,0,.106,.09),(-.018,1.762,0,.104,.091),(-.029,1.845,0,.043,.039)],"knit-hat")
    slab("overall","toddler-torso","white","x",CHILD[s],"padded-suit")
    slab("small-collar","toddler-neck","black","x",[(.144,1.568,0,.047,.045),(.219,1.569,0,.048,.045)],"knit-hat")
    slab("small-face","toddler-head","white","x",[(.182,1.555,0,.043,.047),(.218,1.557,0,.071,.063),(.271,1.566,0,.086,.071),(.344,1.569,0,.071,.065)],"skin")
    slab("small-knit-cap","toddler-head","white" if fine else "black","x",CHILDHAT[s],"knit-hat")
    slab("pompom","toddler-head","black","x",[(.377,1.562,0,.023,.022),(.411,1.561,0,.038,.038),(.443,1.561,0,.013,.012)],"knit-hat")
    for suf,sg in (("l",1),("r",-1)):
        def part(id,bone,ink,axis,rows,mat):
            slab(id+"-"+suf,bone+"-"+suf,ink,axis,[(x,y,z*sg,r,t) for x,y,z,r,t in rows],mat)
        part("swinging-coat-hem","thigh",coat,"y",SKIRT[s],"wool")
        part("jeans","thigh","black","y",[(.002,.494,.096,.068,.066),(.011,.654,.096,.083,.075),(-.002,.957,.095,.101,.084)],"denim")
        part("jeans-calf","shank","black","y",[(.003,.131,.096,.053,.05),(-.008,.338,.096,.073,.064),(.001,.543,.096,.068,.063)],"denim")
        part("boot","foot","black","x",[(-.077,.071,.096,.071,.051),(-.011,.085,.096,.085,.055),(.119,.047,.096,.047,.055),(.154,.036,.096,.036,.052)],"leather")
        part("toe","toe","black","x",[(.124,.037,.096,.037,.054),(.19,.035,.096,.035,.053),(.232,.028,.096,.025,.038)],"leather")
        part("shoulder","upper-arm",coat,"y",[(-.015,1.108,.194,.06,.052),(-.015,1.249,.191,.063,.056),(-.016,1.42,.185,.074,.065),(-.013,1.499,.176,.059,.055)],"wool")
        part("lower-sleeve","forearm",coat,"y",[(-.012,.874,.192,.053,.05),(-.011,1.015,.193,.057,.055),(-.013,1.173,.193,.061,.055)],"wool")
        part("glove","hand","black","y",[(-.009,.763,.192,.041,.038),(-.01,.823,.193,.048,.039),(-.015,.892,.193,.043,.043)],"leather-glove")
        part("fingers","fingers","black","y",[(-.017,.704,.192,.032,.031),(-.012,.781,.193,.04,.036)],"leather-glove")
        if fine:
            part("finger-ends","fingertips","black","y",[(-.017,.681,.191,.024,.024),(-.016,.733,.192,.033,.031)],"leather-glove")
            mark("thumb-"+suf,"thumb-"+suf,"black",(.019,.861,.19*sg),(.056,.806,.19*sg),.019,.015,"leather-glove")
        part("small-sleeve","toddler-arm","white","x",[(-.018,1.567,.096,.049,.043),(.073,1.564,.096,.052,.049),(.147,1.565,.095,.052,.047)],"padded-suit")
        part("small-forearm","toddler-forearm","white","x",[(-.13,1.568,.095,.04,.037),(-.055,1.566,.096,.045,.041),(.005,1.565,.096,.047,.043)],"padded-suit")
        part("small-mitten","toddler-hand","black","x",[(-.207,1.567,.096,.025,.03),(-.176,1.566,.096,.043,.04),(-.116,1.567,.095,.035,.035)],"knit-hat")
        part("small-thigh","toddler-thigh","white","x",[(-.341,1.573,.123,.062,.055),(-.245,1.572,.123,.07,.058),(-.112,1.571,.123,.071,.059)],"padded-suit")
        part("small-calf","toddler-shank","white","x",[(-.488,1.571,.123,.046,.043),(-.394,1.573,.123,.053,.048),(-.308,1.573,.123,.058,.052)],"padded-suit")
        part("rubber-boot","toddler-foot","black","y",[(-.503,1.453,.123,.038,.037),(-.504,1.498,.123,.043,.042),(-.501,1.559,.123,.041,.04),(-.489,1.607,.123,.035,.038)],"rubber")
        if s!="500":
            mark("fringe-"+suf,"head","black",(.011,1.73,.074*sg),(.044,1.666,.073*sg),.015,.002,"hair")
            mark("child-fringe-"+suf,"toddler-head","black",(.312,1.591,.063*sg),(.282,1.632,.061*sg),.014,.002,"hair")
        if fine:
            mark("cap-rib-"+suf,"head","white",(-.016,1.818,.047*sg),(.032,1.752,.07*sg),.008,.003,"knit-hat")
            mark("coat-pocket-"+suf,"thigh-"+suf,"black",(.119,.876,.139*sg),(.116,.819,.171*sg),.014,.006,"wool")
            mark("small-sleeve-band-"+suf,"toddler-arm-"+suf,"black",(.024,1.60,.116*sg),(.029,1.537,.134*sg),.009,.004,"padded-suit")
            if rich:
                mark("eye-"+suf,"head","black",(.072,1.688,.049*sg),(.058,1.695,.071*sg),.008,.003,"skin")
                mark("glove-seam-"+suf,"hand-"+suf,"white",(.027,.853,.218*sg),(.024,.793,.218*sg),.006,.002,"leather-glove")
                mark("child-eyelash-"+suf,"toddler-head","black",(.265,1.636,.037*sg),(.284,1.633,.053*sg),.007,.004,"skin")
    if fine:
        slab("scarf-ink-band","neck","black","y",[(-.022,1.546,0,.12,.115),(-.024,1.565,0,.12,.113)],"wool","texture")
        slab("small-hat-band","toddler-head","black","x",[(.307,1.567,0,.096,.082),(.323,1.566,0,.099,.083)],"knit-hat","texture")
        if rich:
            for i,y in enumerate((1.277,1.353,1.425)):
                mark("coat-button-"+str(i),"thorax","black",(.153,y,.034),(.155,y+.004,.034),.011,.009,"wool")
def draw(a,s):
    figure(Kit("parent-with-child-on-shoulders",a,None),s)
    if s!="500":
        a.el("adult-lash","head",P([(.038,1.698),(.079,1.691),(.065,1.685)]),"black",role="texture",z=.102)
def model(m,s):
    figure(Kit("parent-with-child-on-shoulders",None,m),s)
