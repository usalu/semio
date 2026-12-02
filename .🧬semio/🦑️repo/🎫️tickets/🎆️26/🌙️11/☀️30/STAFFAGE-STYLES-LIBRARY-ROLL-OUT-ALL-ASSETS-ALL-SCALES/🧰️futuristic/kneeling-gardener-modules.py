"""🌱 Author the gardener's independent 1:200 module and 1:500 glyph volumes."""
from volume_only import plate, save

def section(a,b):
    return [(a,-b*.42),(a,b*.42),(a*.42,b),(-a*.42,b),(-a,b*.42),(-a,-b*.42),(-a*.42,-b),(a*.42,-b)]

def axial(parts,bone,name,material,swatch,start,end,a,b,taper):
    solid=plate(bone,name,material,swatch,section(a,b),start,end,"yz")
    if taper != 1:
        solid["taperTo"]=[1,taper]
    parts.append(solid)

def side(parts,bone,name,material,swatch,outline,z):
    solid=plate(bone,name,material,swatch,outline,-z,z)
    if bone=="head":
        solid["transform"]={"translation":[-.155,-.018,0]}
    parts.append(solid)

module=[]
side(module,"pad","kneeling-deck","eva-foam","hull-deep",[(-.557,.012),(-.54,.001),(.17,.001),(.202,.021),(.176,.046),(-.524,.046)],.196)
side(module,"trug","taper-bin","polyethylene","hull",[(-.245,.203),(-.172,.004),(.166,.004),(.247,.198),(.22,.224),(-.218,.224)],.237)
side(module,"trug","sprout","polyethylene","hull-lift",[(-.16,.218),(-.083,.306),(.014,.24),(.084,.324),(.159,.216)],.071)
side(module,"trowel","spade","steel","hull-lift",[(-.052,-.014),(.099,-.016),(.148,-.047),(.243,-.028),(.255,-.014),(.168,.009),(-.034,.021)],.032)
for bone,material,shade,lo,hi,a,b,taper in [
    ("pelvis","canvas","hull-deep",-.092,.127,.125,.164,.91),("lumbar","linen","hull-deep",-.056,.196,.12,.143,1.08),
    ("torso","linen","hull",-.018,.252,.146,.164,.82),("neck","skin","hull-deep",-.061,.08,.063,.061,.9)]:
    axial(module,bone,bone,material,shade,lo,hi,a,b,taper)
side(module,"head","helmet","straw","hull",[(-.027,.023),(.015,-.075),(.112,-.099),(.194,-.068),(.229,-.024),(.213,.046),(.136,.082),(.039,.071)],.069)
axial(module,"head","brim","straw","hull-deep",-.008,.018,.188,.19,1)
axial(module,"head","sun-shield","straw","hull-lift",.02,.108,.096,.091,.78)
side(module,"head","sensor","polyethylene","cyan",[(.055,-.074),(.15,-.099),(.182,-.074),(.144,-.046),(.058,-.038)],.074)
for s in "lr":
    for bone,material,shade,lo,hi,a,b,taper in [
        ("thigh","canvas","hull",-.037,.439,.102,.091,.8),("shank","canvas","hull-deep",-.045,.397,.077,.064,.66),
        ("upper-arm","linen","hull",-.044,.317,.079,.077,.69),("forearm","linen","hull-lift",-.022,.248,.057,.058,.69)]:
        axial(module,bone+"-"+s,bone+"-"+s,material,shade,lo,hi,a,b,taper)
    side(module,"foot-"+s,"clog-"+s,"rubber-clog","hull-deep",[(-.071,-.065),(-.053,-.088),(.115,-.086),(.135,-.045),(.097,.014),(-.055,.005)],.056)
    side(module,"toe-"+s,"toe-"+s,"rubber-clog","hull",[(0,-.013),(.072,-.01),(.091,.018),(.064,.046),(-.004,.045)],.053)
    end=.173 if s=="l" else .113
    side(module,"hand-"+s,"gauntlet-"+s,"glove","hull-deep",[(-.013,-.033),(end-.033,-.048),(end,-.018),(end-.012,.019),(.035,.036),(-.01,.021)],.041)
notes=dict(essence=("Kneeling field worker in a segmented suit with a broad sun shield, soil bin and spade.","Kniende Gartenkraft im Gliederanzug mit breitem Sonnenschild, Pflanzkorb und Schaufel."),proportions=("The low deck spreads behind the knees. The wide brim shades the visor.","Die flache Platte liegt hinter den Knien. Die breite Krempe beschattet das Visier."),simplified=("Split sleeve, gaiter and boot at the active joints; fold the plants into a crest.","Ärmel, Gamaschen und Schuhe an den Gelenken trennen, Pflanzen zu einem Kamm bündeln."),omitted=("Weave, fasteners, stitching, fingers and blade socket.","Geflecht, Verschlüsse, Nähte, Finger und Blattaufnahme."))
save("kneeling-gardener",200,module,notes)

glyph=[]
side(glyph,"pad","base","eva-foam","hull-deep",[(-.558,.003),(.16,.003),(.19,.035),(-.525,.046)],.197)
side(glyph,"trug","bin","polyethylene","hull",[(-.243,.208),(-.174,.001),(.167,.001),(.242,.208),(.163,.237),(-.165,.237)],.244)
side(glyph,"trowel","blade","steel","hull-deep",[(-.047,-.019),(.116,-.021),(.162,-.047),(.253,-.02),(.171,.014),(-.047,.015)],.033)
side(glyph,"pelvis","seat","canvas","hull-deep",[(-.085,-.061),(-.034,-.107),(.129,-.074),(.13,.092),(-.024,.12),(-.093,.062)],.159)
side(glyph,"lumbar","belt","linen","hull-deep",[(-.047,-.105),(.167,-.121),(.191,.086),(.024,.121),(-.054,.068)],.143)
side(glyph,"torso","smock","linen","hull",[(0,-.123),(.174,-.135),(.272,-.058),(.278,.068),(.143,.121),(-.014,.098)],.155)
axial(glyph,"neck","collar","skin","hull-deep",-.057,.08,.059,.058,1)
side(glyph,"head","hood","straw","hull",[(-.018,-.022),(.056,-.091),(.148,-.095),(.221,-.026),(.203,.051),(.097,.08),(.008,.054)],.07)
axial(glyph,"head","brim","straw","hull-deep",-.008,.028,.186,.188,.95)
side(glyph,"head","visor","polyethylene","cyan",[(.04,-.048),(.126,-.097),(.19,-.068),(.158,-.03),(.05,-.001)],.073)
for s in "lr":
    for bone,material,shade,outline,depth in [
        ("thigh","canvas","hull",[(-.035,-.054),(.029,-.094),(.377,-.071),(.445,-.022),(.418,.067),(.023,.093),(-.039,.042)],.078),
        ("shank","canvas","hull-deep",[(-.034,-.043),(.073,-.074),(.393,-.034),(.395,.033),(.052,.073),(-.039,.029)],.058),
        ("foot","rubber-clog","hull-deep",[(-.074,-.068),(-.045,-.091),(.125,-.072),(.13,-.018),(.062,.016),(-.061,.006)],.054),
        ("toe","rubber-clog","hull-deep",[(-.004,-.009),(.066,-.011),(.087,.025),(.045,.044),(-.004,.035)],.049),
        ("upper-arm","linen","hull",[(-.043,-.043),(.026,-.074),(.288,-.054),(.321,-.02),(.289,.054),(.019,.074)],.061),
        ("forearm","linen","hull-deep",[(-.019,-.034),(.067,-.053),(.246,-.027),(.242,.03),(.036,.054),(-.025,.027)],.045)]:
        side(glyph,bone+"-"+s,bone+"-"+s,material,shade,outline,depth)
    end=.17 if s=="l" else .111
    side(glyph,"hand-"+s,"mitt-"+s,"glove","hull",[(-.007,-.031),(end-.028,-.045),(end,-.016),(end-.018,.021),(.014,.031)],.038)
save("kneeling-gardener",500,glyph,dict(notes, simplified=("Broad wedge plates form the folded legs and arms, with one cyan face light.","Breite Keilplatten bilden gebeugte Arme und Beine mit einem cyanfarbenen Gesichtslicht."),omitted=("Loose plants, crown ornament, seams and individual fingers.","Lose Pflanzen, Hutschmuck, Fugen und einzelne Finger.")))
