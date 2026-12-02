"""🐈 Draw the articulated feline glyph at 1:500."""
from volume_only import plate, save
parts = []

def shell(bone, profile, near, far, swatch="hull", name=None):
    parts.append(plate(bone, name or bone, "cornea" if swatch=="cyan" else "short-fur", swatch, profile, near, far))

shell("lumbar", [(-.09,-.042),(-.071,-.01),(-.04,.008),(.132,.017),(.182,-.006),(.18,-.079),(.128,-.12),(-.048,-.092)],-.06,.06)
shell("thorax-b",[(-.086,-.073),(-.04,-.005),(.056,.026),(.077,.002),(.046,-.06),(-.03,-.126)],-.057,.057)
shell("neck",[(-.022,-.017),(.043,-.034),(.084,-.009),(.072,.027),(.002,.046),(-.027,.023)],-.033,.033,"hull-deep")
shell("head",[(-.015,.014),(.009,.042),(.053,.039),(.094,-.001),(.087,-.023),(.014,-.031)],-.04,.04)
shell("head",[(.018,.006),(.083,-.011),(.093,.001),(.058,.024),(.02,.027)],-.042,.042,"cyan","sensor")
for side in ("n","f"):
    shell("ear-"+side,[(-.007,-.014),(.051,.013),(.012,.026),(-.005,.014)],-.011,.011)
    shade="hull" if side=="n" else "hull-deep"
    for bone,outline,width in [
        ("thigh-h", [(-.017,-.026),(.067,-.03),(.114,-.01),(.091,.018),(.004,.035)],.022),
        ("shank-h", [(-.009,-.018),(.106,-.014),(.113,.008),(.032,.014),(-.008,.01)],.014),
        ("metatarsus-h", [(-.014,-.012),(.073,-.015),(.09,.022),(.08,.034),(.056,.014),(-.009,.013)],.016),
        ("humerus-f", [(-.012,-.06),(.028,-.047),(.105,-.017),(.094,.015),(.006,.025)],.021),
        ("forearm-f", [(-.009,-.014),(.092,-.013),(.093,.009),(.026,.017),(-.009,.01)],.013),
        ("metacarpus-f", [(-.008,-.013),(.041,-.015),(.056,.02),(.046,.032),(.022,.016),(-.007,.014)],.014)]:
        shell(bone+side,outline,-width,width,shade)
for i,length,r in [(1,.067,.017),(2,.066,.015),(3,.065,.014),(4,.061,.012),(5,.058,.012)]:
    shell("tail-"+str(i),[(-.009,-r),(length-.008,-r),(length,0),(length-.007,r),(-.009,r)],-r,r,"magenta" if i==5 else "hull-deep")
save("domestic-cat",500,parts,dict(essence=("A low robot cat with a cyan sensor wedge and a signal tip.","Flache Roboterkatze mit cyanfarbenem Sensorkeil und Signalspitze."),proportions=("A broad back tapers into the narrow front assembly.","Der breite Rücken verjüngt sich zur schmalen Front."),simplified=("Each leg folds on three plates and the tail pivots on five links.","Jedes Bein faltet sich über drei Platten, der Schwanz über fünf Glieder."),omitted=("Seam lines, fur and jaw hinge.","Nahtlinien, Fell und Kieferscharnier.")))
