"""🎨 A green-clad violinist draws a long pale bow across a golden fiddle."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/standing-violinist", scale, pen=.04 if scale == 500 else None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod = k.own_bead, k.noodle, k.own_rope
    b("trousers","pelvis","sky","denim",(-.027,0,0),(.138,.127,.148))
    b("sweatshirt","lumbar","grass","fleece-sweatshirt",(.127,.01,0),(.213,.128,.151))
    b("shoulder","torso","grass","fleece-sweatshirt",(.135,.001,0),(.187,.129,.165))
    b("cheek","head","cream","skin",(-.036,-.007,0),(.157,.136,.147))
    b("curls","head","shade","hair",(.069,.024,0),(.09,.146,.155))
    b("nose","head","cherry","skin",(-.044,-.143,0),(.043,.047,.049))
    for side,sgn in (("l",1),("r",-1)):
        h("trouser-"+side,"thigh-"+side,"ink","denim",0,.413,pick(.038,.041,.046,.054))
        h("calf-"+side,"shank-"+side,"ink","denim",0,.404,pick(.029,.032,.038,.044))
        b("shoe-"+side,"foot-"+side,"shade","canvas-sneaker",(.021,.006,0),(.088,.054,.064))
        b("toe-"+side,"toe-"+side,"shade","canvas-sneaker",(.012,.04,0),(.083,.04,.064))
        h("upper-arm-"+side,"arm-"+side,"grass","fleece-sweatshirt",0,.313,pick(.036,.039,.045,.052))
        h("forearm-"+side,"forearm-"+side,"ink","fleece-sweatshirt",0,.247,pick(.026,.029,.035,.041))
        b("hand-"+side,"hand-"+side,"cream","skin",(.052,.006,0),(.073,.045,.043))
        if scale<=200:
            b("eye-"+side,"head","ink","skin",(-.014,-.129,.058*sgn),(.026,.017,.022))
        if scale<=100:
            b("knit-cuff-"+side,"forearm-"+side,"sunflower","fleece-sweatshirt",(.215,0,0),(.032,.039,.042))
    if scale==200:
        k.own("fiddle-body","violin","sunflower","violin-wood",[(.018,-.033,.070,.120),(.072,-.033,.103,.179),(.128,-.030,.109,.186),(.188,-.029,.083,.111),(.229,-.023,.080,.110),(.281,-.019,.098,.148),(.341,-.013,.067,.108),(.374,-.005,.047,.058)],exponent=2.4)
    else:
        k.own("fiddle-body","violin","sunflower","violin-wood",[(-.024,0,.043,.068),(.019,0,.055,.119),(.065,0,.069,.144),(.103,0,.065,.132),(.15,0,.052,.082),(.184,0,.053,.077),(.227,0,.058,.111),(.27,0,.053,.105),(.31,0,.042,.058)],exponent=2.2)
    rod("neck","violin","shade","ebony",(.235,.035,0),(.524,.022,0),pick(.021,.024,.043,.031))
    b("scroll","violin","sunflower","violin-wood",(.562,.019,0),((.071,.058,.062) if scale==200 else (.052,.035,.036)))
    if scale<=100:
        rod("bow-stick","bow","shade","pernambuco-horsehair",(-.023,.018,0),(.731,.029,0),pick(.011,.013,.017,.02))
    rod("bow-hair","bow","cream","pernambuco-horsehair",(.002,-.029,0),(.731,.02,0),pick(.012,.017,.069,.039))
    if scale<=200:
        b("frog","bow","ink","ebony",(.038,-.004,0),(.05,.022,.021))
        if scale<200:b("chin-rest","violin","shade","ebony",(.015,.039,.043),(.051,.018,.046))
    if scale<=100:
        rod("bridge","violin","cream","violin-wood",(.133,.051,-.04),(.133,.051,.041),.011)
        for i,z in enumerate((-.014,.014)):
            rod("string-"+str(i),"violin","cream","ebony",(.045,.054,z),(.504,.044,z*.54),.004)
    if scale==50:
        for i,u in enumerate((.516,.55)):
            rod("peg-"+str(i),"violin","shade","ebony",(u,.019,-.054),(u,.019,.054),.009)
    details=pick(text("Tuning pegs, two strings, bridge and bow frog.","Stimmwirbel, zwei Saiten, Steg und Frosch."),text("Separate strings and bridge.","Getrennte Saiten und Steg."),text("Chin rest, frog and fingerboard.","Kinnhalter, Frosch und Griffbrett."),text("Waisted fiddle and long bow.","Taillierte Geige und langer Bogen."))
    k.carried()
    k.finish()
    story = text("A green-clad violinist draws a long pale bow across a golden fiddle.","Eine grün gekleidete Figur streicht mit einem langen hellen Bogen über eine goldene Geige.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
